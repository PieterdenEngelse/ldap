//! The HTTP surface: /api/* routes, and the bundle on every other path.

use std::sync::Arc;

use axum::{extract::State, http::StatusCode, routing::get, Json, Router};
use serde_json::{json, Value};

use crate::config::Config;
use crate::directory;

pub type AppState = Arc<Config>;

pub fn router(cfg: AppState) -> Router {
    let api = Router::new()
        .route("/api/health", get(health))
        .route("/api/object-classes", get(object_classes))
        .route("/api/status", get(status))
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
async fn health(State(cfg): State<AppState>) -> (StatusCode, Json<Value>) {
    match directory::naming_contexts(&cfg.ldap_url).await {
        Ok(ctx) => (
            StatusCode::OK,
            Json(json!({ "ldap": "ok", "url": cfg.ldap_url, "naming_contexts": ctx })),
        ),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "ldap": "error", "url": cfg.ldap_url, "error": format!("{e:#}") })),
        ),
    }
}

/// 200 with every object class the server has loaded, or 502 with the
/// server's own error - never an empty list for a server that did not answer.
async fn object_classes(State(cfg): State<AppState>) -> (StatusCode, Json<Value>) {
    match directory::object_classes(&cfg.ldap_url).await {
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

/// Every anonymous check on the directory server, for the header's status
/// light. 502 when the server could not be reached or read at all, with the
/// checks still in the body, so the light can say which step failed.
async fn status(State(cfg): State<AppState>) -> (StatusCode, Json<Value>) {
    let s = crate::status::run(&cfg.ldap_url).await;
    let code = if s.unreachable() {
        StatusCode::BAD_GATEWAY
    } else {
        StatusCode::OK
    };
    (code, Json(json!(s)))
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
    #[tokio::test]
    async fn unreachable_directory_is_502() {
        let cfg = Arc::new(Config {
            listen: "127.0.0.1:0".parse().unwrap(),
            static_dir: None,
            ldap_url: "ldap://127.0.0.1:1".into(),
            base_dn: None,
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
