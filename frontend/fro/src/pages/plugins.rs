//! Plugins: everything OpenLDAP 2.6 can load or build in - backends,
//! overlays, password modules, the contrib modules and SASL mechanisms -
//! not only what this server has. Each is marked from the live server where
//! it can be read: built in from cn=Backends/cn=Overlays,cn=Monitor, in use
//! from cn=Databases,cn=Monitor, loaded modules from cn=config, SASL
//! mechanisms from the status check. The lists come from the 2.6 manual
//! pages and source tree; change them with a new OpenLDAP release.
use super::tile::{Tile, H4, PRE};
use crate::api::{self, AdminTree};
use crate::app::Route;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use std::collections::HashSet;

const COLS: &str = "gap-x-6 lg:columns-3 xl:columns-4 [&_h4]:break-after-avoid [&_tr]:break-inside-avoid [&_p]:break-inside-avoid";

const BACKENDS: [(&str, &str); 15] = [
    ("mdb", "LMDB storage: the backend for data"),
    ("config", "cn=config: the configuration as entries"),
    ("ldif", "one LDIF file per entry; keeps cn=config on disk"),
    ("monitor", "cn=Monitor: live counters"),
    ("relay", "a database seen under a second name"),
    ("ldap", "proxy to another LDAP server"),
    ("meta", "proxy joining several servers into one tree"),
    ("asyncmeta", "meta, with requests sent without waiting"),
    ("null", "stores nothing; for testing"),
    ("dnssrv", "answers with referrals from DNS SRV records"),
    ("passwd", "/etc/passwd as read-only entries"),
    ("perl", "entries served by a Perl module"),
    ("sock", "entries served by a program over a socket"),
    ("sql", "entries mapped from SQL tables"),
    ("wt", "WiredTiger storage, experimental"),
];

/// Overlays, with the backend they come with when not slapd itself.
const OVERLAYS: [(&str, &str); 29] = [
    (
        "accesslog",
        "logs operations into a database, for audit and delta-syncrepl",
    ),
    ("auditlog", "writes every change to an LDIF file"),
    (
        "autoca",
        "a small certificate authority issuing certificates for entries",
    ),
    (
        "chain",
        "follows referrals for the client (comes with back-ldap)",
    ),
    ("collect", "collective attributes copied down from a parent"),
    (
        "constraint",
        "limits attribute values: pattern, size, count",
    ),
    ("dds", "dynamic entries that expire unless refreshed"),
    ("deref", "returns attributes of the entries a DN points to"),
    ("dyngroup", "groups whose members come from memberURL (old)"),
    (
        "dynlist",
        "dynamic groups and memberOf, worked out at search time",
    ),
    ("glue", "joins databases into one tree (used internally)"),
    (
        "homedir",
        "creates and removes home directories for Unix accounts",
    ),
    ("memberof", "keeps memberOf on the members of groups"),
    ("nestgroup", "membership through groups inside groups"),
    ("otp", "one-time passwords (HOTP, TOTP) at bind"),
    (
        "pbind",
        "checks binds against a remote server (comes with back-ldap)",
    ),
    ("pcache", "caches search results from a proxied server"),
    (
        "ppolicy",
        "password policy: lockout, expiry, history, quality",
    ),
    (
        "refint",
        "updates DN references when an entry is renamed or deleted",
    ),
    (
        "remoteauth",
        "checks passwords against another directory, such as AD",
    ),
    (
        "retcode",
        "answers chosen result codes, for testing clients",
    ),
    ("rwm", "rewrites DNs and remaps attributes"),
    ("seqmod", "runs changes to the same entry one after another"),
    (
        "sock",
        "hands operations to a program over a socket (comes with back-sock)",
    ),
    ("sssvlv", "server-side sorting and virtual list view"),
    ("syncprov", "the provider side of syncrepl replication"),
    (
        "translucent",
        "adds local attributes to entries from a remote server",
    ),
    ("unique", "keeps attribute values unique across the tree"),
    ("valsort", "sorts the values of multi-valued attributes"),
];

