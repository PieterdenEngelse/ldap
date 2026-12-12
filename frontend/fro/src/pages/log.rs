//! Log: every log there is around the directory, one tile each - slapd's
//! own log, the log level that decides what it holds, the change logs
//! overlays can keep, the status light's logs and this app's own. Summaries
//! are live where the server can be read; titles lead to where each log is
//! shown or set.
use super::monitor_topic::use_tick;
use super::tile::{Tile, H4, PRE};
use crate::api;
use crate::app::Route;
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

const SLAPD_COMMANDS: &str = "journalctl -u openldap -f            follow it
journalctl -u openldap --since today
journalctl -u openldap -g 'err=49'    failed binds";

const ACCESSLOG_EXAMPLE: &str = "dn: reqStart=20261212101500.000001Z,cn=accesslog
reqType: modify
reqDN: uid=jdoe,ou=people,dc=example,dc=local
reqAuthzID: cn=admin,ou=services,dc=example,dc=local
reqMod: mail:= jdoe@example.org
reqResult: 0";

const APP_COMMANDS: &str = "journalctl --user -u ldap.service -f
ls ~/.local/state/ldap/logs";

#[component]
pub fn Log() -> Element {
    let slapd = use_resource(api::admin_slapd);
    let config = use_resource(api::admin_config);
    let monitor = use_resource(api::admin_monitor);
    let logs = use_resource(|| async {
        let mut out = vec![];
        for s in ["healthy", "degraded", "unhealthy"] {
            out.push((s, api::status_log(s).await.ok().and_then(|l| l.total_lines)));
        }
        out
    });

    // slapd's journal: lines read, results that were not success, newest time.
    let journal_summary = match &*slapd.read() {
        Some(Ok(s)) if s.journal_error.is_none() && s.error.is_none() => {
            let failed = s
                .journal
                .iter()
                .filter(|l| l.contains("err=") && !l.contains("err=0 "))
                .count();
            let newest = s
                .journal
                .last()
                .and_then(|l| l.split_whitespace().next())
                .unwrap_or("-")
                .replace('T', " ");
            format!(
                "{}'s journal: newest line {newest}; {failed} of the last {} lines report a result other than success.",
                s.unit.clone().unwrap_or_default(),
                s.journal.len()
            )
        }
        Some(Ok(s)) => format!(
            "slapd's journal cannot be read here: {}",
            s.error
                .clone()
                .or(s.journal_error.clone())
                .unwrap_or_default()
        ),
        _ => "What slapd writes about every connection and request.".to_string(),
    };

    // The level: from cn=config, else cn=Monitor's cn=Log.
    let level = match &*config.read() {
        Some(Ok(t)) => t.entry("cn=config").map(|e| e.values("olcLogLevel")),
        _ => None,
    }
    .filter(|v| !v.is_empty())
    .or_else(|| match &*monitor.read() {
        Some(Ok(t)) => t
            .entry("cn=Log,cn=Monitor")
            .map(|e| e.values("monitorLogLevel"))
            .filter(|v| !v.is_empty()),
        _ => None,
    });
    let level_summary = match &level {
        Some(v) => format!("olcLogLevel is {} - what goes into slapd's log.", v.join(" ")),
        None => "olcLogLevel decides what goes into slapd's log; not readable without the admin identity.".to_string(),
    };

    // Change-log overlays: configured (cn=config) or built in (cn=Monitor).
    let configured: Vec<String> = match &*config.read() {
        Some(Ok(t)) => t
            .entries
            .iter()
            .filter_map(|e| e.first("olcOverlay"))
            .map(|o| o.rsplit('}').next().unwrap_or(&o).to_string())
            .collect(),
        _ => vec![],
    };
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
    let state = |name: &str| {
        if configured.iter().any(|c| c == name) {
            "on"
        } else if built_in.iter().any(|b| b == name) {
            "built in, off"
        } else {
            "unknown"
        }
    };
    let changes_summary = format!(
        "Who changed what, kept by an overlay: accesslog {}, auditlog {}.",
        state("accesslog"),
        state("auditlog")
    );

    let status_summary = match &*logs.read() {
        Some(l) => format!(
            "One file per colour of the status light: {}.",
            l.iter()
                .map(|(s, n)| format!(
                    "{} {} lines",
                    match *s {
                        "healthy" => "green",
                        "degraded" => "yellow",
                        _ => "red",
                    },
                    n.unwrap_or(0)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        None => "One file per colour of the status light.".to_string(),
    };

    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Log" }
        p { class: "mb-4 text-sm text-base-content/80",
            "Every log around the directory: what slapd writes, what decides that, the change logs it can keep in the directory itself, and the logs this app keeps."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            Tile { title: "slapd's log", to: Route::MonitorTopic { topic: "log".into() }, summary: journal_summary,
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "slapd writes its log to syslog; on a systemd machine the journal collects it, under slapd's unit. At the usual level, stats, every connection gets a number (conn=) and every request on it another (op=): one line says what was asked, a RESULT line how it ended (err=, 0 for success), how long it waited (qtime) and took (etime)."
                }
                pre { class: PRE, "{SLAPD_COMMANDS}" }
                p { class: INFO_PARA_CLASS,
                    "The title opens it live: the newest 200 lines, a filter, and the results counted by code. Reading another service's journal needs the systemd-journal group - or wheel on many systems."
                }
            }
            Tile { title: "Log level", to: Route::ConfigTopic { topic: "cn-config".into() }, summary: level_summary,
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "olcLogLevel on cn=config decides what slapd writes: one or more of none, stats, stats2, acl, conns, filter, config, sync and others. stats is the default and enough day to day; acl shows which access rule decided each request, stats2 every entry a search returns. Both are loud - switch them on to debug, then off."
                }
                p { class: INFO_PARA_CLASS,
                    "The title leads to Config, cn=config, where olcLogLevel can be edited and the change is prepared for you to apply."
                }
            }
            Tile { title: "Change logs", to: Route::ConfigTopic { topic: "modules".into() }, summary: changes_summary, wide: true,
                div { class: "grid gap-x-8 lg:grid-cols-2",
                    div {
                        h4 { class: H4, "accesslog" }
                        p { class: INFO_PARA_CLASS,
                            "The accesslog overlay records operations as entries in a database of their own, usually cn=accesslog: who did what to which entry, when, and with which result. It is searchable with LDAP like any tree - (reqType=modify) for every change, (reqDN=uid=jdoe,...) for one entry's history - and keeps as long as olcAccessLogPurge says."
                        }
                        pre { class: PRE, "{ACCESSLOG_EXAMPLE}" }
                        p { class: INFO_PARA_CLASS,
                            "It is also what delta-syncrepl replication reads, so a replica receives only the changes."
                        }
                    }
                    div {
                        h4 { class: H4, "auditlog" }
                        p { class: INFO_PARA_CLASS,
                            "The auditlog overlay appends every change, as LDIF, to a plain file (olcAuditlogFile), with who made it and when. Simple and readable with any text tool, but not searchable through LDAP and never trimmed by slapd - rotate it yourself."
                        }
                        h4 { class: H4, "Which to use" }
                        p { class: INFO_PARA_CLASS,
                            "slapd's own log says that a modify happened and how it ended, not what it changed. For an audit trail of the data - who changed whose mail address - one of these overlays is needed. The title leads to Config, Modules and overlays, where either can be prepared."
                        }
                    }
                }
            }
            Tile { title: "Status light logs", to: Route::MonitorTopic { topic: "history".into() }, summary: status_summary,
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "This app writes a line each time the header's status light changes colour, or stays the same colour for a different reason - one file per colour, status_healthy.log, status_degraded.log and status_unhealthy.log, in ~/.local/state/ldap/logs (LDAP_APP_LOG_DIR changes that)."
                }
                p { class: INFO_PARA_CLASS,
                    "Each line has the time, whether it was the first check after the app started, and every reason. The title shows the newest entries of each."
                }
            }
            Tile { title: "This app's log", to: Route::AppLog {}, summary: "The backend's own output, in its systemd user unit's journal.".to_string(),
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "The app's backend runs as the user service ldap.service; what it prints - startup, settings it refused, errors - goes to that unit's journal. Run in a shell with just run, it prints to the terminal instead."
                }
                pre { class: PRE, "{APP_COMMANDS}" }
            }
        }
    }
}

