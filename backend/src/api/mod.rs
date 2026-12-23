//! The HTTP surface: /api/* routes, and the bundle on every other path.

use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde_json::{json, Value};

use crate::config::Config;
use crate::directory;

pub type AppState = Arc<Config>;

pub fn router(cfg: AppState) -> Router {
    let api = Router::new()
        .route("/api/health", get(health))
        .route("/api/object-classes", get(object_classes))
        .route("/api/status", get(status))
        .route("/api/status-log/{status}", get(status_log))
        .route("/api/schema-stats", get(schema_stats))
        .route("/api/root-dse", get(root_dse))
        .route("/api/service/run/{id}", post(run_service))
        .route("/api/system", get(system))
        .route("/api/idp", get(idp))
        .route("/api/gui", get(gui_list))
        .route("/api/gui/start/{id}", post(gui_start))
        .route("/api/ds389", get(ds389_server))
        .route("/api/ds389/start", post(ds389_start))
        .route("/api/admin/config", get(admin_config))
        .route("/api/admin/monitor", get(admin_monitor))
        .route("/api/admin/schema", get(admin_schema))
        .route("/api/admin/schema-sources", get(admin_schema_sources))
        .route("/api/admin/slapd", get(admin_slapd))
        .route("/api/admin/parts", get(admin_parts))
        .route("/api/admin/app-log", get(admin_app_log))
        .with_state(cfg.clone());

    match &cfg.static_dir {
        // fallback_service, not nest("/"): a single-page app needs every
        // unknown path to get index.html so the client router can take it.
        Some(dir) => api.fallback_service(
            tower_http::services::ServeDir::new(dir)
                .fallback(tower_http::services::ServeFile::new(dir.join("index.html"))),
        ),
        None => api,
    }
}

/// 200 with the naming contexts, or 502 with the server's own error.
/// An unreachable directory must never look like an empty one.
/// Both carry how the app connects (`connection`, `tls_verify`), so the
/// Security page can say it even when the server is down.
async fn health(State(cfg): State<AppState>) -> (StatusCode, Json<Value>) {
    let (code, mut v) = match directory::naming_contexts(&cfg.ldap_url, cfg.conn_settings()).await {
        Ok(ctx) => (
            StatusCode::OK,
            json!({ "ldap": "ok", "url": cfg.ldap_url, "naming_contexts": ctx }),
        ),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            json!({ "ldap": "error", "url": cfg.ldap_url, "error": format!("{e:#}") }),
        ),
    };
    v["connection"] = json!(cfg.connection_mode());
    v["tls_verify"] = json!(!cfg.tls_no_verify);
    // systemd sets INVOCATION_ID for every unit it starts, so this tells the
    // installed service apart from a `just run` or `cargo run` in a shell.
    v["systemd"] = json!(std::env::var_os("INVOCATION_ID").is_some());
    (code, Json(v))
}

/// 200 with every object class the server has loaded, or 502 with the
/// server's own error - never an empty list for a server that did not answer.
async fn object_classes(State(cfg): State<AppState>) -> (StatusCode, Json<Value>) {
    match directory::object_classes(&cfg.ldap_url, cfg.conn_settings()).await {
        Ok(classes) => (
            StatusCode::OK,
            Json(json!({ "ldap": "ok", "url": cfg.ldap_url, "classes": classes })),
        ),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "ldap": "error", "url": cfg.ldap_url, "error": format!("{e:#}") })),
        ),
    }
}

/// 200 with live counts over the server's attribute types, matching rules
/// and syntaxes, or 502 with the server's own error.
async fn schema_stats(State(cfg): State<AppState>) -> (StatusCode, Json<Value>) {
    match directory::schema_stats(&cfg.ldap_url, cfg.conn_settings()).await {
        Ok(stats) => (
            StatusCode::OK,
            Json(json!({ "ldap": "ok", "url": cfg.ldap_url, "stats": stats })),
        ),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "ldap": "error", "url": cfg.ldap_url, "error": format!("{e:#}") })),
        ),
    }
}