/// Password modules: module, schemes, from core or contrib.
const PASSWORD: [(&str, &str, &str); 8] = [
    (
        "argon2",
        "{ARGON2}: slow, memory-hard; the recommended hash",
        "core",
    ),
    (
        "pw-sha2",
        "{SHA256} {SSHA256} {SHA384} {SSHA384} {SHA512} {SSHA512}",
        "contrib",
    ),
    (
        "pw-pbkdf2",
        "{PBKDF2} {PBKDF2-SHA256} {PBKDF2-SHA512}",
        "contrib",
    ),
    (
        "pw-totp",
        "{TOTP1} {TOTP256} {TOTP512}: time-based one-time passwords",
        "contrib",
    ),
    ("pw-apr1", "{APR1}: Apache htpasswd MD5", "contrib"),
    (
        "pw-netscape",
        "{NS-MTA-MD5}: old Netscape mail server hashes",
        "contrib",
    ),
    (
        "pw-kerberos",
        "{K5KEY}: checks the password against Kerberos",
        "contrib",
    ),
    (
        "pw-radius",
        "{RADIUS}: checks the password against a RADIUS server",
        "contrib",
    ),
];

const CONTRIB: [(&str, &str); 28] = [
    (
        "acl",
        "extra access-rule plugins: posixGroup members, GSSAPI attributes",
    ),
    (
        "addpartial",
        "treats an add of an existing entry as a modify",
    ),
    (
        "adremap",
        "remaps attributes for clients written for Active Directory",
    ),
    (
        "allop",
        "returns operational attributes to clients asking for all",
    ),
    (
        "allowed",
        "allowedAttributes and allowedChildClasses, as AD clients expect",
    ),
    (
        "autogroup",
        "groups whose members are kept in step with a filter",
    ),
    ("cloak", "hides attributes unless asked for by name"),
    (
        "comp_match",
        "component matching on certificates (RFC 3687)",
    ),
    ("datamorph", "stores attribute values in compact forms"),
    ("denyop", "refuses chosen operations"),
    ("dsaschema", "loads schema for DSA-operational attributes"),
    (
        "dupent",
        "returns multi-valued attributes as duplicate entries",
    ),
    (
        "kinit",
        "keeps a Kerberos ticket for slapd's own connections",
    ),
    (
        "lastbind",
        "records each entry's last bind; 2.5 and later have olcLastBind in core",
    ),
    ("lastmod", "an entry recording the last modification"),
    (
        "noopsrch",
        "counts a search's entries without returning them",
    ),
    ("nops", "drops modifications that change nothing"),
    (
        "nssov",
        "answers Unix user and group lookups (NSS, PAM) from slapd",
    ),
    ("ppm", "password quality rules for ppolicy"),
    ("proxyOld", "accepts the old form of proxied authorisation"),
    ("rbac", "role-based access control (ANSI RBAC)"),
    ("samba4", "helper overlays for Samba 4"),
    (
        "smbk5pwd",
        "updates Samba and Kerberos hashes when a password changes",
    ),
    ("trace", "logs every operation, for debugging"),
    ("usn", "update sequence numbers, as AD's uSNChanged"),
    ("variant", "entries that share attributes of another entry"),
    ("vc", "the verify-credentials extended operation"),
    ("passwd", "the pw-* password modules above"),
];

const SASL: [(&str, &str); 14] = [
    ("EXTERNAL", "identity from outside LDAP: the local socket's user, or a TLS client certificate (built into slapd)"),
    ("SCRAM-SHA-256", "proves the password without sending it; also -1, -224, -384, -512"),
    ("SCRAM-SHA-256-PLUS", "SCRAM bound to the TLS channel"),
    ("GSSAPI", "Kerberos tickets: single sign-on"),
    ("GSS-SPNEGO", "Kerberos or NTLM, negotiated, as Windows does"),
    ("GS2-KRB5", "Kerberos through the GS2 bridge"),
    ("GS2-IAKERB", "Kerberos through a proxy to the KDC"),
    ("PLAIN", "name and password in clear: only over TLS"),
    ("LOGIN", "the same, an older non-standard form"),
    ("DIGEST-MD5", "challenge-response, obsolete (RFC 6331)"),
    ("CRAM-MD5", "challenge-response, obsolete"),
    ("OTP", "one-time passwords (S/KEY)"),
    ("NTLM", "Windows NTLM, obsolete"),
    ("ANONYMOUS", "no identity, with a trace string"),
];

