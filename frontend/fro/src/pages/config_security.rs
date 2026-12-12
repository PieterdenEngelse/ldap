//! Config's Security tile: every cn=config setting that guards the server,
//! with its value now - read live from cn=config through the admin
//! connection - its default, and what a server reachable from the network
//! should have. The Security page explains the ideas; this is where they
//! are set.
use super::tile::{Tile, H4};
use crate::api::{self, AdminTree};
use crate::app::Route;
use crate::components::{WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

/// Setting, the entry it lives on (None: cn=config itself, "{-1}frontend"
/// etc. otherwise), default, what it guards, what a networked server wants.
struct Row {
    attr: &'static str,
    on: Option<&'static str>,
    default: &'static str,
    what: &'static str,
    advice: &'static str,
    /// Show only whether it is set, never the value.
    secret: bool,
}

const fn r(
    attr: &'static str,
    on: Option<&'static str>,
    default: &'static str,
    what: &'static str,
    advice: &'static str,
) -> Row {
    Row {
        attr,
        on,
        default,
        what,
        advice,
        secret: false,
    }
}

const GROUPS: [(&str, &[Row]); 5] = [
    (
        "Conditions every client must meet",
        &[
            r(
                "olcSecurity",
                None,
                "none",
                "minimum encryption strength (ssf) per operation",
                "simple_bind=128: no password in plain text; tls=1 to demand TLS for everything",
            ),
            r(
                "olcRequires",
                None,
                "none",
                "conditions before any operation",
                "authc: a login first, ending anonymous reading",
            ),
            r(
                "olcDisallows",
                None,
                "none",
                "features switched off",
                "bind_anon: no anonymous bind at all",
            ),
            r(
                "olcAllows",
                None,
                "none",
                "old or risky features switched on",
                "keep empty: bind_v2, bind_anon_cred and the like reopen holes",
            ),
            r(
                "olcLocalSSF",
                None,
                "71",
                "the strength the local socket counts as",
                "71 is right: the socket never leaves the machine",
            ),
        ],
    ),
    (
        "TLS",
        &[
            r(
                "olcTLSCertificateFile",
                None,
                "none: no TLS",
                "the server's certificate",
                "a certificate from a CA the clients trust",
            ),
            r(
                "olcTLSCertificateKeyFile",
                None,
                "none",
                "its private key",
                "readable by slapd's user only",
            ),
            r(
                "olcTLSCACertificateFile",
                None,
                "none",
                "CAs trusted for client certificates",
                "the CA that signs the clients' certificates",
            ),
            r(
                "olcTLSProtocolMin",
                None,
                "the library's",
                "oldest TLS version accepted",
                "3.3 (TLS 1.2) or 3.4 (TLS 1.3)",
            ),
            r(
                "olcTLSCipherSuite",
                None,
                "the library's",
                "which ciphers TLS may use",
                "the library's default is reasonable",
            ),
            r(
                "olcTLSVerifyClient",
                None,
                "never",
                "whether clients must show a certificate",
                "demand for machines logging in with SASL EXTERNAL over TLS",
            ),
        ],
    ),
    (
        "Passwords and logins",
        &[
            r(
                "olcPasswordHash",
                Some("olcDatabase={-1}frontend"),
                "{SSHA}",
                "the hash new passwords are stored with",
                "{ARGON2} (module argon2), or {PBKDF2-SHA512}",
            ),
            Row {
                attr: "olcRootPW",
                on: Some("olcDatabase={1}mdb"),
                default: "none",
                what: "a password for the database's root identity",
                advice: "none, as here: root over the local socket needs no password",
                secret: true,
            },
            r(
                "olcSaslSecProps",
                None,
                "noanonymous,noplain",
                "which SASL mechanisms are allowed",
                "the default: no anonymous, no plain-text mechanisms without TLS",
            ),
            r(
                "olcAuthzRegexp",
                None,
                "none",
                "how SASL names map to entries",
                "only what logins need: each rule is a way to become an identity",
            ),
        ],
    ),
    (
        "Who may read and change",
        &[
            r(
                "olcAccess",
                Some("olcDatabase={0}config"),
                "root only",
                "who may read and change cn=config itself",
                "root manage; any other reader only for monitoring",
            ),
            r(
                "olcAccess",
                Some("olcDatabase={1}mdb"),
                "everyone reads everything",
                "the data tree's access rules",
                "end with by * none; never leave a database without rules",
            ),
            r(
                "olcRootDN",
                Some("olcDatabase={1}mdb"),
                "none",
                "the identity that passes every rule",
                "root over the local socket, never a network account",
            ),
        ],
    ),
    (
        "Limits against overload",
        &[
            r(
                "olcSizeLimit",
                None,
                "500",
                "entries one search may return",
                "the default; page large reads instead of raising it",
            ),
            r(
                "olcTimeLimit",
                None,
                "3600",
                "seconds one search may run",
                "lower, such as 60, on a busy server",
            ),
            r(
                "olcIdleTimeout",
                None,
                "0: never",
                "seconds before an idle connection is closed",
                "a few minutes on a networked server",
            ),
            r(
                "olcConnMaxPendingAuth",
                None,
                "1000",
                "queued requests on a connection not yet logged in",
                "the default",
            ),
        ],
    ),
];

fn dn_of(on: Option<&str>) -> String {
    match on {
        None => "cn=config".to_string(),
        Some(e) => format!("{e},cn=config"),
    }
}

/// The value now, or None when not set; Err when cn=config is unreadable.
fn now(t: &Option<AdminTree>, row: &Row) -> Result<Option<String>, ()> {
    let t = t.as_ref().filter(|t| !t.entries.is_empty()).ok_or(())?;
    let v = t
        .entry(&dn_of(row.on))
        .map(|e| e.values(row.attr))
        .unwrap_or_default();
    Ok(if v.is_empty() {
        None
    } else if row.secret {
        Some("set (value hidden)".to_string())
    } else if row.attr == "olcAccess" {
        Some(format!(
            "{} rule{}",
            v.len(),
            if v.len() == 1 { "" } else { "s" }
        ))
    } else {
        Some(v.join(", "))
    })
}

#[component]
pub(super) fn ConfigSecurityTile() -> Element {
    let cfg = use_resource(api::admin_config);
    let tree: Option<AdminTree> = match &*cfg.read() {
        Some(Ok(t)) => Some(t.clone()),
        _ => None,
    };
    let readable = tree.as_ref().is_some_and(|t| !t.entries.is_empty());
    let set = |attr: &str, on: Option<&str>| {
        tree.as_ref()
            .and_then(|t| t.entry(&dn_of(on)))
            .is_some_and(|e| !e.values(attr).is_empty())
    };
    let conditions = ["olcSecurity", "olcRequires", "olcDisallows"]
        .iter()
        .filter(|a| set(a, None))
        .count();
    let summary = if !readable {
        "Every cn=config setting that guards the server - TLS, password hashing, conditions on clients, access to cn=config, limits - with its default and what a networked server should have.".to_string()
    } else {
        format!(
            "TLS {}, passwords hashed with {}, {} of 3 client conditions set (olcSecurity, olcRequires, olcDisallows).",
            if set("olcTLSCertificateFile", None) { "offered" } else { "not set up" },
            tree.as_ref()
                .and_then(|t| t.entry("olcDatabase={-1}frontend,cn=config"))
                .and_then(|e| e.first("olcPasswordHash"))
                .unwrap_or_else(|| "{SSHA}, the default".into()),
            conditions
        )
    };

    rsx! {
        Tile { title: "Security", to: Route::ConfigTopic { topic: "security".into() }, summary, wide: true,
            p { class: "text-sm leading-relaxed text-base-content/80",
                "Every setting in cn=config that guards the server, with its value now, its default, and what a server reachable from the network should have. "
                Link { class: "link link-primary", to: Route::Security {}, "The Security page explains encryption, logins and access rules" }
                "; changes are prepared on "
                Link { class: "link link-primary", to: Route::ConfigTopic { topic: "cn-config".into() }, "Config, cn=config" }
                "."
            }
            if !readable {
                p { class: "mt-1 text-sm text-warning",
                    "cn=config could not be read through the admin connection, so the Now column is empty."
                }
            }
            div { class: "mt-3 gap-x-8 lg:columns-2 [&_h4]:break-after-avoid [&_tr]:break-inside-avoid",
                for (group , rows) in GROUPS {
                    div { key: "{group}", class: "mb-3 break-inside-avoid",
                        h4 { class: H4, "{group}" }
                        table { class: "table table-xs mt-1 text-xs",
                            thead { tr { th { "setting" } th { "now" } th { "default" } th { "for a networked server" } } }
                            tbody {
                                for row in rows.iter() {
                                    {
                                        let (val, class) = match now(&tree, row) {
                                            Err(()) => ("…".to_string(), "text-base-content/50"),
                                            Ok(None) => ("not set".to_string(), "text-base-content/50"),
                                            Ok(Some(v)) => (v, "font-medium"),
                                        };
                                        rsx! {
                                            tr { key: "{row.attr}{row.on.unwrap_or_default()}",
                                                td { class: "align-top",
                                                    div { class: "font-mono", "{row.attr}" }
                                                    div { class: "text-base-content/60", "{row.what}" }
                                                    if let Some(on) = row.on {
                                                        div { class: "font-mono text-base-content/50", "on {on}" }
                                                    }
                                                }
                                                td { class: "align-top break-all font-mono {class}", "{val}" }
                                                td { class: "align-top font-mono text-base-content/70", "{row.default}" }
                                                td { class: "align-top text-base-content/80", "{row.advice}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "On this server slapd listens only on 127.0.0.1 and the local socket, so the conditions are off and the limits at their defaults; before it listens on the network, olcSecurity simple_bind=128 and olcDisallows bind_anon are the first two to set."
            }
            WhereToFind { topic: "config-security" }
        }
    }
}