/// 200 with the controls, extended operations and features the root DSE
/// lists, or 502 with the server's own error.
async fn root_dse(State(cfg): State<AppState>) -> (StatusCode, Json<Value>) {
    match directory::root_dse(&cfg.ldap_url, cfg.conn_settings()).await {
        Ok(r) => (
            StatusCode::OK,
            Json(json!({ "ldap": "ok", "url": cfg.ldap_url, "root_dse": r })),
        ),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "ldap": "error", "url": cfg.ldap_url, "error": format!("{e:#}") })),
        ),
    }
}

/// Run one command of the Home page's systemd tile (see `service`).
///
/// Changes things on this machine, so a plain cross-site form post must not
/// reach it: the X-Ldap-App header makes any other site's request a CORS
/// preflight this server never approves, and an Origin, when sent, must be
/// this machine.
async fn run_service(headers: HeaderMap, Path(id): Path<String>) -> (StatusCode, Json<Value>) {
    if headers.get("x-ldap-app").and_then(|v| v.to_str().ok()) != Some("run") {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "missing X-Ldap-App: run" })),
        );
    }
    if let Some(origin) = headers.get("origin").and_then(|v| v.to_str().ok()) {
        if !is_local_origin(origin) {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": format!("origin {origin} is not this machine") })),
            );
        }
    }
    match crate::service::run(&id).await {
        Ok(r) => (StatusCode::OK, Json(json!(r))),
        Err(e) => (StatusCode::NOT_FOUND, Json(json!({ "error": e }))),
    }
}

/// The GUI page's programs and whether each can be started here.
/// The OS, how the app was started, and what the Windows MSI set up (system.rs).
async fn system() -> Json<Value> {
    Json(json!(crate::system::get()))
}

/// The identity providers on this machine (the "This box" page). It runs
/// systemctl, curl and ps, so off the async threads.
async fn idp() -> Json<Value> {
    let r = tokio::task::spawn_blocking(crate::idp::get)
        .await
        .unwrap_or_default();
    Json(json!(r))
}

async fn gui_list() -> Json<Value> {
    Json(json!(crate::gui::list()))
}

/// Start one of the GUI page's desktop programs. The same two guards as
/// run_service: the page's own header, and no foreign origin.
async fn gui_start(headers: HeaderMap, Path(id): Path<String>) -> (StatusCode, Json<Value>) {
    if headers.get("x-ldap-app").and_then(|v| v.to_str().ok()) != Some("run") {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "missing X-Ldap-App: run" })),
        );
    }
    if let Some(origin) = headers.get("origin").and_then(|v| v.to_str().ok()) {
        if !is_local_origin(origin) {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": format!("origin {origin} is not this machine") })),
            );
        }
    }
    match crate::gui::start(&id) {
        Ok(p) => (StatusCode::OK, Json(json!({ "started": p }))),
        Err(e) => (StatusCode::NOT_FOUND, Json(json!({ "error": e }))),
    }
}

/// Whether a 389 DS server is on this machine, and its state.
async fn ds389_server() -> Json<Value> {
    Json(json!(crate::ds389::server()))
}

/// Start the 389 DS server (through a terminal that asks for the password).
/// The same two guards as gui_start.
async fn ds389_start(headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if headers.get("x-ldap-app").and_then(|v| v.to_str().ok()) != Some("run") {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "missing X-Ldap-App: run" })),
        );
    }
    if let Some(origin) = headers.get("origin").and_then(|v| v.to_str().ok()) {
        if !is_local_origin(origin) {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": format!("origin {origin} is not this machine") })),
            );
        }
    }
    match crate::ds389::start() {
        Ok(m) => (StatusCode::OK, Json(json!({ "started": m }))),
        Err(e) => (StatusCode::NOT_FOUND, Json(json!({ "error": e }))),
    }
}

