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
    /// How the app connects: "plain", "starttls" or "ldaps".
    pub connection: Option<String>,
    /// False when LDAP_APP_TLS_NO_VERIFY accepts any certificate.
    pub tls_verify: Option<bool>,
    /// True when the backend answering is the one systemd started.
    pub systemd: Option<bool>,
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

/// GET /api/status-log/{status}. Mirrors the backend's
/// `status_log::StatusLog` - change the two together.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct StatusLog {
    pub status: Option<String>,
    pub log_path: Option<String>,
    pub total_lines: Option<usize>,
    pub showing_lines: Option<usize>,
    /// The newest lines, oldest first.
    pub content: Option<String>,
}

pub async fn status_log(status: &'static str) -> Result<StatusLog, String> {
    get_json(&format!("/api/status-log/{status}")).await
}

/// GET /api/schema-stats. Mirrors the backend's `directory::SchemaStats` -
/// change the two together. Counts read live, so loading a schema file on
/// the server shows up here without a new build.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SchemaStatsResponse {
    pub ldap: Option<String>,
    pub url: Option<String>,
    pub stats: Option<SchemaStats>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SchemaStats {
    pub attribute_types: Option<usize>,
    #[serde(default)]
    pub usage: std::collections::BTreeMap<String, usize>,
    pub matching_rules: Option<usize>,
    #[serde(default)]
    pub matching: Vec<MatchingKind>,
    pub case_exact: Option<usize>,
    pub syntaxes_known: Option<usize>,
    pub syntaxes_used: Option<usize>,
    #[serde(default)]
    pub top_syntaxes: Vec<SyntaxUse>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct MatchingKind {
    pub kind: Option<String>,
    pub types: Option<usize>,
    pub most_used: Option<String>,
    pub most_used_types: Option<usize>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SyntaxUse {
    pub oid: Option<String>,
    pub desc: Option<String>,
    pub types: Option<usize>,
}

pub async fn schema_stats() -> Result<SchemaStatsResponse, String> {
    get_json("/api/schema-stats").await
}

/// GET /api/root-dse. Mirrors the backend's `directory::RootDse`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct RootDseResponse {
    pub ldap: Option<String>,
    pub url: Option<String>,
    pub root_dse: Option<RootDse>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct RootDse {
    #[serde(default)]
    pub controls: Vec<String>,
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default)]
    pub features: Vec<String>,
}

pub async fn root_dse() -> Result<RootDseResponse, String> {
    get_json("/api/root-dse").await
}

/// POST /api/service/run/{id}. Mirrors the backend's `service::Ran`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Ran {
    pub command: Option<String>,
    /// "done", "failed" or "started".
    pub state: Option<String>,
    pub exit: Option<i32>,
    #[serde(default)]
    pub output: String,
    /// Set instead of the rest when the backend refused the request.
    pub error: Option<String>,
}

/// Run one of the systemd tile's commands. The header is what the backend
/// checks to tell this page from a cross-site form post.
pub async fn run_service(id: &str) -> Result<Ran, String> {
    let path = format!("/api/service/run/{id}");
    let res = reqwest::Client::new()
        .post(api_url(&path))
        .header("X-Ldap-App", "run")
        .send()
        .await
        .map_err(|e| format!("backend not reachable: {e}"))?;
    let status = res.status();
    let body = res.text().await.unwrap_or_default();
    serde_json::from_str::<Ran>(&body).map_err(|_| {
        let body: String = body.trim().chars().take(200).collect();
        format!("{path} answered {status}: {body}")
    })
}

/// GET /api/gui. Mirrors the backend's `gui::Program`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct GuiProgram {
    pub id: Option<String>,
    /// "start" or "open"; None when this machine cannot start it.
    pub action: Option<String>,
    pub target: Option<String>,
    /// Made for the app's operating system, so worth installing.
    #[serde(default)]
    pub runs_here: bool,
}

/// GET /api/ds389: the 389 DS server's systemd unit and its state.
#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct Ds389Server {
    pub unit: Option<String>,
    pub state: Option<String>,
    /// None: no console address set, or an older backend.
    #[serde(default)]
    pub console: Option<Ds389Console>,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct Ds389Console {
    pub url: Option<String>,
    /// Something accepts connections at the address.
    #[serde(default)]
    pub up: bool,
}

pub async fn ds389_server() -> Result<Ds389Server, String> {
    get_json("/api/ds389").await
}

