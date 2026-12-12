//! The Authentication page's Plugins tile: the pieces OpenLDAP can load or
//! switch on to change how logins work - password hash modules, overlays,
//! SASL mechanisms. The lists are what OpenLDAP 2.6 offers; each entry is
//! marked from the live server where it can be read: loaded modules and
//! configured overlays from cn=config, built-in overlays from cn=Monitor,
//! SASL mechanisms from the root DSE.
use super::tile::{Tile, H4};
use crate::api;
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;

/// Password hash modules shipped with OpenLDAP: module, schemes, what for.
const HASH_MODULES: [(&str, &str, &str); 4] = [
    (
        "argon2",
        "{ARGON2}",
        "slow, memory-hard hashing: the current recommendation for stored passwords",
    ),
    (
        "pw-pbkdf2",
        "{PBKDF2-SHA512} and kin",
        "PBKDF2, the iterated hash many other systems use - for passwords migrated from them",
    ),
    (
        "pw-sha2",
        "{SSHA512}, {SHA256} and kin",
        "salted SHA-2: better than the built-in {SSHA}, but fast, so cheap to guess",
    ),
    (
        "pw-totp",
        "{TOTP1}, {TOTP256}, {TOTP512}",
        "a TOTP secret as the password: the bind takes a one-time code instead",
    ),
];

/// Overlays and database options that change logins: name, what it does.
const AUTH_OVERLAYS: [(&str, &str); 4] = [
    (
        "ppolicy",
        "password policy: lock an account after wrong passwords, expire passwords, refuse reuse and short ones",
    ),
    (
        "otp",
        "a second factor: users with a TOTP or HOTP token bind with their password followed by the current code",
    ),
    (
        "remoteauth",
        "checks a bind's password against another directory, such as Active Directory, instead of a local hash",
    ),
    (
        "autoca",
        "issues client certificates from a CA kept in the directory, for passwordless SASL EXTERNAL over TLS",
    ),
];

/// SASL mechanisms (Cyrus SASL plugins, EXTERNAL built into slapd): name,
/// what it does.
const SASL_MECHS: [(&str, &str); 8] = [
    (
        "EXTERNAL",
        "identity from outside LDAP: the socket's uid, or a TLS client certificate",
    ),
    (
        "SCRAM-SHA-256",
        "proves the password without sending it; needs SCRAM secrets on the server",
    ),
    (
        "GSSAPI",
        "Kerberos tickets: single sign-on, no password to slapd",
    ),
    (
        "GS2-KRB5",
        "Kerberos through the newer GS2 bridge; same need for a realm",
    ),
    (
        "PLAIN",
        "name and password in clear, inside SASL - only over TLS",
    ),
    (
        "OTP",
        "one-time passwords (RFC 2444), from the SASL library's own store",
    ),
    (
        "DIGEST-MD5",
        "obsolete challenge-response (RFC 6331 retired it); still offered by many builds",
    ),
    (
        "CRAM-MD5",
        "obsolete challenge-response; needs passwords stored in clear",
    ),
];

