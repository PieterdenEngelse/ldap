//! Everything about the directory server that can be checked anonymously,
//! for the status light in the header.
//!
//! Each check is ok, warn, fail or info. fail turns the light red, warn
//! yellow; info is a finding that describes the server without being a
//! fault - no StartTLS on a loopback-only server, a tree hidden from
//! anonymous readers by its ACL - and never changes the colour.

use std::time::{Duration, Instant};

use ldap3::exop::{WhoAmI, WhoAmIResp};
use ldap3::{Ldap, LdapConnAsync, LdapConnSettings, Scope, SearchEntry};
use serde::Serialize;

/// Per connect and per operation. A server that needs longer is not healthy.
const TIMEOUT: Duration = Duration::from_secs(3);
/// Slower than this for the whole connect is a warning.
const SLOW_MS: u128 = 500;

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub name: &'static str,
    /// "ok", "warn", "fail" or "info".
    pub state: &'static str,
    pub detail: String,
    pub ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    /// "healthy", "degraded" or "unhealthy".
    pub overall: &'static str,
    pub url: String,
    pub checks: Vec<Check>,
}

impl Status {
    /// True when the server could not be reached or read at all - the
    /// caller answers 502 then, so it never passes for a healthy one.
    pub fn unreachable(&self) -> bool {
        self.checks
            .iter()
            .any(|c| c.state == "fail" && matches!(c.name, "Connection" | "Root DSE"))
    }
}

fn check(
    name: &'static str,
    state: &'static str,
    detail: impl Into<String>,
    ms: Option<u64>,
) -> Check {
    Check {
        name,
        state,
        detail: detail.into(),
        ms,
    }
}

fn ms_since(t: Instant) -> u64 {
    t.elapsed().as_millis() as u64
}

/// Names for the extended operations OpenLDAP advertises, so the list reads
/// as words rather than OIDs.
fn extension_name(oid: &str) -> &str {
    match oid {
        "1.3.6.1.4.1.4203.1.11.1" => "Modify Password",
        "1.3.6.1.4.1.4203.1.11.3" => "Who am I",
        "1.3.6.1.4.1.1466.20037" => "StartTLS",
        "1.3.6.1.1.8" => "Cancel",
        "1.3.6.1.1.21.1" => "Start Transaction",
        "1.3.6.1.1.21.3" => "End Transaction",
        "1.3.6.1.4.1.4203.1.11.2" => "Refresh (dynamic objects)",
        "1.3.6.1.4.1.1466.101.119.1" => "Refresh (dynamic objects)",
        other => other,
    }
}

/// Host part of an ldap:// URL, for the LDAPS port probe.
fn host_of(url: &str) -> Option<&str> {
    let rest = url.split_once("://")?.1;
    let hostport = rest.split('/').next()?;
    if let Some(v6) = hostport.strip_prefix('[') {
        return v6.split(']').next();
    }
    hostport.split(':').next().filter(|h| !h.is_empty())
}

/// Whether `url` names this machine: localhost, 127.0.0.0/8 or ::1.
fn is_loopback(url: &str) -> bool {
    match host_of(url) {
        Some(h) if h.eq_ignore_ascii_case("localhost") => true,
        Some(h) => h
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback()),
        None => false,
    }
}

/// Whether the app's own connection to the directory is encrypted. An
/// unencrypted one to another machine is a failure and turns the light
/// red: binds, passwords and every result cross the network in clear text.
/// To this machine's loopback address it is fine, like the local socket:
/// nothing leaves the machine. `mode` is Config::connection_mode.
fn encryption_check(mode: &str, verify: bool, url: &str) -> Check {
    match (mode, verify) {
        ("plain", _) if is_loopback(url) => check(
            "Encryption",
            "ok",
            "the app's connection is unencrypted, but to this machine's loopback address: nothing crosses a network. To encrypt it anyway: LDAP_APP_STARTTLS=1 with LDAP_APP_CA_FILE",
            None,
        ),
        ("plain", _) => check(
            "Encryption",
            "fail",
            "the app's connection is unencrypted - binds and results cross in clear text. Set LDAP_APP_STARTTLS=1 with LDAP_APP_CA_FILE, or use an ldaps:// URL",
            None,
        ),
        ("ldapi", _) => check(
            "Encryption",
            "ok",
            "the app connects over the local socket; nothing crosses a network",
            None,
        ),
        (m, false) => check(
            "Encryption",
            "warn",
            format!("the app's connection is encrypted ({m}), but the server's certificate is not checked (LDAP_APP_TLS_NO_VERIFY=1)"),
            None,
        ),
        (m, true) => check(
            "Encryption",
            "ok",
            format!("the app's connection is encrypted ({m}) and the server's certificate checked"),
            None,
        ),
    }
}