/// http(s)://localhost, 127.0.0.1 or [::1], any port.
fn is_local_origin(origin: &str) -> bool {
    let rest = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
        .unwrap_or("");
    let host = if let Some(v6) = rest.strip_prefix('[') {
        v6.split(']').next().unwrap_or("")
    } else {
        rest.split(':').next().unwrap_or("")
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

/// cn=config read with the admin identity. Always 200: whether the admin
/// connection is configured, worked, or failed is in the body's `admin`, so
/// the page can tell "not set up" from "set up and refused".
async fn admin_config(State(cfg): State<AppState>) -> Json<Value> {
    Json(json!(crate::admin::config_tree(&cfg).await))
}

/// Which loaded schema file defines which object classes; always 200, like
/// admin_config.
async fn admin_schema_sources(State(cfg): State<AppState>) -> Json<Value> {
    Json(json!(crate::admin::schema_sources(&cfg).await))
}

/// cn=schema in full, every definition, for the schema editor.
async fn admin_schema(State(cfg): State<AppState>) -> Json<Value> {
    Json(json!(crate::admin::schema_tree(&cfg).await))
}

/// cn=Monitor read with the admin identity; same shape as admin_config.
async fn admin_monitor(State(cfg): State<AppState>) -> Json<Value> {
    Json(json!(crate::admin::monitor_tree(&cfg).await))
}

/// The app's own journal (its systemd user unit).
async fn admin_app_log() -> Json<Value> {
    Json(json!(crate::admin::app_log(200).await))
}

/// Where OpenLDAP's parts are on this machine, found live.
async fn admin_parts(State(cfg): State<AppState>) -> Json<Value> {
    Json(json!(crate::parts::parts(&cfg).await))
}

/// slapd's systemd unit and the end of its journal.
async fn admin_slapd() -> Json<Value> {
    Json(json!(crate::admin::slapd(200).await))
}

/// Every anonymous check on the directory server, for the header's status
/// light. 502 when the server could not be reached or read at all, with the
/// checks still in the body, so the light can say which step failed.
async fn status(State(cfg): State<AppState>) -> (StatusCode, Json<Value>) {
    let s = crate::status::run(
        &cfg.ldap_url,
        cfg.conn_settings(),
        cfg.connection_mode(),
        !cfg.tls_no_verify,
    )
    .await;
    crate::status_log::record(&s);
    let code = if s.unreachable() {
        StatusCode::BAD_GATEWAY
    } else {
        StatusCode::OK
    };
    (code, Json(json!(s)))
}

/// The status light's log for one colour (healthy, degraded, unhealthy):
/// the newest lines, each a change of status and why. 400 for any other
/// name, so a request cannot reach a file outside the log directory.
async fn status_log(Path(status): Path<String>) -> (StatusCode, Json<Value>) {
    match crate::status_log::read(&status) {
        None => (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": format!("no log for {status:?}"),
                "valid": crate::status_log::STATUSES,
            })),
        ),
        Some(Ok(log)) => (StatusCode::OK, Json(json!(log))),
        Some(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("reading the log: {e}") })),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    /// Nothing listens on port 1, so this is the unreachable case: 502 with
    /// a message, never 200 with nothing.
    #[test]
    fn local_origins() {
        assert!(is_local_origin("http://localhost:8199"));
        assert!(is_local_origin("http://127.0.0.1:3300"));
        assert!(is_local_origin("http://[::1]:3300"));
        assert!(!is_local_origin("https://evil.example"));
        assert!(!is_local_origin("http://localhost.evil.example"));
        assert!(!is_local_origin("null"));
    }

    #[tokio::test]
    async fn unreachable_directory_is_502() {
        let cfg = Arc::new(Config {
            listen: "127.0.0.1:0".parse().unwrap(),
            static_dir: None,
            ldap_url: "ldap://127.0.0.1:1".into(),
            base_dn: None,
            starttls: false,
            tls_no_verify: false,
            tls_config: None,
        });
        let res = router(cfg)
            .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_GATEWAY);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["ldap"], "error");
        assert!(!v["error"].as_str().unwrap().is_empty());
    }
}