/// What the live server says, where it could be read.
#[derive(Default, PartialEq, Clone)]
struct Here {
    monitor: bool,
    config: bool,
    backends: HashSet<String>,
    overlays: HashSet<String>,
    used_backends: HashSet<String>,
    used_overlays: HashSet<String>,
    modules: HashSet<String>,
    sasl: Option<HashSet<String>>,
}

fn values(t: &AdminTree, dn: &str, attr: &str) -> Vec<String> {
    t.entry(dn).map(|e| e.values(attr)).unwrap_or_default()
}

fn read_here(mon: Option<&AdminTree>, cfg: Option<&AdminTree>, sasl: Option<String>) -> Here {
    let mut h = Here::default();
    if let Some(m) = mon.filter(|m| m.entry("cn=Backends,cn=Monitor").is_some()) {
        h.monitor = true;
        h.backends = values(m, "cn=Backends,cn=Monitor", "monitoredInfo")
            .into_iter()
            .collect();
        h.overlays = values(m, "cn=Overlays,cn=Monitor", "monitoredInfo")
            .into_iter()
            .collect();
        for e in &m.entries {
            let dn = e.dn();
            if dn.ends_with(",cn=Databases,cn=Monitor") && dn.starts_with("cn=Database ") {
                h.used_backends.extend(e.values("monitoredInfo"));
                h.used_overlays.extend(e.values("monitorOverlay"));
            }
        }
    }
    if let Some(c) = cfg.filter(|c| !c.entries.is_empty()) {
        h.config = true;
        for e in &c.entries {
            for v in e.values("olcModuleLoad") {
                // "{0}argon2" or "argon2.la" -> "argon2"
                let v = v.rsplit('}').next().unwrap_or(&v).to_string();
                let v = v
                    .trim_end_matches(".la")
                    .trim_end_matches(".so")
                    .to_string();
                h.modules.insert(v);
            }
        }
    }
    h.sasl = sasl.map(|s| s.split(", ").map(str::to_string).collect());
    h
}

/// A status cell: in use, built in, loaded, offered, or not here.
#[component]
fn Mark(text: &'static str, level: u8) -> Element {
    let class = match level {
        3 => "font-medium text-success",
        2 => "text-base-content",
        1 => "text-base-content/50",
        _ => "text-base-content/40 italic",
    };
    rsx! { span { class: "{class}", "{text}" } }
}