/// POST /api/ds389/start: what happened, or why not.
pub async fn ds389_start() -> Result<String, String> {
    let path = "/api/ds389/start";
    let res = reqwest::Client::new()
        .post(api_url(path))
        .header("X-Ldap-App", "run")
        .send()
        .await
        .map_err(|e| format!("backend not reachable: {e}"))?;
    let v: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("{path}: unreadable answer: {e}"))?;
    match (v["started"].as_str(), v["error"].as_str()) {
        (Some(p), _) => Ok(p.to_string()),
        (_, Some(e)) => Err(e.to_string()),
        _ => Err(format!("{path}: unexpected answer")),
    }
}

/// GET /api/system. Mirrors the backend's `system::System`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct System {
    /// "linux", "windows", "macos", ...
    pub os: Option<String>,
    pub systemd: Option<bool>,
    /// The Windows machine-wide settings file.
    pub machine_settings: Option<String>,
    #[serde(default)]
    pub installed: Installed,
}

impl System {
    pub fn windows(&self) -> bool {
        self.os.as_deref() == Some("windows")
    }
}

/// What the Windows MSI set up. Mirrors the backend's `system::Installed`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Installed {
    #[serde(default)]
    pub opendj: bool,
    #[serde(default)]
    pub phpldapadmin: bool,
    #[serde(default)]
    pub studio: bool,
    /// JXplorer and LDAP Admin.
    #[serde(default)]
    pub browsers: bool,
    pub opendj_url: Option<String>,
    pub opendj_base_dn: Option<String>,
    pub phpldapadmin_url: Option<String>,
    pub opendj_folder: Option<String>,
    pub credentials_file: Option<String>,
}

pub async fn system() -> Result<System, String> {
    get_json("/api/system").await
}

pub async fn gui_list() -> Result<Vec<GuiProgram>, String> {
    get_json("/api/gui").await
}

/// POST /api/gui/start/{id}: the program started, or why not.
pub async fn gui_start(id: &str) -> Result<String, String> {
    let path = format!("/api/gui/start/{id}");
    let res = reqwest::Client::new()
        .post(api_url(&path))
        .header("X-Ldap-App", "run")
        .send()
        .await
        .map_err(|e| format!("backend not reachable: {e}"))?;
    let v: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("{path}: unreadable answer: {e}"))?;
    match (v["started"].as_str(), v["error"].as_str()) {
        (Some(p), _) => Ok(p.to_string()),
        (_, Some(e)) => Err(e.to_string()),
        _ => Err(format!("{path}: unexpected answer")),
    }
}

/// The admin connection, as the backend reports it (backend: admin.rs).
#[derive(Clone, Debug, Deserialize, PartialEq, Default)]
pub struct AdminInfo {
    #[serde(default)]
    pub configured: bool,
    pub url: Option<String>,
    pub method: Option<String>,
    pub identity: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct AdminEntry {
    pub dn: Option<String>,
    #[serde(default)]
    pub attrs: std::collections::BTreeMap<String, Vec<String>>,
}

impl AdminEntry {
    /// The values of one attribute, matched without regard to case.
    pub fn values(&self, attr: &str) -> Vec<String> {
        self.attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(attr))
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }
    pub fn first(&self, attr: &str) -> Option<String> {
        self.values(attr).into_iter().next()
    }
    pub fn dn(&self) -> String {
        self.dn.clone().unwrap_or_default()
    }
}

/// cn=config or cn=Monitor, read with the admin identity.
#[derive(Clone, Debug, Deserialize, PartialEq, Default)]
pub struct AdminTree {
    #[serde(default)]
    pub admin: AdminInfo,
    #[serde(default)]
    pub entries: Vec<AdminEntry>,
    pub nixos_config: Option<String>,
    #[serde(default)]
    pub looks_nixos: bool,
}

impl AdminTree {
    pub fn entry(&self, dn: &str) -> Option<&AdminEntry> {
        self.entries
            .iter()
            .find(|e| e.dn().eq_ignore_ascii_case(dn))
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Default)]
pub struct Slapd {
    pub unit: Option<String>,
    #[serde(default)]
    pub properties: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub journal: Vec<String>,
    pub journal_error: Option<String>,
    pub error: Option<String>,
}

pub async fn admin_config() -> Result<AdminTree, String> {
    get_json("/api/admin/config").await
}

