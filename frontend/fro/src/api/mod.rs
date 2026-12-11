//! Fetch helpers for every backend endpoint. Components never call reqwest
//! themselves: one module knows the paths and the response shapes.
use serde::Deserialize;

/// Absolute URL for a backend path, against the page's own origin.
///
/// reqwest on wasm rejects a relative URL ("builder error"). The backend
/// serves this bundle, and under `dx serve` Dioxus.toml proxies /api, so
/// the page origin is the right base in both cases.
pub fn api_url(path: &str) -> String {
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    format!("{origin}{path}")
}

/// GET /api/health. Every field is `Option`, so a drifting backend degrades
/// to a blank cell rather than a failed parse. Mirrors the backend's json!
/// in backend/src/api/mod.rs - change the two together.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Health {
    pub ldap: Option<String>,
    pub url: Option<String>,
    #[serde(default)]
    pub naming_contexts: Vec<String>,
    pub error: Option<String>,
}

/// A 502 still carries a Health body with the server's error in it, so the
/// body is parsed whatever the status. Err only when the backend itself
/// could not be reached or answered something that is not JSON.
pub async fn health() -> Result<Health, String> {
    get_json("/api/health").await
}

/// GET a backend path and parse its JSON body, whatever the status - the
/// backend's errors are JSON too.
///
/// A body that is not JSON never came from the backend: under `dx serve` it
/// is the proxy's answer when nothing listens on :3300, and on the deployed
/// page it is index.html from the SPA fallback (an unknown /api path). Both
/// used to surface as reqwest's "error decoding response body", which names
/// neither cause - so the content type is checked first and the error says
/// what actually happened.
pub async fn get_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let res = reqwest::get(api_url(path))
        .await
        .map_err(|e| format!("backend not reachable: {e}"))?;
    let status = res.status();
    let ctype = res
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    if !ctype.starts_with("application/json") {
        if ctype.starts_with("text/html") && status.is_success() {
            return Err(format!(
                "{path} is not a backend route (got the web page instead)"
            ));
        }
        // dx's proxy retries for 30 s, then answers 500 with a plain-text
        // reason ("Backend not ready after 30s: Connection refused") and no
        // content type. That reason is worth showing as is.
        let body = res.text().await.unwrap_or_default();
        let body: String = body.trim().chars().take(200).collect();
        return Err(format!(
            "backend not running - {path} answered {status}{}{body} (is `just run` up on :3300?)",
            if body.is_empty() { "" } else { ": " }
        ));
    }
    res.json::<T>()
        .await
        .map_err(|e| format!("{path}: unexpected JSON from the backend: {e}"))
}

/// GET /api/object-classes. Mirrors the backend's json! and its
/// `directory::ObjectClass` - change the two together.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ObjectClasses {
    pub ldap: Option<String>,
    pub url: Option<String>,
    #[serde(default)]
    pub classes: Vec<ObjectClass>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ObjectClass {
    pub oid: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub desc: Option<String>,
    pub kind: Option<String>,
    #[serde(default)]
    pub sup: Vec<String>,
    #[serde(default)]
    pub must: Vec<String>,
    #[serde(default)]
    pub may: Vec<String>,
    pub obsolete: Option<bool>,
    /// The server's own definition text. Empty from a backend older than
    /// this field - the Schema page then has no raw view to show.
    #[serde(default)]
    pub raw: String,
}

pub async fn object_classes() -> Result<ObjectClasses, String> {
    get_json("/api/object-classes").await
}

/// GET /api/status. Mirrors the backend's `status::Status` - change the two
/// together. A 502 still carries the checks, saying which step failed.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Status {
    pub overall: Option<String>,
    pub url: Option<String>,
    #[serde(default)]
    pub checks: Vec<StatusCheck>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct StatusCheck {
    pub name: Option<String>,
    pub state: Option<String>,
    pub detail: Option<String>,
    pub ms: Option<u64>,
}

pub async fn status() -> Result<Status, String> {
    get_json("/api/status").await
}