/// One plugin's modal, from a kind tile: what it does, its state on this
/// server, and how a plugin of that kind is put to use.
#[component]
fn PluginInfo(
    kind: &'static str,
    name: &'static str,
    what: String,
    mark: &'static str,
    level: u8,
) -> Element {
    let (how, example) = match kind {
        "backends" => (
            format!("A backend is used by configuring a database with it: an olcDatabase entry under cn=config with the backend's own object class and its olcSuffix. man slapd-{name} lists its settings. Check what this slapd has built in with slapd -VVV."),
            format!("ldapsearch -Y EXTERNAL -H ldapi:/// -b cn=config \\\n  '(olcDatabase=*{name})' olcDatabase olcSuffix"),
        ),
        "overlays" => (
            format!("An overlay is added to one database as a child entry, olcOverlay={name}, with its own object class; man slapo-{name} lists its settings. If it is a module rather than built in, load it first with olcModuleLoad in cn=module{{0}},cn=config."),
            format!("ldapsearch -Y EXTERNAL -H ldapi:/// -b cn=config \\\n  '(olcOverlay=*{name})' olcOverlay"),
        ),
        "password-modules" => (
            format!("Loaded as a module with olcModuleLoad: {name}; its hash schemes can then be used in userPassword, and chosen for new passwords with olcPasswordHash on the frontend database, olcDatabase={{-1}}frontend."),
            "ldapsearch -Y EXTERNAL -H ldapi:/// -b cn=config \\\n  '(olcModuleLoad=*)' olcModuleLoad".to_string(),
        ),
        "contrib" => (
            format!("Loaded as a module with olcModuleLoad: {name}, when the distribution built it - look for {name}.so in the module directory. Its README in the source tree's contrib/slapd-modules/{name} says how to configure it."),
            "ldapsearch -Y EXTERNAL -H ldapi:/// -b cn=config \\\n  '(olcModuleLoad=*)' olcModuleLoad".to_string(),
        ),
        _ => (
            format!("A mechanism of the Cyrus SASL library on the server; slapd offers what the library's plugins provide. A client picks it with -Y {name}. The server lists what it offers in its root DSE."),
            format!("ldapsearch -x -H ldap://localhost -b '' -s base supportedSASLMechanisms\nldapwhoami -Y {name} -H ldap://localhost"),
        ),
    };
    rsx! {
        div { class: "max-w-2xl",
            p { class: "text-sm leading-relaxed text-base-content/80", "{what}" }
            p { class: INFO_PARA_CLASS,
                "On this server - installed: {installed_ready(mark).0}; ready: "
                Mark { text: installed_ready(mark).1, level: installed_ready(mark).2 }
            }
            h4 { class: "{H4} mt-4", "How it is used" }
            p { class: INFO_PARA_CLASS, "{how}" }
            pre { class: PRE, "{example}" }
        }
        WhereToFind { topic: "plugins" }
    }
}

/// A kind tile's summary: what the kind is, how many OpenLDAP offers, and
/// how many this server has at the top level (in use, loaded, offered).
fn kind_summary(
    what: &str,
    rows: &[(&'static str, String, &'static str, u8)],
    top: &str,
) -> String {
    let here = rows.iter().filter(|r| r.3 == 3).count();
    let ready = rows.iter().filter(|r| r.3 == 2).count();
    if rows.iter().all(|r| r.2 == "unknown") {
        return format!(
            "{what} {} in OpenLDAP 2.6; which this server has needs the admin connection.",
            rows.len()
        );
    }
    let ready = if ready > 0 {
        format!(", {ready} more ready")
    } else {
        String::new()
    };
    format!(
        "{what} {} in OpenLDAP 2.6; here {here} {top}{ready}.",
        rows.len()
    )
}

/// Whether a plugin is installed - in this slapd, built in or as a loaded
/// module - and whether it is ready, usable by configuration alone, from
/// its mark.
fn installed_ready(mark: &str) -> (&'static str, &'static str, u8) {
    match mark {
        "in use" => ("yes", "yes, in use", 3),
        "built in" => ("yes, built in", "yes", 2),
        "loaded" => ("yes, a loaded module", "yes", 2),
        "offered" => ("yes", "yes, offered", 3),
        "socket, certificates" => ("yes", "over ldapi:// or with a client certificate", 2),
        "not loaded" => ("not known: a module, not loaded", "no: load it first", 1),
        "not in this build" => ("no", "no", 0),
        "not offered" => ("no, or turned off", "no", 1),
        _ => ("unknown", "unknown", 0),
    }
}

