//! Config's Database Section tile: what belongs to one database rather than
//! to the server as a whole - in slapd.conf the lines after a database
//! line, in cn=config an olcDatabase entry and its children. The tile and
//! its sub-page list this server's sections live from cn=config.
use super::tile::{Tile, H4, PRE};
use crate::api::{self, AdminEntry, AdminTree};
use crate::app::Route;
use crate::components::{InfoButton, INFO_PARA_CLASS, LABEL_CLASS};
use dioxus::prelude::*;

/// What goes in a database section: setting, what it is for.
const SECTION_SETTINGS: [(&str, &str); 10] = [
    (
        "olcSuffix",
        "the tree it holds: requests under this dn come here",
    ),
    (
        "olcRootDN",
        "the identity that passes this database's access rules",
    ),
    ("olcAccess", "this database's access rules"),
    (
        "olcLimits",
        "size and time limits for particular identities",
    ),
    ("olcSizeLimit, olcTimeLimit", "limits for everyone else"),
    ("olcReadOnly", "refuse changes"),
    ("olcDbDirectory", "where the backend keeps its files"),
    ("olcDbIndex", "the indexes"),
    (
        "olcDbMaxSize and other olcDb*",
        "the backend's own settings",
    ),
    (
        "olcOverlay=... children",
        "overlays acting on this database only",
    ),
];

const SECTION_EXAMPLE: &str = "# slapd.conf
database   mdb
suffix     \"dc=example,dc=local\"
directory  /var/lib/openldap/data
index      uid eq

# cn=config
dn: olcDatabase={1}mdb,cn=config
olcSuffix: dc=example,dc=local
olcDbDirectory: /var/lib/openldap/data
olcDbIndex: uid eq";

/// The database entries of cn=config, in order: (entry, its overlays).
fn sections(t: &AdminTree) -> Vec<(AdminEntry, Vec<AdminEntry>)> {
    t.entries
        .iter()
        .filter(|e| {
            let dn = e.dn().to_ascii_lowercase();
            dn.starts_with("olcdatabase=") && dn.matches(',').count() == 1
        })
        .map(|db| {
            let below = format!(",{}", db.dn().to_ascii_lowercase());
            let overlays = t
                .entries
                .iter()
                .filter(|e| e.dn().to_ascii_lowercase().ends_with(&below))
                .cloned()
                .collect();
            (db.clone(), overlays)
        })
        .collect()
}

/// "olcDatabase={1}mdb" to ("1", "mdb").
fn name_of(e: &AdminEntry) -> (String, String) {
    let n = e.first("olcDatabase").unwrap_or_default();
    match n.strip_prefix('{').and_then(|r| r.split_once('}')) {
        Some((i, kind)) => (i.to_string(), kind.to_string()),
        None => (String::new(), n),
    }
}

/// What a database of each kind is.
fn kind_text(kind: &str) -> &'static str {
    match kind {
        "frontend" => "Not a database: defaults every other database inherits. Its access rules are added after each database's own, its limits and password hash apply where a database sets none.",
        "config" => "cn=config itself - the configuration, as entries. Always number 0.",
        "mdb" => "Data in LMDB, the memory-mapped database: the usual backend for a directory's entries.",
        "monitor" => "slapd's own counters as entries under cn=Monitor, made up when read.",
        "ldap" | "meta" | "asyncmeta" => "A proxy: requests are passed on to other LDAP servers.",
        "ldif" => "Entries kept as LDIF files, one per entry - simple, slow, for small trees.",
        "relay" => "Another name for a tree held by another database.",
        _ => "A database with its own backend.",
    }
}

