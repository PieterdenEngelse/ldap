//! The optional admin identity, and what the app reads with it: cn=config
//! for the Config pages' current values, cn=Monitor for the Monitor pages'
//! counters, and slapd's systemd unit and journal.
//!
//! Read only. The app never changes the server: a Config page prepares a
//! change (LDIF, and the NixOS form when LDAP_APP_NIXOS_CONFIG is set) for
//! the user to apply.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use ldap3::{Ldap, LdapConnAsync, LdapConnSettings, Scope, SearchEntry};
use serde::Serialize;
use tokio::process::Command;

use crate::config::Config;
use crate::settings;

const TIMEOUT: Duration = Duration::from_secs(5);

/// Where distributions put slapd's local socket, tried in order for a bare
/// ldapi:/// URL.
const SOCKET_PATHS: [&str; 5] = [
    "/run/openldap/ldapi",
    "/run/slapd/ldapi",
    "/var/run/slapd/ldapi",
    "/run/ldapi",
    "/var/run/ldapi",
];

/// Schema bodies under cn=schema: long, and the Schema page shows them
/// already, so only their count is passed on.
const SCHEMA_BODIES: [&str; 4] = [
    "olcAttributeTypes",
    "olcObjectClasses",
    "olcLdapSyntaxes",
    "olcObjectIdentifier",
];