pub async fn admin_monitor() -> Result<AdminTree, String> {
    get_json("/api/admin/monitor").await
}

/// GET /api/admin/schema-sources: which loaded schema file defines which
/// object classes. Mirrors admin::SchemaSources - change the two together.
#[derive(Clone, Debug, Deserialize, PartialEq, Default)]
pub struct SchemaSources {
    #[serde(default)]
    pub admin: AdminInfo,
    #[serde(default)]
    pub files: Vec<SchemaFile>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SchemaFile {
    pub file: Option<String>,
    pub order: Option<usize>,
    #[serde(default)]
    pub classes: Vec<String>,
    pub attribute_types: Option<usize>,
}

impl SchemaSources {
    /// The file defining a class, by any of its names.
    pub fn file_of(&self, names: &[String]) -> Option<&SchemaFile> {
        self.files.iter().find(|f| {
            f.classes
                .iter()
                .any(|c| names.iter().any(|n| n.eq_ignore_ascii_case(c)))
        })
    }
}

pub async fn admin_schema_sources() -> Result<SchemaSources, String> {
    get_json("/api/admin/schema-sources").await
}

pub async fn admin_slapd() -> Result<Slapd, String> {
    get_json("/api/admin/slapd").await
}

/// One OpenLDAP part on the server's machine (backend: parts.rs).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Part {
    pub part: Option<String>,
    pub path: Option<String>,
    pub resolved: Option<String>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Default)]
pub struct Parts {
    #[serde(default)]
    pub parts: Vec<Part>,
    pub error: Option<String>,
}

pub async fn admin_parts() -> Result<Parts, String> {
    get_json("/api/admin/parts").await
}

/// This app's own journal (backend: admin.rs app_log).
#[derive(Clone, Debug, Deserialize, PartialEq, Default)]
pub struct AppLog {
    pub unit: Option<String>,
    #[serde(default)]
    pub lines: Vec<String>,
    pub error: Option<String>,
}

pub async fn admin_app_log() -> Result<AppLog, String> {
    get_json("/api/admin/app-log").await
}

pub async fn admin_schema() -> Result<AdminTree, String> {
    get_json("/api/admin/schema").await
}

/// GET /api/idp: the identity providers on this machine, for the "This
/// box" page. Mirrors backend/src/idp.rs - change the two together.
#[derive(Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct IdpReport {
    pub os: Option<String>,
    pub providers: Vec<IdpProvider>,
    pub not_found: Vec<String>,
    pub other_oidc: Vec<IdpDiscovery>,
    pub machine: Vec<IdpFact>,
    pub checks: Vec<String>,
    pub limits: Vec<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct IdpProvider {
    pub name: Option<String>,
    pub speaks: Option<String>,
    pub active: bool,
    pub units: Vec<IdpUnit>,
    pub processes: Vec<IdpProc>,
    pub containers: Vec<IdpContainer>,
    pub installed: Vec<String>,
    pub configs: Vec<IdpConfig>,
    pub discovery: Vec<IdpDiscovery>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct IdpUnit {
    pub name: Option<String>,
    pub scope: Option<String>,
    pub active_state: Option<String>,
    pub sub_state: Option<String>,
    pub since: Option<String>,
    pub main_pid: Option<String>,
    pub file: Option<String>,
    pub exec: Option<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct IdpProc {
    pub pid: Option<u32>,
    pub user: Option<String>,
    pub command: Option<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct IdpContainer {
    pub engine: Option<String>,
    pub name: Option<String>,
    pub image: Option<String>,
    pub state: Option<String>,
    pub ports: Option<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct IdpConfig {
    pub path: Option<String>,
    pub readable: bool,
    pub ldap_urls: Vec<String>,
    pub lines: Vec<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct IdpDiscovery {
    pub url: Option<String>,
    pub issuer: Option<String>,
    pub authorization_endpoint: Option<String>,
    pub token_endpoint: Option<String>,
    pub userinfo_endpoint: Option<String>,
    pub jwks_uri: Option<String>,
    pub end_session_endpoint: Option<String>,
    pub scopes: Vec<String>,
    pub claims: Vec<String>,
    pub grant_types: Vec<String>,
    pub signing_algs: Vec<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct IdpFact {
    pub label: Option<String>,
    pub value: Option<String>,
}

pub async fn idp() -> Result<IdpReport, String> {
    get_json("/api/idp").await
}