/// `settings` is how the app connects (StartTLS, certificate checks); the
/// timeout is added here. `mode` and `verify` say how that protects the
/// connection, for the Encryption check.
pub async fn run(url: &str, settings: LdapConnSettings, mode: &str, verify: bool) -> Status {
    let mut checks = Vec::new();
    let encryption = encryption_check(mode, verify, url);

    // 1. Connection: TCP plus the LDAP handshake (and TLS, if configured).
    let t = Instant::now();
    let settings = settings.set_conn_timeout(TIMEOUT);
    let mut ldap = match LdapConnAsync::with_settings(settings, url).await {
        Ok((conn, ldap)) => {
            ldap3::drive!(conn);
            let ms = ms_since(t);
            checks.push(check(
                "Connection",
                "ok",
                format!("connected to {url}"),
                Some(ms),
            ));
            checks.push(encryption);
            ldap
        }
        Err(e) => {
            checks.push(check(
                "Connection",
                "fail",
                format!("{url}: {e}"),
                Some(ms_since(t)),
            ));
            checks.push(encryption);
            return finish(url, checks);
        }
    };

    // 2. Root DSE: the server's self-description, readable by anyone.
    let t = Instant::now();
    let attrs = vec![
        "namingContexts",
        "supportedLDAPVersion",
        "supportedExtension",
        "supportedSASLMechanisms",
        "subschemaSubentry",
        "configContext",
        "vendorName",
        "vendorVersion",
    ];
    let root = match ldap
        .with_timeout(TIMEOUT)
        .search("", Scope::Base, "(objectClass=*)", attrs)
        .await
        .and_then(|r| r.success())
    {
        Ok((mut entries, _)) if !entries.is_empty() => {
            let ms = ms_since(t);
            let e = SearchEntry::construct(entries.remove(0));
            let versions = e
                .attrs
                .get("supportedLDAPVersion")
                .cloned()
                .unwrap_or_default();
            let state = if ms as u128 > SLOW_MS { "warn" } else { "ok" };
            checks.push(check(
                "Root DSE",
                state,
                format!(
                    "readable; LDAP version {}{}",
                    if versions.is_empty() {
                        "unknown".into()
                    } else {
                        versions.join(", ")
                    },
                    if state == "warn" {
                        format!(" - slow, {ms} ms")
                    } else {
                        String::new()
                    }
                ),
                Some(ms),
            ));
            e.attrs
        }
        Ok(_) => {
            checks.push(check(
                "Root DSE",
                "fail",
                "the server returned no root DSE",
                Some(ms_since(t)),
            ));
            return finish_unbind(url, checks, ldap).await;
        }
        Err(e) => {
            checks.push(check("Root DSE", "fail", format!("{e}"), Some(ms_since(t))));
            return finish_unbind(url, checks, ldap).await;
        }
    };
    let get = |k: &str| root.get(k).cloned().unwrap_or_default();

    // 3. Who am I: the identity the server gives this connection.
    let t = Instant::now();
    match ldap
        .with_timeout(TIMEOUT)
        .extended(WhoAmI)
        .await
        .and_then(|r| r.success())
    {
        Ok((exop, _)) => {
            let who: WhoAmIResp = exop.parse();
            let id = if who.authzid.is_empty() {
                "anonymous".to_string()
            } else {
                who.authzid
            };
            checks.push(check(
                "Who am I",
                "ok",
                format!("the app connects as {id}"),
                Some(ms_since(t)),
            ));
        }
        Err(e) => checks.push(check("Who am I", "warn", format!("{e}"), Some(ms_since(t)))),
    }

    // 4. Naming contexts: the trees the server holds.
    let contexts = get("namingContexts");
    if contexts.is_empty() {
        checks.push(check(
            "Naming contexts",
            "warn",
            "the server announces no directory tree",
            None,
        ));
    } else {
        checks.push(check("Naming contexts", "ok", contexts.join(", "), None));
    }

    // 5. Each tree's top entry, read anonymously. Hidden is what a
    // restrictive ACL does, so it is information, not a fault.
    for ctx in &contexts {
        let t = Instant::now();
        let r = ldap
            .with_timeout(TIMEOUT)
            .search(ctx, Scope::Base, "(objectClass=*)", vec!["1.1"])
            .await;
        let ms = Some(ms_since(t));
        match r {
            Ok(res) if res.1.rc == 0 => checks.push(check(
                "Tree top entry",
                "ok",
                format!("{ctx} is readable anonymously"),
                ms,
            )),
            Ok(res) if res.1.rc == 32 || res.1.rc == 50 => checks.push(check(
                "Tree top entry",
                "info",
                format!("{ctx} is hidden from anonymous readers by the access rules"),
                ms,
            )),
            Ok(res) => checks.push(check(
                "Tree top entry",
                "warn",
                format!("{ctx}: {}", res.1),
                ms,
            )),
            Err(e) => checks.push(check("Tree top entry", "warn", format!("{ctx}: {e}"), ms)),
        }
    }

    // 6. Schema: object classes and attribute types.
    let subschema = get("subschemaSubentry")
        .into_iter()
        .next()
        .unwrap_or_else(|| "cn=Subschema".into());
    let t = Instant::now();
    match ldap
        .with_timeout(TIMEOUT)
        .search(
            &subschema,
            Scope::Base,
            "(objectClass=subschema)",
            vec!["objectClasses", "attributeTypes"],
        )
        .await
        .and_then(|r| r.success())
    {
        Ok((entries, _)) => {
            let ms = Some(ms_since(t));
            let e = entries.into_iter().next().map(SearchEntry::construct);
            let n = |k: &str| e.as_ref().and_then(|e| e.attrs.get(k)).map_or(0, Vec::len);
            let (oc, at) = (n("objectClasses"), n("attributeTypes"));
            if oc == 0 {
                checks.push(check(
                    "Schema",
                    "warn",
                    format!("{subschema} returned no object classes"),
                    ms,
                ));
            } else {
                checks.push(check(
                    "Schema",
                    "ok",
                    format!("{oc} object classes, {at} attribute types"),
                    ms,
                ));
            }
        }
        Err(e) => checks.push(check(
            "Schema",
            "warn",
            format!("{subschema}: {e}"),
            Some(ms_since(t)),
        )),
    }

    // 7. Extended operations the server offers.
    let exts = get("supportedExtension");
    let names: Vec<&str> = exts.iter().map(|o| extension_name(o)).collect();
    checks.push(check(
        "Extended operations",
        "info",
        if names.is_empty() {
            "none announced".into()
        } else {
            names.join(", ")
        },
        None,
    ));

    // 8. StartTLS: encryption upgrade on the plain port.
    let starttls = exts.iter().any(|o| o == "1.3.6.1.4.1.1466.20037");
    checks.push(check(
        "StartTLS",
        "info",
        if starttls {
            "offered - connections can be upgraded to encrypted"
        } else {
            "not offered - connections to this server are unencrypted"
        },
        None,
    ));

    // 9. LDAPS: the separate encrypted port.
    if let Some(host) = host_of(url) {
        let t = Instant::now();
        let open = tokio::time::timeout(
            Duration::from_secs(1),
            tokio::net::TcpStream::connect((host, 636)),
        )
        .await
        .is_ok_and(|r| r.is_ok());
        checks.push(check(
            "LDAPS (port 636)",
            "info",
            if open {
                format!("{host}:636 is open")
            } else {
                format!("nothing listens on {host}:636")
            },
            Some(ms_since(t)),
        ));
    }

    // 10. SASL mechanisms: ways to log in other than a simple bind.
    let sasl = get("supportedSASLMechanisms");
    checks.push(check(
        "SASL mechanisms",
        "info",
        if sasl.is_empty() {
            "none announced".into()
        } else {
            sasl.join(", ")
        },
        None,
    ));

    // 11. Monitor: runtime statistics, when the monitor backend is on and
    // readable to this connection.
    let t = Instant::now();
    let r = ldap
        .with_timeout(TIMEOUT)
        .search("cn=Monitor", Scope::Base, "(objectClass=*)", vec!["1.1"])
        .await;
    checks.push(check(
        "Monitor (cn=Monitor)",
        "info",
        match r {
            Ok(res) if res.1.rc == 0 => "readable - runtime statistics available".to_string(),
            Ok(res) if res.1.rc == 32 || res.1.rc == 50 => {
                "not available to anonymous readers (off, or hidden by the access rules)"
                    .to_string()
            }
            Ok(res) => format!("{}", res.1),
            Err(e) => format!("{e}"),
        },
        Some(ms_since(t)),
    ));

    // 12. Configuration tree, as announced.
    let config = get("configContext");
    if !config.is_empty() {
        checks.push(check(
            "Configuration",
            "info",
            format!("kept in the directory itself, under {}", config.join(", ")),
            None,
        ));
    }

    finish_unbind(url, checks, ldap).await
}