/// A kind tile's modal table: each plugin a link to its own modal, with
/// whether it is installed and ready here.
#[component]
fn KindTable(kind: &'static str, rows: Vec<(&'static str, String, &'static str, u8)>) -> Element {
    rsx! {
        table { class: "table table-xs mt-1 text-xs",
            thead {
                tr { th { "Plugin" } th { "What it does" } th { "Installed" } th { "Ready" } }
            }
            tbody {
                for (name , what , mark , level) in rows {
                    tr { key: "{name}",
                        td { class: "align-top font-mono whitespace-nowrap",
                            InfoButton { title: name.to_string(), label: name.to_string(), wide: true,
                                PluginInfo { kind, name, what: what.clone(), mark, level }
                            }
                        }
                        td { class: "align-top text-base-content/80", "{what}" }
                        td { class: "align-top", "{installed_ready(mark).0}" }
                        td { class: "align-top",
                            Mark { text: installed_ready(mark).1, level: installed_ready(mark).2 }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PluginTable(rows: Vec<(&'static str, String, &'static str, u8)>) -> Element {
    rsx! {
        table { class: "table table-xs mt-1 text-xs",
            tbody {
                for (name , what , mark , level) in rows {
                    tr { key: "{name}",
                        td { class: "align-top font-mono whitespace-nowrap", "{name}" }
                        td { class: "align-top text-base-content/80", "{what}" }
                        td { class: "align-top whitespace-nowrap text-right", Mark { text: mark, level } }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Plugins() -> Element {
    let mon = use_resource(api::admin_monitor);
    let cfg = use_resource(api::admin_config);
    let status = use_resource(api::status);
    let sasl = match &*status.read() {
        Some(Ok(s)) => s
            .checks
            .iter()
            .find(|c| c.name.as_deref() == Some("SASL mechanisms"))
            .and_then(|c| c.detail.clone()),
        _ => None,
    };
    let mon_t = match &*mon.read() {
        Some(Ok(t)) => Some(t.clone()),
        _ => None,
    };
    let cfg_t = match &*cfg.read() {
        Some(Ok(t)) => Some(t.clone()),
        _ => None,
    };
    let h = read_here(mon_t.as_ref(), cfg_t.as_ref(), sasl);

    let unknown = |live: bool| {
        if live {
            ("not in this build", 0)
        } else {
            ("unknown", 0)
        }
    };
    let backends: Vec<_> = BACKENDS
        .iter()
        .map(|(n, w)| {
            let (m, l) = if h.used_backends.contains(*n) {
                ("in use", 3)
            } else if h.backends.contains(*n) {
                ("built in", 2)
            } else {
                unknown(h.monitor)
            };
            (*n, w.to_string(), m, l)
        })
        .collect();
    let overlays: Vec<_> = OVERLAYS
        .iter()
        .map(|(n, w)| {
            let (m, l) = if h.used_overlays.contains(*n) {
                ("in use", 3)
            } else if h.overlays.contains(*n) {
                ("built in", 2)
            } else if h.modules.contains(*n) {
                ("loaded", 2)
            } else {
                unknown(h.monitor)
            };
            (*n, w.to_string(), m, l)
        })
        .collect();
    let password: Vec<_> = PASSWORD
        .iter()
        .map(|(n, w, from)| {
            let (m, l) = if h.modules.contains(*n) {
                ("loaded", 3)
            } else if h.config {
                ("not loaded", 1)
            } else {
                ("unknown", 0)
            };
            (*n, format!("{w} ({from})"), m, l)
        })
        .collect();
    let contrib: Vec<_> = CONTRIB
        .iter()
        .map(|(n, w)| {
            let (m, l) = if h.modules.contains(*n) {
                ("loaded", 3)
            } else if h.config {
                ("not loaded", 1)
            } else {
                ("unknown", 0)
            };
            (*n, w.to_string(), m, l)
        })
        .collect();
    let sasl_rows: Vec<_> = SASL
        .iter()
        .map(|(n, w)| {
            let (m, l) = match &h.sasl {
                Some(s) if s.contains(*n) => ("offered", 3),
                Some(_) if *n == "EXTERNAL" => ("socket, certificates", 2),
                Some(_) => ("not offered", 1),
                None => ("unknown", 0),
            };
            (*n, w.to_string(), m, l)
        })
        .collect();

    let total = BACKENDS.len() + OVERLAYS.len() + PASSWORD.len() + CONTRIB.len() + SASL.len();
    let in_use = h
        .used_backends
        .iter()
        .filter(|b| BACKENDS.iter().any(|x| x.0 == b.as_str()))
        .count()
        + h.used_overlays.len()
        + h.modules.len();
    let summary = if h.monitor {
        format!(
            "{total} plugins OpenLDAP 2.6 offers, in five kinds. This server has {} backends and {} overlays built in, and uses {in_use} of them.",
            h.backends.len(),
            h.overlays.len()
        )
    } else {
        format!("{total} plugins OpenLDAP 2.6 offers, in five kinds; which this server has needs the admin connection.")
    };

    // The five kinds, one tile each: title, page slug, what it is, its
    // rows, the word for the ones this server uses.
    let kinds: Vec<(&'static str, &'static str, &'static str, Vec<_>, &'static str)> = vec![
        ("Backends", "backends", "Where a database's entries come from: one per database.", backends.clone(), "in use"),
        ("Overlays", "overlays", "Sit in front of a database and change what its operations do.", overlays.clone(), "in use"),
        ("Password modules", "password-modules", "Add schemes for userPassword, beyond the built-in {SSHA}, {SHA}, {SMD5}, {MD5}, {CRYPT} and {CLEARTEXT}.", password.clone(), "loaded"),
        ("Contrib modules", "contrib", "Shipped in the source tree's contrib/slapd-modules, maintained less closely than the core, and built only by some distributions.", contrib.clone(), "loaded"),
        ("SASL mechanisms", "sasl", "Plugins of the Cyrus SASL library rather than of slapd: what it offers is what the library on the server has.", sasl_rows.clone(), "offered"),
    ];

    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Plugins" }
        p { class: "mb-4 text-sm text-base-content/80",
            "The pieces OpenLDAP can add to slapd: built in when it is compiled, or loaded as modules at start."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            Tile { title: "All plugins", to: Route::PluginsTopic { topic: "all".into() }, summary, wide: true,
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "Everything OpenLDAP 2.6 offers, not only what this server has. Each is marked from the live server: "
                    Mark { text: "in use", level: 3 }
                    " configured on a database, or loaded; "
                    Mark { text: "built in", level: 2 }
                    " compiled into this slapd, ready to configure; "
                    Mark { text: "not loaded", level: 1 }
                    " a module that would have to be installed and loaded; "
                    Mark { text: "not in this build", level: 0 }
                    " needs a slapd built with it."
                }
                if !h.monitor || !h.config {
                    p { class: "mt-1 text-sm text-warning",
                        "Part of the server's state could not be read: built-in plugins come from cn=Monitor and loaded modules from cn=config, both through the admin connection."
                    }
                }
                div { class: "mt-3 {COLS}",
                    h4 { class: H4, "Backends ({BACKENDS.len()})" }
                    p { class: INFO_PARA_CLASS, "Where a database's entries come from: one per database." }
                    PluginTable { rows: backends }
                    h4 { class: H4, "Overlays ({OVERLAYS.len()})" }
                    p { class: INFO_PARA_CLASS, "Sit in front of a database and change what its operations do." }
                    PluginTable { rows: overlays }
                    h4 { class: H4, "Password modules ({PASSWORD.len()})" }
                    p { class: INFO_PARA_CLASS,
                        "Add schemes for userPassword. Built in without any module: {{SSHA}}, {{SHA}}, {{SMD5}}, {{MD5}}, {{CRYPT}} and {{CLEARTEXT}}."
                    }
                    PluginTable { rows: password }
                    h4 { class: H4, "Contrib modules ({CONTRIB.len()})" }
                    p { class: INFO_PARA_CLASS,
                        "Shipped in the source tree's contrib/slapd-modules, maintained less closely than the core, and built only by some distributions."
                    }
                    PluginTable { rows: contrib }
                    h4 { class: H4, "SASL mechanisms ({SASL.len()})" }
                    p { class: INFO_PARA_CLASS,
                        "Plugins of the Cyrus SASL library rather than of slapd: what it offers is what the library on the server has."
                    }
                    PluginTable { rows: sasl_rows }
                }
                WhereToFind { topic: "plugins" }
            }
            for (title, slug, what, rows, top) in kinds {
                Tile {
                    key: "{slug}",
                    title,
                    to: Route::PluginsTopic { topic: slug.into() },
                    summary: kind_summary(what, &rows, top),
                    wide: true,
                    p { class: "text-sm leading-relaxed text-base-content/80", "{what}" }
                    div { class: "mt-3", KindTable { kind: slug, rows } }
                    WhereToFind { topic: "plugins" }
                }
            }
        }
    }
}
