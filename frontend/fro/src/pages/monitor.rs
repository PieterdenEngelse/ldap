//! Monitor: how to see what the directory server is doing - the app's own
//! checks and their history, read live, and the server's service, log,
//! cn=Monitor and database file, described as openldap.nix sets them up.
use super::security::Term;
use super::tile::{Tile, H4, PRE};
use crate::api::{self, StatusLog};
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;

/// Every check the backend makes, by name: what it asks the server.
pub(super) const CHECKS: [(&str, &str); 13] = [
    (
        "Connection",
        "opens a connection to the server's address and times it",
    ),
    (
        "Encryption",
        "how the app's own connection is protected: plain, TLS, or the socket",
    ),
    (
        "Root DSE",
        "reads the server's self-description, the entry with the empty name",
    ),
    (
        "Who am I",
        "asks which identity the app's connection has (RFC 4532)",
    ),
    ("Naming contexts", "the trees the server holds"),
    (
        "Tree top entry",
        "reads the top entry of each tree: it exists, or the tree is empty",
    ),
    (
        "Schema",
        "reads the subschema entry and counts object classes and attributes",
    ),
    (
        "Extended operations",
        "the extended operations the root DSE announces",
    ),
    ("StartTLS", "whether the plain port can be upgraded to TLS"),
    (
        "LDAPS (port 636)",
        "whether anything listens on the TLS port",
    ),
    (
        "SASL mechanisms",
        "the login mechanisms other than a password the server offers",
    ),
    (
        "Monitor (cn=Monitor)",
        "whether runtime statistics can be read without logging in",
    ),
    (
        "Configuration",
        "where the root DSE says the configuration lives",
    ),
];

/// slapd's log levels: name, what it adds.
const LOG_LEVELS: [(&str, &str); 8] = [
    (
        "stats",
        "one line per connection, operation and result - set here",
    ),
    ("stats2", "every entry a search sends back"),
    ("conns", "connection management, in detail"),
    (
        "acl",
        "each access rule as it is tried - for debugging rules",
    ),
    ("filter", "how search filters are processed"),
    ("config", "configuration processing"),
    ("sync", "replication"),
    ("none", "only what must always be logged"),
];

const LOG_LINES: &str = "conn=14319 fd=14 ACCEPT from IP=127.0.0.1:35810 (IP=127.0.0.1:636)
conn=14318 op=4 SRCH base=\"cn=Subschema\" scope=0 deref=0 filter=\"(objectClass=subschema)\"
conn=14318 op=4 SRCH attr=objectClasses attributeTypes
conn=14318 op=4 SEARCH RESULT tag=101 err=0 qtime=0.000054 etime=0.004146 nentries=1 text=
conn=14318 op=5 SEARCH RESULT tag=101 err=32 ... nentries=0 text=
conn=14318 op=6 UNBIND
conn=14318 fd=13 closed";

const LOG_COMMANDS: &str = "$ journalctl -u openldap -f              follow it live
$ journalctl -u openldap --since today
$ journalctl -u openldap | grep 'err=49'  failed binds
$ journalctl -u openldap | grep 'not indexed'";

const SERVICE_COMMANDS: &str = "$ systemctl status openldap        running? since when?
$ sudo systemctl restart openldap  rebuilds cn=config first
$ systemctl cat openldap           the unit NixOS wrote";

const MONITOR_NIX: &str = "\"olcDatabase={2}monitor\".attrs = {
  objectClass = \"olcDatabaseConfig\";
  olcDatabase = \"{2}monitor\";
  olcAccess = [ \"{0}to * by dn.exact=${rootPeer} read by * none\" ];
};";

const MONITOR_READ: &str = "$ sudo ldapsearch -Y EXTERNAL -H ldapi:/// -LLL \\
    -b cn=Connections,cn=Monitor '(objectClass=*)' monitorCounter
$ sudo ldapsearch -Y EXTERNAL -H ldapi:/// -LLL \\
    -b cn=Operations,cn=Monitor '(objectClass=*)' monitorOpCompleted";

const SIZE_COMMANDS: &str = "$ sudo du -h /var/lib/openldap/data
$ sudo nix-shell -p lmdb --run 'mdb_stat -e /var/lib/openldap/data'";

/// One colour's log in brief: text class, colour name, newest entry (time,
/// reasons), total lines.
type LogSummary = (&'static str, &'static str, Option<(String, String)>, usize);