async fn finish_unbind(url: &str, checks: Vec<Check>, mut ldap: Ldap) -> Status {
    let _ = ldap.unbind().await;
    finish(url, checks)
}

fn finish(url: &str, checks: Vec<Check>) -> Status {
    let overall = if checks.iter().any(|c| c.state == "fail") {
        "unhealthy"
    } else if checks.iter().any(|c| c.state == "warn") {
        "degraded"
    } else {
        "healthy"
    };
    Status {
        overall,
        url: url.to_string(),
        checks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_parsing() {
        assert_eq!(host_of("ldap://127.0.0.1:389"), Some("127.0.0.1"));
        assert_eq!(
            host_of("ldap://ldap.example.org/"),
            Some("ldap.example.org")
        );
        assert_eq!(host_of("ldap://[::1]:389"), Some("::1"));
        assert_eq!(host_of("nonsense"), None);
    }

    #[test]
    fn unencrypted_is_red_socket_and_loopback_are_not() {
        let remote = "ldap://ldap.example.com:389";
        assert_eq!(encryption_check("plain", true, remote).state, "fail");
        assert_eq!(encryption_check("ldapi", true, "ldapi:///").state, "ok");
        assert_eq!(encryption_check("starttls", true, remote).state, "ok");
        assert_eq!(encryption_check("ldaps", false, remote).state, "warn");
        for local in [
            "ldap://127.0.0.1:389",
            "ldap://127.0.1.1",
            "ldap://localhost:389",
            "ldap://LOCALHOST",
            "ldap://[::1]:389",
        ] {
            assert_eq!(
                encryption_check("plain", true, local).state,
                "ok",
                "{local}"
            );
        }
        // a name that merely starts like one is not loopback
        assert_eq!(
            encryption_check("plain", true, "ldap://localhost.example.com").state,
            "fail"
        );
        assert_eq!(
            encryption_check("plain", true, "ldap://127.0.0.1.example.com").state,
            "fail"
        );
        let s = finish(
            "ldap://x",
            vec![encryption_check("plain", true, "ldap://x")],
        );
        assert_eq!(s.overall, "unhealthy");
        // red, but not a 502: the server itself answers
        assert!(!s.unreachable());
    }

    #[tokio::test]
    async fn unreachable_server_is_unhealthy() {
        let s = run("ldap://127.0.0.1:1", LdapConnSettings::new(), "plain", true).await;
        assert_eq!(s.overall, "unhealthy");
        assert!(s.unreachable());
        assert_eq!(s.checks[0].state, "fail");
    }
}