/// /log/app: this app's own journal, live - newest first, filterable.
#[component]
pub fn AppLog() -> Element {
    let tick = use_tick();
    let log = use_resource(move || {
        let _ = tick();
        api::admin_app_log()
    });
    let mut filter = use_signal(String::new);
    let l = match &*log.read() {
        None => return rsx! { p { class: "opacity-70", "Reading the journal…" } },
        Some(Err(e)) => return rsx! { p { class: "text-error", "Backend unreachable: {e}" } },
        Some(Ok(l)) => l.clone(),
    };
    let f = filter().to_lowercase();
    let lines: Vec<String> = l
        .lines
        .iter()
        .rev()
        .filter(|x| f.is_empty() || x.to_lowercase().contains(&f))
        .cloned()
        .collect();
    let unit = l.unit.clone().unwrap_or_default();
    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::Log {}, "Log" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "This app's log" }
        }
        p { class: "mb-4 text-sm text-base-content/80",
            "The backend's own output, from the journal of its user unit {unit}: the newest 200 lines, newest first. Read again every 10 seconds."
        }
        if let Some(e) = &l.error {
            p { class: "mb-4 max-w-3xl text-sm text-warning",
                "The journal could not be read: {e}. It exists once the app runs as the user service (just install-service); run with just run, the app prints to its terminal instead."
            }
        }
        div { class: "card w-full bg-base-100 shadow",
            div { class: "card-body gap-2 p-4",
                div { class: "flex flex-wrap items-center gap-2",
                    h2 { class: "text-sm font-semibold", "Journal of {unit}" }
                    InfoButton { title: "This app's journal",
                        body: "What the backend prints goes to the journal of its systemd user unit, as journalctl --user -u ldap.service shows it. systemd's own lines - started, stopped, how much memory and processor time the run used - are mixed in.\n\nThe backend logs at startup (where it listens, which directory it talks to), when it refuses a setting, and when a request fails. A quiet log is a healthy one: requests that work are not logged.\n\nThe filter matches any text: WARN or ERROR for problems, Started for each start."
                    }
                    input {
                        class: "input input-sm input-bordered ml-auto w-64 font-mono text-xs",
                        placeholder: "filter, e.g. ERROR",
                        value: "{filter}",
                        oninput: move |e: Event<FormData>| filter.set(e.value()),
                    }
                }
                div { class: "max-h-[70vh] overflow-y-auto font-mono text-xs leading-relaxed",
                    if lines.is_empty() {
                        div { class: "text-base-content/60", "No lines." }
                    }
                    for (i , x) in lines.iter().enumerate() {
                        div {
                            key: "{i}",
                            class: if x.contains(" ERROR ") { "text-error" } else if x.contains(" WARN ") { "text-warning" } else { "text-base-content/80" },
                            "{x}"
                        }
                    }
                }
            }
        }
    }
}
