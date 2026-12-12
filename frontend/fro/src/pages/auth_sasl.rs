//! The Authentication page's SASL tile: how SASL logins work, what this
//! server offers and has set for them, read live - the mechanisms from the
//! root DSE, the olcSasl* and olcAuthz* settings from cn=config - and how
//! to try one.
use super::tile::{Tile, H4, PRE};
use crate::api;
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;

/// SASL-related settings on cn=config: attribute, OpenLDAP's default, what
/// it does.
const SETTINGS: [(&str, &str, &str); 5] = [
    (
        "olcSaslSecProps",
        "noanonymous,noplain",
        "which mechanisms are allowed: noplain refuses ones that send the password in clear, minssf= asks for encryption",
    ),
    (
        "olcAuthzRegexp",
        "none",
        "turns the name a SASL login produces into a dn in the tree",
    ),
    (
        "olcAuthzPolicy",
        "none",
        "whether one identity may act as another (authzTo, authzFrom)",
    ),
    (
        "olcSaslHost",
        "this machine's name",
        "the host name used by mechanisms that need one, such as GSSAPI",
    ),
    (
        "olcSaslRealm",
        "none",
        "the realm added to user names, for mechanisms that use realms",
    ),
];

const TRY: &str = "# EXTERNAL over the socket: who the kernel says you are
ldapwhoami -Y EXTERNAL -H ldapi:///

# root the same way - the server's olcRootDN here
sudo ldapwhoami -Y EXTERNAL -H ldapi:///

# a password mechanism, once accounts exist for it
ldapwhoami -Y SCRAM-SHA-256 -U jdoe -H ldap://127.0.0.1 -ZZ";

const MAPPING: &str = "olcAuthzRegexp: {0}uid=([^,]*),cn=scram,cn=auth
  uid=$1,ou=people,dc=example,dc=local";

#[component]
pub fn AuthSasl() -> Element {
    let status = use_resource(api::status);
    let config = use_resource(api::admin_config);

    let offered: Vec<String> = match &*status.read() {
        Some(Ok(s)) => s
            .checks
            .iter()
            .find(|c| c.name.as_deref() == Some("SASL mechanisms"))
            .and_then(|c| c.detail.clone())
            .filter(|d| d != "none announced")
            .map(|d| d.split(", ").map(str::to_string).collect())
            .unwrap_or_default(),
        _ => vec![],
    };
    let (tree, readable) = match &*config.read() {
        Some(Ok(t)) => (Some(t.clone()), !t.entries.is_empty()),
        _ => (None, false),
    };
    let global = tree.as_ref().and_then(|t| t.entry("cn=config").cloned());
    let identity = tree
        .as_ref()
        .filter(|t| t.admin.method.as_deref() == Some("EXTERNAL"))
        .and_then(|t| t.admin.identity.clone());

    let summary = match (&identity, offered.len()) {
        (Some(_), n) => format!(
            "{n} mechanisms offered. In use here: EXTERNAL on the local socket - root and this app log in with no password."
        ),
        (None, 0) => "Logins by named mechanism instead of a bare password.".to_string(),
        (None, n) => format!("{n} mechanisms offered by the server."),
    };

    rsx! {
        Tile { title: "SASL", to: Route::AuthenticationSub { sub: "sasl".into() }, summary, wide: true,
            div { class: "grid gap-x-8 lg:grid-cols-3",
                div {
                    h4 { class: H4, "How a SASL login works" }
                    p { class: INFO_PARA_CLASS,
                        "SASL, the Simple Authentication and Security Layer (RFC 4422), lets LDAP use logins defined elsewhere. The client names a mechanism in its bind; client and server then exchange that mechanism's messages inside bind requests - one round for EXTERNAL, two for SCRAM - until the server says yes or no."
                    }
                    p { class: INFO_PARA_CLASS,
                        "A successful login gives a name in the mechanism's own form, not a dn: uid=jdoe,cn=scram,cn=auth, or for EXTERNAL on the socket gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth. olcAuthzRegexp can map that to an entry in the tree; unmapped, the name itself is the identity the access rules see."
                    }
                    p { class: INFO_PARA_CLASS,
                        "Some mechanisms can also add a security layer that signs or encrypts the connection. With TLS in place that is rarely needed."
                    }
                    p { class: INFO_PARA_CLASS,
                        "slapd hands every mechanism except EXTERNAL to the Cyrus SASL library, which keeps its own settings in a slapd.conf of its own (/etc/sasl2/slapd.conf on most systems) and, for password mechanisms, its own password store (sasldb, set with saslpasswd2) unless told to check passwords elsewhere."
                    }
                }
                div {
                    h4 { class: H4, "This server" }
                    p { class: INFO_PARA_CLASS, "Offered, from the root DSE:" }
                    p { class: "mt-1 font-mono text-xs leading-relaxed",
                        if offered.is_empty() { "none announced" } else { {offered.join(", ")} }
                    }
                    p { class: INFO_PARA_CLASS,
                        "Offered is what the SASL library has plugins for, not what has accounts. Here only EXTERNAL is in use: root over the socket, the olcRootDN"
                        if let Some(id) = &identity { ", and this app as {id}" }
                        ". EXTERNAL is not in the list above because slapd offers it only on a connection that has an outside identity - the socket, or TLS with a client certificate."
                    }
                    p { class: INFO_PARA_CLASS, "Settings on cn=config:" }
                    table { class: "table table-sm mt-1 text-sm",
                        tbody {
                            for (attr , default , what) in SETTINGS {
                                {
                                    let now = global.as_ref().map(|e| e.values(attr)).filter(|v| !v.is_empty());
                                    let shown = match (&now, readable) {
                                        (Some(v), _) => v.join(" · "),
                                        (None, true) => format!("not set - default {default}"),
                                        (None, false) => "not read".to_string(),
                                    };
                                    rsx! {
                                        tr { key: "{attr}",
                                            td { class: "align-top",
                                                div { class: "font-mono text-xs font-medium", "{attr}" }
                                                div { class: "break-all font-mono text-xs text-base-content/60", "{shown}" }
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
                    h4 { class: H4, "Trying it" }
                    pre { class: PRE, "{TRY}" }
                    h4 { class: H4, "Setting up a password mechanism" }
                    p { class: INFO_PARA_CLASS,
                        "SCRAM needs secrets in its own salted form, so the Argon2 hashes in userPassword cannot serve it: the accounts go into the SASL library's store (saslpasswd2 -c jdoe), and a mapping turns its names into entries:"
                    }
                    pre { class: PRE, "{MAPPING}" }
                    p { class: INFO_PARA_CLASS,
                        "GSSAPI needs a Kerberos realm and a keytab for slapd instead. Both are set on cn=config through Config; this server has neither, and needs none while the socket covers administration."
                    }
                    p { class: INFO_PARA_CLASS,
                        a { class: "link link-primary", href: "https://www.openldap.org/doc/admin26/sasl.html", target: "_blank", rel: "noopener noreferrer",
                            "OpenLDAP Admin Guide: using SASL"
                        }
                    }
                }
            }
        }
    }
}