/// "[time] [KIND] status | reason; reason" into its time and reasons.
fn last_entry(log: &StatusLog) -> Option<(String, String)> {
    let line = log.content.as_deref()?.lines().last()?;
    let rest = line.strip_prefix('[')?;
    let (when, rest) = rest.split_once("] [")?;
    let (_, rest) = rest.split_once("] ")?;
    let (_, why) = rest.split_once(" | ")?;
    Some((when.replace('T', " ").replace('Z', " UTC"), why.to_string()))
}

/// "healthy" to "Healthy".
fn capitalised(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

#[component]
pub fn Monitor() -> Element {
    let status = use_resource(api::status);
    let slapd = use_resource(api::admin_slapd);
    let healthy = use_resource(|| api::status_log("healthy"));
    let degraded = use_resource(|| api::status_log("degraded"));
    let unhealthy = use_resource(|| api::status_log("unhealthy"));

    let s = status.read().clone();
    let (checks, overall, url) = match &s {
        Some(Ok(s)) => (
            s.checks.clone(),
            s.overall.clone().unwrap_or_default(),
            s.url.clone().unwrap_or_default(),
        ),
        _ => (Vec::new(), String::new(), String::new()),
    };
    let count = |state: &str| {
        checks
            .iter()
            .filter(|c| c.state.as_deref() == Some(state))
            .count()
    };
    let checks_summary = match &s {
        None => "Checking…".to_string(),
        Some(Err(e)) => format!("The app is not answering: {e}"),
        Some(Ok(_)) => format!(
            "{}: {} checks on {url} - {} passed, {} problems, {} failures, {} findings.",
            capitalised(&overall),
            checks.len(),
            count("ok"),
            count("warn"),
            count("fail"),
            count("info")
        ),
    };
    let monitor = checks
        .iter()
        .find(|c| c.name.as_deref() == Some("Monitor (cn=Monitor)"))
        .and_then(|c| c.detail.clone());
    let monitor_summary = match &monitor {
        Some(d) => format!("Runtime statistics as a tree of entries. Here: {d}."),
        None => {
            "Runtime statistics as a tree of entries: connections, operations, threads, uptime."
                .to_string()
        }
    };

    // The newest entry of each colour's log: colour, name, entry.
    let logs: Vec<LogSummary> = [
        ("text-success", "green", healthy.read().clone()),
        ("text-warning", "yellow", degraded.read().clone()),
        ("text-error", "red", unhealthy.read().clone()),
    ]
    .into_iter()
    .map(|(class, name, r)| match r {
        Some(Ok(l)) => (class, name, last_entry(&l), l.total_lines.unwrap_or(0)),
        _ => (class, name, None, 0),
    })
    .collect();
    let latest = logs
        .iter()
        .filter_map(|(_, name, e, _)| e.as_ref().map(|(when, _)| (when.clone(), *name)))
        .max();
    let perf = match &*slapd.read() {
        Some(Ok(s)) if s.journal_error.is_none() && s.error.is_none() => {
            Some(super::monitor_performance::analyse(&s.journal))
        }
        _ => None,
    };
    let perf_summary = match perf.as_ref().and_then(super::monitor_performance::median_p95) {
        Some((med, p95)) => format!(
            "Typical answer in {}, the slowest 1 in 20 over {} - from the last {} requests in slapd's log.",
            super::monitor_performance::ms(med),
            super::monitor_performance::ms(p95),
            perf.as_ref().map_or(0, |p| p.timed.len())
        ),
        None => "How fast the server answers: response times, throughput and queueing, measured.".to_string(),
    };
    let history_summary = match latest {
        Some((when, name)) => format!("The light last changed at {when}, to {name}."),
        None => "Each change of the status light, and why, kept per colour.".to_string(),
    };

    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Monitor" }
        p { class: "mb-4 text-sm text-base-content/80",
            "How to see what the directory server is doing: the app's own checks and their history, live, and where the server itself reports."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            Tile { title: "LDAP Performance", to: Route::MonitorTopic { topic: "performance".into() }, summary: perf_summary,
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "How fast this server answers, measured on the server itself rather than explained: the Concept page's performance tile says what makes a directory fast or slow; this one shows the figures."
                }
                p { class: INFO_PARA_CLASS,
                    "Response times come from slapd's own log: at olcLogLevel stats, OpenLDAP's default, every RESULT line carries etime - seconds from receiving the request to sending the answer - and qtime, the part of it spent waiting for a worker thread. Throughput and queueing come from cn=Monitor's counters, read twice to turn them into rates."
                }
                p { class: INFO_PARA_CLASS,
                    "The title opens the live page: median and 95th-percentile response time, the same per kind of operation, operations and bytes per second, waiting requests, unindexed searches and the five slowest requests with what they asked."
                }
                p { class: INFO_PARA_CLASS,
                    "It needs the journal (the app on the same machine as slapd, the user allowed to read it) and, for rates, the admin identity reading cn=Monitor."
                }
            }
            Tile { title: "Status checks", to: Route::MonitorTopic { topic: "checks".into() }, summary: checks_summary, wide: true,
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "Every 10 seconds the backend makes these checks, without logging in, and the header's status light sums them up. A problem turns it yellow, a failure red; a finding describes the server and never changes the colour. Right now:"
                }
                table { class: "table table-sm mt-3 text-sm",
                    thead {
                        tr {
                            th { "check" }
                            th { "what it asks" }
                            th { "result" }
                            th { class: "text-right", "time" }
                        }
                    }
                    tbody {
                        for (name , what) in CHECKS {
                            {
                                let c = checks.iter().find(|c| c.name.as_deref() == Some(name));
                                let state = c.and_then(|c| c.state.clone()).unwrap_or_default();
                                let class = match state.as_str() {
                                    "ok" => "text-success",
                                    "warn" => "text-warning",
                                    "fail" => "text-error",
                                    _ => "text-base-content/60",
                                };
                                let word = match state.as_str() {
                                    "ok" => "passed",
                                    "warn" => "problem",
                                    "fail" => "failure",
                                    "info" => "finding",
                                    _ => "not made",
                                };
                                let detail = c.and_then(|c| c.detail.clone()).unwrap_or_default();
                                let ms = c.and_then(|c| c.ms);
                                rsx! {
                                    tr { key: "{name}",
                                        td { class: "align-top font-medium whitespace-nowrap", "{name}" }
                                        td { class: "align-top text-base-content/70", "{what}" }
                                        td { class: "align-top",
                                            span { class: "font-medium {class}", "{word}" }
                                            if !detail.is_empty() { span { class: "text-base-content/80", " - {detail}" } }
                                        }
                                        td { class: "align-top whitespace-nowrap text-right tabular-nums text-base-content/60",
                                            if let Some(ms) = ms { "{ms} ms" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                p { class: INFO_PARA_CLASS,
                    "Not made means the server was not reached far enough for that check. The checks are anonymous on purpose: they see what any client sees, and need no password."
                }
            }
            Tile { title: "Status history", to: Route::MonitorTopic { topic: "history".into() }, summary: history_summary,
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "The backend writes a line each time the light changes colour, or stays the same colour for a different reason - one log per colour. The newest entry of each:"
                }
                for (class , name , entry , total) in logs {
                    div { key: "{name}", class: "mt-3 text-sm",
                        div {
                            span { class: "font-medium {class}", "{name}" }
                            span { class: "text-base-content/60", " - {total} lines" }
                        }
                        match entry {
                            Some((when, why)) => rsx! {
                                div { class: "font-mono text-xs text-base-content/60", "{when}" }
                                div { class: "text-base-content/80", "{why}" }
                            },
                            None => rsx! { div { class: "text-base-content/60", "not yet" } },
                        }
                    }
                }
                p { class: INFO_PARA_CLASS,
                    "The logs are in ~/.local/state/ldap/logs (LDAP_APP_LOG_DIR changes that). The status light's info button opens each in full."
                }
            }
            Tile { title: "The service", to: Route::MonitorTopic { topic: "service".into() },
                summary: "slapd runs as the systemd unit openldap.service, written by NixOS from openldap.nix.".to_string(),
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "slapd is the OpenLDAP server program. systemd starts it at boot, as the openldap user, and restarts it if it fails. Before each start NixOS rebuilds cn=config from openldap.nix and the openldap-cert unit makes sure the TLS certificate is valid."
                }
                pre { class: PRE, "{SERVICE_COMMANDS}" }
                p { class: INFO_PARA_CLASS,
                    "This app is a separate service, ldap.service, run by your user; the Home page's systemd tile is about that one, not slapd."
                }
            }
            Tile { title: "Log", to: Route::MonitorTopic { topic: "log".into() },
                summary: "slapd logs every connection, operation and result (olcLogLevel stats) to the systemd journal.".to_string(),
                wide: true,
                div { class: "grid gap-x-8 lg:grid-cols-2",
                    div {
                        h4 { class: H4, "What a line says" }
                        p { class: INFO_PARA_CLASS,
                            "Each connection gets a number (conn=), each request on it another (op=). A request's line says what was asked; its RESULT line how it ended: err=0 is success, any other number an LDAP result code - 32 no such object, 49 invalid credentials, 50 insufficient access. qtime is how long it waited, etime how long it took, in seconds. These are this app's own checks:"
                        }
                        pre { class: PRE, "{LOG_LINES}" }
                        p { class: INFO_PARA_CLASS,
                            "The status checks probe port 636 with a bare connection every 10 seconds, so the log also shows a closed (TLS negotiation failure) each time - the probe, not a fault."
                        }
                    }
                    div {
                        h4 { class: H4, "Reading it" }
                        pre { class: PRE, "{LOG_COMMANDS}" }
                        h4 { class: H4, "Log levels" }
                        p { class: INFO_PARA_CLASS,
                            "olcLogLevel in cn=config, set in openldap.nix, takes one or more of:"
                        }
                        table { class: "table table-sm mt-1 text-sm",
                            tbody {
                                for (level , what) in LOG_LEVELS {
                                    tr { key: "{level}",
                                        td { class: "align-top font-mono text-xs font-medium", "{level}" }
                                        td { class: "align-top text-base-content/80", "{what}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Tile { title: "cn=Monitor", to: Route::MonitorTopic { topic: "cn-monitor".into() }, summary: monitor_summary, wide: true,
                div { class: "grid gap-x-8 lg:grid-cols-2",
                    div {
                        p { class: "text-sm leading-relaxed text-base-content/80",
                            "The monitor backend is a database whose entries are slapd's own counters, made up the moment they are read: open and total connections, operations started and completed by kind, threads, the time it started, and one entry per database and listener. Any LDAP tool reads it, and monitoring systems such as Prometheus exporters scrape it."
                        }
                        p { class: INFO_PARA_CLASS,
                            "This slapd has the backend built in, but openldap.nix does not configure it, so there is no cn=Monitor - the status check's not available. Adding it is one database entry in openldap.nix, readable by root only:"
                        }
                        pre { class: PRE, "{MONITOR_NIX}" }
                    }
                    div {
                        h4 { class: H4, "Reading it, once it is there" }
                        pre { class: PRE, "{MONITOR_READ}" }
                        p { class: INFO_PARA_CLASS,
                            "To let this app show the numbers, the rule would need a by clause for an identity the app binds as - today it is anonymous, and opening cn=Monitor to anonymous readers tells anyone how busy the server is."
                        }
                        p { class: INFO_PARA_CLASS,
                            a {
                                class: "link link-primary",
                                href: "https://www.openldap.org/doc/admin26/monitoringslapd.html",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "OpenLDAP Admin Guide: monitoring"
                            }
                        }
                    }
                }
            }
            Tile { title: "Database size", to: Route::MonitorTopic { topic: "database-size".into() },
                summary: "The data is one LMDB file, data.mdb, which may grow to 10 MiB - the default ceiling, since openldap.nix sets none.".to_string(),
                summary_el: rsx! {
                    "The data is one "
                    Term { term: "lmdb", label: "LMDB" }
                    " file, data.mdb, which may grow to 10 MiB - the default ceiling, since openldap.nix sets none."
                },
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "All entries under dc=example,dc=local are in /var/lib/openldap/data/data.mdb, with a small lock.mdb beside it. The directory belongs to the openldap user, so looking needs sudo:"
                }
                pre { class: PRE, "{SIZE_COMMANDS}" }
                p { class: INFO_PARA_CLASS,
                    "mdb_stat -e shows the map size (the ceiling), the pages in use and the readers. When the pages in use near the map size, writes start failing; raise olcDbMaxSize in openldap.nix before then. Deleting entries frees pages for reuse but does not shrink the file."
                }
            }
        }
    }
}
