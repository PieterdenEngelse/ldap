//! The Authentication page's SASL tile: how SASL logins work, what this
//! server offers and has set for them, read live - the mechanisms from the
//! root DSE, the olcSasl* and olcAuthz* settings from cn=config - and how
//! to try one.
use super::tile::{Tile, H4, PRE};
use crate::api;
use crate::app::Route;
use crate::components::{LinkedText, TextTerm, INFO_PARA_CLASS};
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

/// The words in "How a SASL login works" that open their own modal.
const HOW_TERMS: &[TextTerm] = &[
    TextTerm {
        phrase: "SCRAM",
        title: "SCRAM: Salted Challenge Response Authentication Mechanism",
        body: "A password mechanism (RFC 5802; SCRAM-SHA-256 in RFC 7677) in which the password never crosses the wire. The server keeps a salt, an iteration count and two keys derived from the password - not the password itself.\n\nTwo round trips: the client sends its name and a random nonce; the server answers with its own nonce, the salt and the iteration count; the client sends a proof that it knows the password; the server answers with a signature proving it knows the keys too. So the client also learns it reached the real server.\n\nThe server needs those keys in a form SCRAM can use - a sasldb file, or a password stored in clear. A userPassword hashed with {ARGON2} or {SSHA} cannot serve it. A SCRAM login is named uid=<user>,cn=scram,cn=auth. Try it with ldapwhoami -Y SCRAM-SHA-256 -U <user> -H ldap://<host> -ZZ.",
        place: "scram",
    },
    TextTerm {
        phrase: "the mechanism's own form",
        title: "The name a SASL login produces",
        body: "After a SASL bind slapd builds a name from what the mechanism reported: uid=<user>,cn=<mechanism>,cn=auth, with ,cn=<realm> before cn=<mechanism> when the mechanism uses realms. EXTERNAL over the local socket gives gidNumber=<gid>+uidNumber=<uid>,cn=peercred,cn=external,cn=auth from the kernel; EXTERNAL with a TLS client certificate gives the certificate's subject.\n\nNothing under cn=auth is an entry - no such tree exists in the directory, and nothing is stored there. ldapwhoami prints the name a login got. Access rules can name it as it is (by dn.exact=\"uid=jdoe,cn=scram,cn=auth\"), or olcAuthzRegexp can turn it into a real entry's dn first.",
        place: "",
    },
    TextTerm {
        phrase: "olcAuthzRegexp",
        title: "olcAuthzRegexp: from a SASL name to an entry",
        body: "A setting on cn=config: an ordered list of pattern and replacement pairs ({0}, {1}, ...). slapd tests the SASL name against each pattern in turn - a POSIX extended regular expression, against the name in lower case - and the first one that matches wins.\n\nThe replacement is either a dn, with $1, $2 for the pattern's groups - uid=$1,ou=people,dc=example,dc=local - or an LDAP URL that searches for the entry, such as ldap:///ou=people,dc=example,dc=local??sub?(uid=$1); the search must find exactly one entry. With no match the SASL name itself is the identity. In slapd.conf the same directive is authz-regexp.",
        place: "authzregexp",
    },
    TextTerm {
        phrase: "Cyrus SASL library",
        title: "The Cyrus SASL library",
        body: "libsasl2, from Carnegie Mellon's Project Cyrus. slapd and the ldap* tools link against it for every mechanism except EXTERNAL, which slapd does itself. Each mechanism is a plugin in the library's plugin directory; saslpluginviewer lists the installed ones, and only those can appear in the root DSE's supportedSASLMechanisms.\n\nIt reads a settings file named after the program that uses it - slapd.conf, in /etc/sasl2 on most systems - with lines such as mech_list (which mechanisms to offer), pwcheck_method and auxprop_plugin: where password mechanisms find secrets - sasldb by default, or slapd to read userPassword from the directory.",
        place: "sasl",
    },
    TextTerm {
        phrase: "sasldb",
        title: "sasldb: Cyrus SASL's own password file",
        body: "A small database file - /etc/sasldb2 by default - in which the Cyrus SASL library keeps a secret per user and realm for its password mechanisms. It is separate from the directory: a user in sasldb needs no entry in the tree, and olcAuthzRegexp maps the login to one if access rules should see an entry.\n\nIt usually holds passwords in a recoverable form, so it must be readable by the user slapd runs as and by no one else. saslpasswd2 adds and changes users in it; sasldblistusers2 lists them.",
        place: "scram",
    },
    TextTerm {
        phrase: "saslpasswd2",
        title: "saslpasswd2: users in sasldb",
        body: "The command that writes sasldb. saslpasswd2 -c -u EXAMPLE.LOCAL jdoe creates jdoe in that realm and asks for the password; without -c it changes an existing user's password, -d deletes the user, -f names another file than /etc/sasldb2. Run it as root, or as a user who may write that file.\n\nIt writes the secret in the form every installed password mechanism needs at once. sasldblistusers2 shows who is in the file.",
        place: "scram",
    },
];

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
    let tree = match &*config.read() {
        Some(Ok(t)) => Some(t.clone()),
        _ => None,
    };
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
                SaslHow {}
                SaslServer {}
                SaslSetup {}
            }
        }
    }
}

/// How a SASL login works - a column of the SASL tile's modal, and the
/// modal behind "how they work" on the SASL sub-page.
#[component]
pub(super) fn SaslHow() -> Element {
    rsx! {
        div {
            h4 { class: H4, "How a SASL login works" }
            LinkedText { class: INFO_PARA_CLASS, terms: HOW_TERMS,
                text: "SASL, the Simple Authentication and Security Layer (RFC 4422), lets LDAP use logins defined elsewhere. The client names a mechanism in its bind; client and server then exchange that mechanism's messages inside bind requests - one round for EXTERNAL, two for SCRAM - until the server says yes or no.",
            }
            LinkedText { class: INFO_PARA_CLASS, terms: HOW_TERMS,
                text: "A successful login gives a name in the mechanism's own form, not a dn: uid=jdoe,cn=scram,cn=auth, or for EXTERNAL on the socket gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth. olcAuthzRegexp can map that to an entry in the tree; unmapped, the name itself is the identity the access rules see.",
            }
            LinkedText { class: INFO_PARA_CLASS, terms: HOW_TERMS,
                text: "Some mechanisms can also add a security layer that signs or encrypts the connection. With TLS in place that is rarely needed.",
            }
            LinkedText { class: INFO_PARA_CLASS, terms: HOW_TERMS,
                text: "slapd hands every mechanism except EXTERNAL to the Cyrus SASL library, which keeps its own settings in a slapd.conf of its own (/etc/sasl2/slapd.conf on most systems) and, for password mechanisms, its own password store (sasldb, set with saslpasswd2) unless told to check passwords elsewhere.",
            }
        }
    }
}

/// What this server offers and has set, read live - a column of the SASL
/// tile's modal, and the modal behind "what this server offers".
#[component]
pub(super) fn SaslServer() -> Element {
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
    rsx! {
        div {
            h4 { class: H4, "This server" }
            p { class: INFO_PARA_CLASS,
            "Offered, from the "
            super::security::Term { term: "dse", label: "root DSE" }
            ":"
        }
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
    }
}

/// Trying a mechanism and setting one up - a column of the SASL tile's
/// modal, and the modal behind "how to set one up".
#[component]
pub(super) fn SaslSetup() -> Element {
    rsx! {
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