#[component]
pub(super) fn DatabaseSectionTile() -> Element {
    let config = use_resource(api::admin_config);
    let summary = match &*config.read() {
        Some(Ok(t)) if !t.entries.is_empty() => {
            let s = sections(t);
            let names: Vec<String> = s
                .iter()
                .map(|(db, ov)| {
                    let (_, kind) = name_of(db);
                    match (db.first("olcSuffix"), ov.len()) {
                        (Some(sfx), 0) => format!("{kind} ({sfx})"),
                        (Some(sfx), n) => format!("{kind} ({sfx}, {n} overlays)"),
                        (None, _) => kind,
                    }
                })
                .collect();
            format!("{} database sections: {}.", s.len(), names.join(", "))
        }
        _ => "What belongs to one database rather than to the whole server.".to_string(),
    };
    rsx! {
        Tile { title: "Database Section", to: Route::ConfigTopic { topic: "database-section".into() }, summary, wide: true,
            div { class: "grid gap-x-8 lg:grid-cols-3",
                div {
                    h4 { class: H4, "One database, one section" }
                    p { class: INFO_PARA_CLASS,
                        "slapd's configuration has two levels: global settings for the server as a whole - log level, TLS, threads, SASL - and one section per database for everything that belongs to that database alone. In slapd.conf a section is the lines after a database line, up to the next; in cn=config it is an olcDatabase entry with its settings as attributes and its overlays as child entries."
                    }
                    p { class: INFO_PARA_CLASS,
                        "The number in braces orders the sections. A request goes to the first database whose suffix its dn ends in, so a database holding a subtree must come before one holding the tree above it."
                    }
                    pre { class: PRE, "{SECTION_EXAMPLE}" }
                }
                div {
                    h4 { class: H4, "What goes in a section" }
                    table { class: "table table-sm mt-2 text-sm",
                        tbody {
                            for (attr , what) in SECTION_SETTINGS {
                                tr { key: "{attr}",
                                    td { class: "align-top font-mono text-xs font-medium", "{attr}" }
                                    td { class: "align-top text-base-content/80", "{what}" }
                                }
                            }
                        }
                    }
                }
                div {
                    h4 { class: H4, "Defaults and order" }
                    p { class: INFO_PARA_CLASS,
                        "The frontend, olcDatabase={{-1}}frontend, is a section too, but holds no data: its settings are defaults for every database. A database's own value wins; the frontend's access rules are added after each database's own."
                    }
                    p { class: INFO_PARA_CLASS,
                        "Two sections are always there: {{-1}}frontend and {{0}}config. Data databases follow from {{1}}; the monitor database, when configured, is one more."
                    }
                    p { class: INFO_PARA_CLASS,
                        "The title opens this server's sections, one tile each, with every setting read live."
                    }
                }
            }
        }
    }
}

/// /config/database-section: one tile per database section, live.
#[component]
pub(super) fn DatabaseSections(tree: AdminTree) -> Element {
    let s = sections(&tree);
    if s.is_empty() {
        return rsx! {};
    }
    rsx! {
        for (db , overlays) in s {
            {
                let (num, kind) = name_of(&db);
                let attrs: Vec<(String, Vec<String>)> = db
                    .attrs
                    .iter()
                    .filter(|(k, _)| !k.eq_ignore_ascii_case("objectClass") && !k.eq_ignore_ascii_case("olcDatabase"))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                rsx! {
                    div { key: "{db.dn()}", class: "card w-full max-w-xl bg-base-100 shadow",
                        div { class: "card-body gap-1 p-4",
                            div { class: "flex items-center gap-2",
                                h2 { class: "font-mono text-sm font-semibold", "{{{num}}}{kind}" }
                                InfoButton { title: format!("olcDatabase={{{num}}}{kind}"), body: kind_text(&kind).to_string() }
                            }
                            p { class: "text-sm text-base-content/80",
                                {match (db.first("olcSuffix"), kind.as_str()) {
                                    (Some(s), _) => format!("holds {s}"),
                                    // Fixed suffixes, not stored as olcSuffix.
                                    (None, "config") => "holds cn=config".to_string(),
                                    (None, "monitor") => "holds cn=Monitor".to_string(),
                                    _ => "holds no tree of its own".to_string(),
                                }}
                            }
                            p { class: "break-all font-mono text-xs text-base-content/50", "{db.dn()}" }
                            table { class: "table table-xs mt-2",
                                tbody {
                                    for (k , v) in attrs {
                                        tr { key: "{k}",
                                            td { class: "w-40 align-top font-mono font-medium", "{k}" }
                                            td { class: "align-top break-all font-mono text-base-content/80",
                                                for (i , x) in v.iter().enumerate() {
                                                    div { key: "{i}", "{x}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if !overlays.is_empty() {
                                p { class: "mt-2 {LABEL_CLASS} text-base-content/60",
                                    "Overlays: "
                                    {overlays.iter().filter_map(|o| o.first("olcOverlay")).collect::<Vec<_>>().join(", ")}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