/// How the admin connection is set up, as far as the settings say.
#[derive(Serialize, Clone, Debug)]
pub struct AdminInfo {
    pub configured: bool,
    pub url: Option<String>,
    /// "EXTERNAL" or "simple".
    pub method: Option<&'static str>,
    /// The identity the server says the connection has, once bound.
    pub identity: Option<String>,
    pub error: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Entry {
    pub dn: String,
    pub attrs: BTreeMap<String, Vec<String>>,
}

#[derive(Serialize, Debug)]
pub struct Tree {
    pub admin: AdminInfo,
    pub entries: Vec<Entry>,
    /// LDAP_APP_NIXOS_CONFIG, when set.
    pub nixos_config: Option<String>,
    /// cn=config names files in /nix/store: the server is very likely
    /// NixOS-managed, whatever LDAP_APP_NIXOS_CONFIG says.
    pub looks_nixos: bool,
}

/// An ldapi URL ldap3 can open: a bare ldapi:/// becomes the first socket
/// that exists, percent-encoded into the host part.
fn resolve_url(url: &str) -> Result<String> {
    let rest = match url.strip_prefix("ldapi://") {
        Some(r) => r,
        None => return Ok(url.to_string()),
    };
    if !rest.trim_end_matches('/').is_empty() {
        return Ok(url.to_string());
    }
    let path = SOCKET_PATHS
        .iter()
        .find(|p| Path::new(p).exists())
        .with_context(|| format!("no slapd socket at any of {}", SOCKET_PATHS.join(", ")))?;
    Ok(format!("ldapi://{}", path.replace('/', "%2F")))
}

/// An error and its causes on one line, without a cause that only repeats
/// the text before it (ldap3 nests the result inside its own message).
fn short(e: &anyhow::Error) -> String {
    let mut kept: Vec<String> = vec![];
    for part in e.chain().map(|c| c.to_string()) {
        if !kept.iter().any(|k| k.contains(&part)) {
            kept.push(part);
        }
    }
    kept.join(": ")
}

/// Open and bind the admin connection. None when it is not configured.
async fn connect(cfg: &Config) -> Option<(Result<Ldap>, AdminInfo)> {
    let url = settings::var("LDAP_APP_ADMIN_URL")?;
    let dn = settings::var("LDAP_APP_ADMIN_BIND_DN");
    let mut info = AdminInfo {
        configured: true,
        url: Some(url.clone()),
        method: Some(if dn.is_some() { "simple" } else { "EXTERNAL" }),
        identity: None,
        error: None,
    };
    let r = async {
        let target = resolve_url(&url)?;
        let local = target.starts_with("ldapi://");
        let conn = if local {
            LdapConnSettings::new()
        } else {
            cfg.conn_settings()
        }
        .set_conn_timeout(TIMEOUT);
        let (conn, mut ldap) = LdapConnAsync::with_settings(conn, &target)
            .await
            .with_context(|| format!("connecting to {url}"))?;
        ldap3::drive!(conn);
        match &dn {
            Some(dn) => {
                let pw = settings::var("LDAP_APP_ADMIN_PASSWORD").unwrap_or_default();
                ldap.with_timeout(TIMEOUT)
                    .simple_bind(dn, &pw)
                    .await?
                    .success()
                    .with_context(|| format!("binding as {dn}"))?;
            }
            None if local => {
                ldap.with_timeout(TIMEOUT)
                    .sasl_external_bind()
                    .await?
                    .success()
                    .context("SASL EXTERNAL bind on the socket")?;
            }
            None => bail!("{url} is not a local socket: set LDAP_APP_ADMIN_BIND_DN"),
        }
        Ok(ldap)
    }
    .await;
    match r {
        Ok(mut ldap) => {
            info.identity = whoami(&mut ldap).await;
            Some((Ok(ldap), info))
        }
        Err(e) => {
            info.error = Some(short(&e));
            Some((Err(e), info))
        }
    }
}

/// The connection's identity, from the Who am I? extended operation.
async fn whoami(ldap: &mut Ldap) -> Option<String> {
    let (exop, _) = ldap
        .with_timeout(TIMEOUT)
        .extended(ldap3::exop::WhoAmI)
        .await
        .ok()?
        .success()
        .ok()?;
    let resp: ldap3::exop::WhoAmIResp = exop.parse();
    let id = resp.authzid;
    Some(if id.is_empty() {
        "anonymous".into()
    } else {
        id.trim_start_matches("dn:").to_string()
    })
}

/// Every entry under `base`, with the attributes asked for.
async fn subtree(ldap: &mut Ldap, base: &str, attrs: Vec<&str>) -> Result<Vec<Entry>> {
    let (entries, _) = ldap
        .with_timeout(TIMEOUT)
        .search(base, Scope::Subtree, "(objectClass=*)", attrs)
        .await?
        .success()
        .with_context(|| format!("reading {base}"))?;
    Ok(entries
        .into_iter()
        .map(|e| {
            let e = SearchEntry::construct(e);
            Entry {
                dn: e.dn,
                attrs: e.attrs.into_iter().collect(),
            }
        })
        .collect())
}

fn not_configured() -> AdminInfo {
    AdminInfo {
        configured: false,
        url: None,
        method: None,
        identity: None,
        error: None,
    }
}

/// cn=config, schema bodies replaced by their count.
pub async fn config_tree(cfg: &Config) -> Tree {
    let nixos_config = settings::var("LDAP_APP_NIXOS_CONFIG");
    let Some((ldap, mut admin)) = connect(cfg).await else {
        return Tree {
            admin: not_configured(),
            entries: vec![],
            nixos_config,
            looks_nixos: false,
        };
    };
    let mut entries = vec![];
    if let Ok(mut ldap) = ldap {
        match subtree(&mut ldap, "cn=config", vec!["*"]).await {
            Ok(mut es) => {
                for e in &mut es {
                    for body in SCHEMA_BODIES {
                        if let Some(v) = e.attrs.remove(body) {
                            e.attrs
                                .insert(format!("{body};count"), vec![v.len().to_string()]);
                        }
                    }
                }
                entries = es;
            }
            Err(e) => admin.error = Some(short(&e)),
        }
        let _ = ldap.unbind().await;
    }
    let looks_nixos = entries
        .iter()
        .flat_map(|e| e.attrs.values().flatten())
        .any(|v| v.starts_with("/nix/store/"));
    Tree {
        admin,
        entries,
        nixos_config,
        looks_nixos,
    }
}

/// cn=schema with every definition in full, for the schema editor.
pub async fn schema_tree(cfg: &Config) -> Tree {
    let nixos_config = settings::var("LDAP_APP_NIXOS_CONFIG");
    let Some((ldap, mut admin)) = connect(cfg).await else {
        return Tree {
            admin: not_configured(),
            entries: vec![],
            nixos_config,
            looks_nixos: false,
        };
    };
    let mut entries = vec![];
    if let Ok(mut ldap) = ldap {
        match subtree(&mut ldap, "cn=schema,cn=config", vec!["*"]).await {
            Ok(es) => entries = es,
            Err(e) => admin.error = Some(short(&e)),
        }
        let _ = ldap.unbind().await;
    }
    Tree {
        admin,
        entries,
        nixos_config,
        looks_nixos: false,
    }
}

/// cn=Monitor with its operational attributes, where the counters are.
pub async fn monitor_tree(cfg: &Config) -> Tree {
    let Some((ldap, mut admin)) = connect(cfg).await else {
        return Tree {
            admin: not_configured(),
            entries: vec![],
            nixos_config: None,
            looks_nixos: false,
        };
    };
    let mut entries = vec![];
    if let Ok(mut ldap) = ldap {
        match subtree(&mut ldap, "cn=Monitor", vec!["*", "+"]).await {
            Ok(es) => entries = es,
            Err(e) => admin.error = Some(short(&e)),
        }
        let _ = ldap.unbind().await;
    }
    Tree {
        admin,
        entries,
        nixos_config: None,
        looks_nixos: false,
    }
}

/// slapd's unit as systemd sees it, and the end of its journal.
#[derive(Serialize, Debug)]
pub struct Slapd {
    pub unit: Option<String>,
    pub properties: BTreeMap<String, String>,
    pub journal: Vec<String>,
    pub journal_error: Option<String>,
    pub error: Option<String>,
}

const PROPERTIES: &str = "ExecStart,Id,Description,LoadState,ActiveState,SubState,ActiveEnterTimestamp,MainPID,NRestarts,MemoryCurrent,CPUUsageNSec,TasksCurrent,FragmentPath";

pub async fn output(argv: &[&str]) -> Result<String> {
    let out = tokio::time::timeout(TIMEOUT, Command::new(argv[0]).args(&argv[1..]).output())
        .await
        .context("timed out")??;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

async fn properties(unit: &str) -> Result<BTreeMap<String, String>> {
    let text = output(&["systemctl", "show", unit, "--property", PROPERTIES]).await?;
    Ok(text
        .lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect())
}

/// slapd's systemd unit: LDAP_APP_SLAPD_UNIT, else the first of
/// slapd.service and openldap.service that is loaded - with its properties.
pub async fn find_unit() -> Result<(String, BTreeMap<String, String>), String> {
    let candidates: Vec<String> = match settings::var("LDAP_APP_SLAPD_UNIT") {
        Some(u) => vec![u],
        None => vec!["slapd.service".into(), "openldap.service".into()],
    };
    for unit in &candidates {
        if let Ok(p) = properties(unit).await {
            if p.get("LoadState").map(String::as_str) == Some("loaded") {
                return Ok((unit.clone(), p));
            }
        }
    }
    Err(format!("no loaded unit among {}", candidates.join(", ")))
}

/// `lines` newest journal lines of slapd's unit, oldest first.
pub async fn slapd(lines: usize) -> Slapd {
    let (unit, properties) = match find_unit().await {
        Ok(found) => found,
        Err(e) => {
            return Slapd {
                unit: None,
                properties: BTreeMap::new(),
                journal: vec![],
                journal_error: None,
                error: Some(e),
            }
        }
    };
    let n = lines.to_string();
    let (journal, journal_error) = match output(&[
        "journalctl",
        "-u",
        &unit,
        "-n",
        &n,
        "--no-pager",
        "-o",
        "short-iso",
    ])
    .await
    {
        Ok(t) => (t.lines().map(str::to_string).collect(), None),
        Err(e) => (vec![], Some(short(&e))),
    };
    Slapd {
        unit: Some(unit),
        properties,
        journal,
        journal_error,
        error: None,
    }
}

/// One schema file as loaded into cn=config: its entry name without the
/// {n} prefix ("core"), its place in the load order, and the names of the
/// object classes it defines.
#[derive(Serialize, Debug)]
pub struct SchemaFile {
    pub file: String,
    pub order: usize,
    pub classes: Vec<String>,
    pub attribute_types: usize,
}

#[derive(Serialize, Debug)]
pub struct SchemaSources {
    pub admin: AdminInfo,
    pub files: Vec<SchemaFile>,
}

/// "{3}( 2.5.6.6 NAME ( 'person' 'x' ) ..." -> every NAME given, in order.
pub fn definition_names(def: &str) -> Vec<String> {
    let Some(after) = def.split_once(" NAME ").map(|(_, a)| a.trim_start()) else {
        return vec![];
    };
    let list = if let Some(rest) = after.strip_prefix('(') {
        rest.split_once(')').map(|(l, _)| l).unwrap_or("")
    } else {
        after
            .split_once('\'')
            .and_then(|(_, r)| r.split_once('\''))
            .map(|(n, _)| n)
            .unwrap_or("")
    };
    if after.starts_with('(') {
        list.split('\'')
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(String::from)
            .collect()
    } else if list.is_empty() {
        vec![]
    } else {
        vec![list.to_string()]
    }
}

/// Which loaded schema file defines which object classes, from the entries
/// under cn=schema,cn=config. Classes in no file are slapd's own.
pub async fn schema_sources(cfg: &Config) -> SchemaSources {
    let Some((ldap, mut admin)) = connect(cfg).await else {
        return SchemaSources {
            admin: not_configured(),
            files: vec![],
        };
    };
    let mut files = vec![];
    if let Ok(mut ldap) = ldap {
        match subtree(
            &mut ldap,
            "cn=schema,cn=config",
            vec!["cn", "olcObjectClasses", "olcAttributeTypes"],
        )
        .await
        {
            Ok(es) => {
                for e in es {
                    let Some(cn) = e.attrs.get("cn").and_then(|v| v.first()) else {
                        continue;
                    };
                    // cn={0}core: the order and the file's name.
                    let Some((order, file)) = cn
                        .strip_prefix('{')
                        .and_then(|r| r.split_once('}'))
                        .and_then(|(n, f)| Some((n.parse().ok()?, f.to_string())))
                    else {
                        continue;
                    };
                    let classes = e
                        .attrs
                        .get("olcObjectClasses")
                        .map(|v| v.iter().flat_map(|d| definition_names(d)).collect())
                        .unwrap_or_default();
                    let attribute_types = e.attrs.get("olcAttributeTypes").map_or(0, Vec::len);
                    files.push(SchemaFile {
                        file,
                        order,
                        classes,
                        attribute_types,
                    });
                }
                files.sort_by_key(|f| f.order);
            }
            Err(e) => admin.error = Some(short(&e)),
        }
        let _ = ldap.unbind().await;
    }
    SchemaSources { admin, files }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_socket_path_is_kept() {
        let u = "ldapi://%2Fsrv%2Fldapi";
        assert_eq!(resolve_url(u).unwrap(), u);
        assert_eq!(resolve_url("ldap://x:389").unwrap(), "ldap://x:389");
    }

    #[test]
    fn names_of_a_definition() {
        assert_eq!(
            definition_names("{5}( 2.5.6.6 NAME 'person' DESC 'x' SUP top STRUCTURAL )"),
            vec!["person"]
        );
        assert_eq!(
            definition_names("( 2.5.4.4 NAME ( 'sn' 'surname' ) SUP name )"),
            vec!["sn", "surname"]
        );
        assert!(definition_names("( 1.2.3 DESC 'no name' )").is_empty());
    }
}

/// This app's own journal: the user unit it is installed as.
#[derive(Serialize, Debug)]
pub struct AppLog {
    pub unit: &'static str,
    /// Oldest first.
    pub lines: Vec<String>,
    pub error: Option<String>,
}

/// `lines` newest lines of the app's user unit's journal.
pub async fn app_log(lines: usize) -> AppLog {
    let n = lines.to_string();
    let unit = crate::service::UNIT;
    match output(&[
        "journalctl",
        "--user",
        "-u",
        unit,
        "-n",
        &n,
        "--no-pager",
        "-o",
        "short-iso",
    ])
    .await
    {
        Ok(t) => AppLog {
            unit,
            lines: t.lines().map(str::to_string).collect(),
            error: None,
        },
        Err(e) => AppLog {
            unit,
            lines: vec![],
            error: Some(short(&e)),
        },
    }
}