#[component]
pub fn AuthPlugins() -> Element {
    let config = use_resource(api::admin_config);
    let monitor = use_resource(api::admin_monitor);
    let status = use_resource(api::status);

    // Loaded modules and configured overlays, if cn=config is readable.
    let (modules, configured, readable) = match &*config.read() {
        Some(Ok(t)) if !t.entries.is_empty() => (
            t.entries
                .iter()
                .flat_map(|e| e.values("olcModuleLoad"))
                .map(|m| {
                    m.rsplit('}')
                        .next()
                        .unwrap_or(&m)
                        .trim_end_matches(".so")
                        .to_string()
                })
                .collect::<Vec<_>>(),
            t.entries
                .iter()
                .filter_map(|e| e.first("olcOverlay"))
                .map(|o| o.rsplit('}').next().unwrap_or(&o).to_string())
                .collect::<Vec<_>>(),
            true,
        ),
        _ => (vec![], vec![], false),
    };
    // Overlays this slapd has built in, if cn=Monitor is readable.
    let built_in: Vec<String> = match &*monitor.read() {
        Some(Ok(t)) => t
            .entries
            .iter()
            .filter(|e| {
                e.dn()
                    .to_ascii_lowercase()
                    .ends_with(",cn=overlays,cn=monitor")
            })
            .filter_map(|e| e.first("monitoredInfo"))
            .collect(),
        _ => vec![],
    };
    let offered: Vec<String> = match &*status.read() {
        Some(Ok(s)) => s
            .checks
            .iter()
            .find(|c| c.name.as_deref() == Some("SASL mechanisms"))
            .and_then(|c| c.detail.clone())
            .map(|d| d.split(", ").map(str::to_string).collect())
            .unwrap_or_default(),
        _ => vec![],
    };

    let has = |list: &[String], name: &str| list.iter().any(|x| x.eq_ignore_ascii_case(name));
    let loaded: Vec<&str> = HASH_MODULES
        .iter()
        .map(|m| m.0)
        .filter(|m| has(&modules, m))
        .collect();
    let on: Vec<&str> = AUTH_OVERLAYS
        .iter()
        .map(|o| o.0)
        .filter(|o| has(&configured, o))
        .collect();
    let summary = if readable {
        format!(
            "Loaded: {}. Login overlays configured: {}. SASL mechanisms offered: {}.",
            if loaded.is_empty() {
                "no hash module".to_string()
            } else {
                loaded.join(", ")
            },
            if on.is_empty() {
                "none".to_string()
            } else {
                on.join(", ")
            },
            offered.len()
        )
    } else {
        "Modules, overlays and SASL mechanisms that change how logins work.".to_string()
    };

    // A status word and its class.
    let badge = |state: &'static str| match state {
        "on" => ("text-success", state),
        "available" => ("text-base-content/60", state),
        _ => ("text-base-content/40", state),
    };

    rsx! {
        Tile { title: "Plugins", to: Route::AuthenticationSub { sub: "plugins".into() }, summary, wide: true,
            p { class: "text-sm leading-relaxed text-base-content/80",
                "OpenLDAP's login can be extended without changing slapd itself: password hash schemes come as loadable modules, overlays add policy and second factors, and SASL mechanisms come as plugins of the Cyrus SASL library. The lists below are what OpenLDAP 2.6 offers; each is marked from this server where it can be read."
            }
            if !readable {
                p { class: "mt-2 text-sm text-warning",
                    "cn=config cannot be read, so nothing is marked loaded or configured: set LDAP_APP_ADMIN_URL (see Config)."
                }
            }
            div { class: "mt-2 grid gap-x-8 lg:grid-cols-3",
                div {
                    h4 { class: H4, "Password hash modules" }
                    p { class: INFO_PARA_CLASS,
                        "Loaded with olcModuleLoad on cn=module{{0}}; the scheme then goes in olcPasswordHash on the frontend, so passwords set from then on use it. Built in without a module: {{SSHA}}, {{SHA}}, {{SMD5}}, {{MD5}}, {{CRYPT}}, {{CLEARTEXT}}, and {{SASL}}, which hands the check to saslauthd."
                    }
                    table { class: "table table-sm mt-2 text-sm",
                        tbody {
                            for (name , schemes , what) in HASH_MODULES {
                                {
                                    let (class, word) = badge(if has(&modules, name) { "on" } else if readable { "available" } else { "unknown" });
                                    rsx! {
                                        tr { key: "{name}",
                                            td { class: "align-top",
                                                div { class: "font-mono text-xs font-medium", "{name}" }
                                                div { class: "text-xs {class}", "{word}" }
                                            }
                                            td { class: "align-top",
                                                div { class: "font-mono text-xs", "{schemes}" }
                                                div { class: "text-base-content/80", "{what}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div {
                    h4 { class: H4, "Overlays for login" }
                    p { class: INFO_PARA_CLASS,
                        "An overlay is switched on as a child entry of a database (Config, Modules and overlays prepares it). Built into slapd means no module to load first. Since 2.5, recording each user's last successful login needs no overlay: olcLastBind on the database writes pwdLastSuccess."
                    }
                    table { class: "table table-sm mt-2 text-sm",
                        tbody {
                            for (name , what) in AUTH_OVERLAYS {
                                {
                                    let state = if has(&configured, name) { "on" } else if has(&built_in, name) { "available" } else { "unknown" };
                                    let (class, word) = badge(state);
                                    let word = if state == "available" { "built in, off" } else { word };
                                    rsx! {
                                        tr { key: "{name}",
                                            td { class: "align-top",
                                                div { class: "font-mono text-xs font-medium", "{name}" }
                                                div { class: "text-xs {class}", "{word}" }
                                            }
                                            td { class: "align-top text-base-content/80", "{what}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div {
                    h4 { class: H4, "SASL mechanisms" }
                    p { class: INFO_PARA_CLASS,
                        "Plugins of the Cyrus SASL library slapd links to, except EXTERNAL, which slapd provides itself and lists only where an outside identity exists. Offered means the root DSE lists it - not that accounts exist for it."
                    }
                    table { class: "table table-sm mt-2 text-sm",
                        tbody {
                            for (name , what) in SASL_MECHS {
                                {
                                    let (class, word) = badge(if has(&offered, name) { "on" } else { "available" });
                                    let word = if word == "on" { "offered" } else { "not offered" };
                                    rsx! {
                                        tr { key: "{name}",
                                            td { class: "align-top",
                                                div { class: "font-mono text-xs font-medium", "{name}" }
                                                div { class: "text-xs {class}", "{word}" }
                                            }
                                            td { class: "align-top text-base-content/80", "{what}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
