//! Security: how the directory is protected - who may read and change what,
//! and how connections and passwords are kept safe. Topics to follow.
//!
//! The Encryption tile describes this server as it is set up - the local CA
//! and openldap.nix - so change it together with those.
use crate::api::{self, Health, Status};
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

const PRE_CLASS: &str =
    "mt-2 overflow-x-auto rounded-box bg-base-200 p-3 font-mono text-xs leading-relaxed";

const APP_SETTINGS: &str = "LDAP_APP_URL=ldaps://ldap.example.org   TLS from the start, port 636
LDAP_APP_STARTTLS=1                    upgrade an ldap:// connection
LDAP_APP_CA_FILE=/var/lib/local-ca/ca.pem
                                       trust this CA as well as the system's
LDAP_APP_TLS_NO_VERIFY=1               accept any certificate (lab only)";

const SERVER_CONFIG: &str = "olcTLSCertificateFile: /var/lib/openldap-tls/cert.pem
olcTLSCertificateKeyFile: /var/lib/openldap-tls/key.pem
olcTLSCACertificateFile: /var/lib/local-ca/ca.pem";

#[component]
pub fn Security() -> Element {
    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Security" }
        p { class: "mb-4 text-sm text-base-content/80",
            "How the directory is protected: who may read and change which entries, how connections are encrypted, and how passwords are stored."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            EncryptionTile {}
        }
    }
}

/// One status check's detail by name, from the live /api/status.
fn check_detail(s: &Option<Result<Status, String>>, name: &str) -> Option<String> {
    match s {
        Some(Ok(s)) => s
            .checks
            .iter()
            .find(|c| c.name.as_deref() == Some(name))
            .and_then(|c| c.detail.clone()),
        _ => None,
    }
}

/// How connections between this app and the directory are encrypted: what
/// the server offers and how the app is set to connect, both read live.
#[component]
fn EncryptionTile() -> Element {
    let status = use_resource(api::status);
    let health = use_resource(api::health);
    let s = status.read().clone();
    let h: Option<Health> = match &*health.read() {
        Some(Ok(h)) => Some(h.clone()),
        _ => None,
    };
    let unreadable = match (&s, &*health.read()) {
        (Some(Err(e)), _) | (_, Some(Err(e))) => Some(e.clone()),
        _ => None,
    };
    let starttls = check_detail(&s, "StartTLS");
    let ldaps = check_detail(&s, "LDAPS (port 636)");
    let offers_starttls = starttls.as_deref().map(|d| d.starts_with("offered"));
    let mode = h.as_ref().and_then(|h| h.connection.clone());
    let verify = h.as_ref().and_then(|h| h.tls_verify);
    let mode_text = match mode.as_deref() {
        Some("ldaps") => "LDAPS: TLS from the first byte",
        Some("starttls") => "StartTLS: upgraded to TLS before anything else is sent",
        Some("ldapi") => "the local socket: nothing crosses a network",
        Some("plain") => "unencrypted",
        _ => "…",
    };
    // The tile's own line: the state right now, in one sentence.
    let summary = match (mode.as_deref(), offers_starttls) {
        (Some("plain"), Some(false)) => {
            "Unencrypted right now: the server offers no TLS, and the app connects in plain text."
        }
        (Some("plain"), Some(true)) => {
            "The server offers StartTLS, but the app still connects in plain text."
        }
        (Some("starttls" | "ldaps"), _) => "The app's connection to the directory is encrypted.",
        (Some("ldapi"), _) => {
            "The app reaches the directory over the local socket, which never crosses a network."
        }
        _ => "Whether the connection between the app and the directory is encrypted.",
    };

    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    h2 { class: "card-title", "Encryption" }
                    InfoButton { title: "Encryption", wide: true,
                        if let Some(e) = unreadable {
                            p { class: "mb-2 text-sm text-error", "The live state below could not be read: {e}" }
                        }
                        div { class: "grid gap-x-8 lg:grid-cols-3",
                            div {
                                h4 { class: "text-sm font-semibold", "Two ways to encrypt" }
                                p { class: INFO_PARA_CLASS,
                                    "Without TLS everything between client and server crosses the network as plain text: the entries, the searches, and the password of every bind. Anyone who can see the traffic can read them."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "StartTLS" }
                                    " starts as a plain connection on port 389, then asks the server to switch to TLS with an extended operation (OID 1.3.6.1.4.1.1466.20037). Everything after the switch is encrypted. The server lists it in supportedExtension once it has a certificate."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "LDAPS" }
                                    " is TLS from the first byte on its own port, 636, with ldaps:// URLs. Not in the LDAP standard, but supported nearly everywhere."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Either way the client checks the server's certificate: it must be signed by a CA the client trusts and name the host it connected to. Skipping that check still encrypts, but no longer proves who is on the other end."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4513#section-3",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4513 §3: how StartTLS upgrades an LDAP connection to TLS"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "The server, right now" }
                                table { class: "table table-sm mt-2 text-sm",
                                    tbody {
                                        tr {
                                            td { class: "align-top font-medium whitespace-nowrap", "StartTLS" }
                                            td { class: "align-top text-base-content/80", {starttls.unwrap_or_else(|| "…".into())} }
                                        }
                                        tr {
                                            td { class: "align-top font-medium whitespace-nowrap", "LDAPS" }
                                            td { class: "align-top text-base-content/80", {ldaps.unwrap_or_else(|| "…".into())} }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Both need a certificate on the server. In cn=config it is three attributes on cn=config itself - on this server:"
                                }
                                pre { class: PRE_CLASS, "{SERVER_CONFIG}" }
                                p { class: INFO_PARA_CLASS,
                                    "With those set, StartTLS appears on port 389 by itself. LDAPS also needs ldaps:/// in the addresses slapd listens on. The status light reports both, so the change shows in this app as soon as the server makes it."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Here the certificate is not self-signed: a small certificate authority on this machine (/var/lib/local-ca) signs it, and the same CA signs GLPI's. A client then trusts one file, ca.pem, and the server certificate can be renewed without touching any client. On NixOS it is all declared in openldap.nix and local-ca.nix and re-issued automatically before it expires. TLS is offered, not required, so a client that connects in plain text still can - until the server is given olcSecurity: tls=1."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.openldap.org/doc/admin26/tls.html",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "OpenLDAP Admin Guide: giving the server a certificate for TLS"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "How this app connects" }
                                p { class: INFO_PARA_CLASS,
                                    "Right now: "
                                    span { class: "font-medium", "{mode_text}" }
                                    if mode.as_deref().is_some_and(|m| m != "plain") {
                                        if verify == Some(false) { ", accepting any certificate." } else { ", checking the certificate." }
                                    } else { "." }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The backend can use either kind of TLS. It is set in the backend's environment, ~/.config/ldap/env:"
                                }
                                pre { class: PRE_CLASS, "{APP_SETTINGS}" }
                                p { class: INFO_PARA_CLASS,
                                    "With StartTLS set and a server that cannot do it, the app fails with the server's reason rather than quietly falling back to plain text. The health check, the schema reads and the status light all connect the same way."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The certificate must chain to a CA the app trusts: the system's, plus the ones in LDAP_APP_CA_FILE - here /var/lib/local-ca/ca.pem. A CA file and LDAP_APP_TLS_NO_VERIFY=1 contradict each other, and the app refuses to start with both."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The status light watches this: an unencrypted connection turns it red, and encryption without a certificate check turns it yellow. The local socket (ldapi://) counts as safe, since it never leaves the machine."
                                }
                            }
                        }
                    }
                }
                p { class: "text-sm text-base-content/80", "{summary}" }
            }
        }
    }
}
