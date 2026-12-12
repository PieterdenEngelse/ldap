//! A Monitor sub-page: the live items of its topic, one tile each, read
//! again every 10 seconds. cn=Monitor and cn=config come through the admin
//! identity; the service and journal from systemd; the checks and their
//! history from the app itself.
use super::config_topic::AdminState;
use super::monitor::CHECKS;
use crate::api::{self, AdminTree, StatusLog};
use crate::app::Route;
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

const REFRESH_MS: u32 = 10_000;
/// LMDB's page size on this kind of machine: the OS page, 4 KiB.
const PAGE: f64 = 4096.0;

pub(super) const TOPICS: [(&str, &str, &str); 7] = [
    (
        "performance",
        "LDAP Performance",
        "How fast this server answers, measured: response times from slapd's log, throughput and queueing from cn=Monitor.",
    ),
    (
        "checks",
        "Status checks",
        "Every check the app makes, live: what it asks the server and what came back.",
    ),
    (
        "history",
        "Status history",
        "Each change of the status light, newest first, per colour.",
    ),
    (
        "service",
        "The service",
        "slapd's systemd unit, as systemd reports it now.",
    ),
    ("log", "Log", "The end of slapd's journal, newest first."),
    (
        "cn-monitor",
        "cn=Monitor",
        "slapd's own counters: connections, operations, threads, time, traffic.",
    ),
    (
        "database-size",
        "Database size",
        "How full each LMDB database is, from cn=Monitor.",
    ),
];

/// LDAP result codes as they appear in the log (err=), with their names.
const RESULT_CODES: [(&str, &str); 22] = [
    ("0", "success"),
    ("1", "operationsError"),
    ("2", "protocolError"),
    ("3", "timeLimitExceeded"),
    ("4", "sizeLimitExceeded"),
    ("7", "authMethodNotSupported"),
    ("8", "strongerAuthRequired"),
    ("10", "referral"),
    ("13", "confidentialityRequired"),
    ("14", "saslBindInProgress"),
    ("16", "noSuchAttribute"),
    ("19", "constraintViolation"),
    ("20", "attributeOrValueExists"),
    ("21", "invalidAttributeSyntax"),
    ("32", "noSuchObject"),
    ("34", "invalidDNSyntax"),
    ("48", "inappropriateAuthentication"),
    ("49", "invalidCredentials"),
    ("50", "insufficientAccessRights"),
    ("53", "unwillingToPerform"),
    ("65", "objectClassViolation"),
    ("68", "entryAlreadyExists"),
];

/// Operation kinds under cn=Operations,cn=Monitor.
const OPERATIONS: [&str; 10] = [
    "Bind", "Unbind", "Search", "Compare", "Modify", "Modrdn", "Add", "Delete", "Abandon",
    "Extended",
];

/// A signal that counts up every REFRESH_MS, for resources to re-read on.
pub(super) fn use_tick() -> Signal<u64> {
    let mut tick = use_signal(|| 0u64);
    use_future(move || async move {
        loop {
            gloo_timers::future::TimeoutFuture::new(REFRESH_MS).await;
            tick += 1;
        }
    });
    tick
}

/// A small tile: a title with its info button, then any content.
#[component]
pub(super) fn Item(title: String, info: String, children: Element) -> Element {
    rsx! {
        div { class: "card w-full max-w-sm bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "{title}" }
                    InfoButton { title: title.clone(), body: info }
                }
                {children}
            }
        }
    }
}

/// A big number under a label.
#[component]
pub(super) fn Figure(value: String, #[props(default)] note: String) -> Element {
    rsx! {
        div { class: "text-2xl font-semibold tabular-nums", "{value}" }
        if !note.is_empty() {
            div { class: "text-xs text-base-content/60", "{note}" }
        }
    }
}

#[component]
pub fn MonitorTopic(topic: String) -> Element {
    let Some((slug, title, intro)) = TOPICS.iter().find(|t| t.0 == topic).copied() else {
        return rsx! { p { "No such monitor topic: {topic}" } };
    };
    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::Monitor {}, "Monitor" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{title}" }
        }
        p { class: "mb-4 text-sm text-base-content/80", "{intro} Read again every 10 seconds." }
        match slug {
            "checks" => rsx! { Checks {} },
            "history" => rsx! { History {} },
            "service" => rsx! { Service {} },
            "log" => rsx! { Journal {} },
            "cn-monitor" => rsx! { MonitorTree {} },
            "performance" => rsx! { super::monitor_performance::Performance {} },
            _ => rsx! { DatabaseSize {} },
        }
    }
}

#[component]
fn Checks() -> Element {
    let tick = use_tick();
    let status = use_resource(move || {
        let _ = tick();
        api::status()
    });
    let s = status.read().clone();
    let checks = match &s {
        Some(Ok(s)) => s.checks.clone(),
        Some(Err(e)) => return rsx! { p { class: "text-error", "The app is not answering: {e}" } },
        None => return rsx! { p { class: "opacity-70", "Checking…" } },
    };
    rsx! {
        div { class: "flex flex-wrap items-start gap-4",
            for (name , what) in CHECKS {
                {
                    let c = checks.iter().find(|c| c.name.as_deref() == Some(name));
                    let state = c.and_then(|c| c.state.clone()).unwrap_or_default();
                    let (class, word) = match state.as_str() {
                        "ok" => ("text-success", "passed"),
                        "warn" => ("text-warning", "problem"),
                        "fail" => ("text-error", "failure"),
                        "info" => ("text-base-content/70", "finding"),
                        _ => ("text-base-content/50", "not made"),
                    };
                    let detail = c.and_then(|c| c.detail.clone()).unwrap_or_default();
                    let ms = c.and_then(|c| c.ms).map(|m| format!(" · {m} ms")).unwrap_or_default();
                    rsx! {
                        Item { key: "{name}", title: name.to_string(),
                            info: format!("This check {what}. A problem turns the status light yellow, a failure red; a finding describes the server and never changes the colour. Not made: the server was not reached far enough for it."),
                            div { class: "text-sm",
                                span { class: "font-medium {class}", "{word}" }
                                span { class: "text-base-content/60", "{ms}" }
                            }
                            div { class: "text-sm text-base-content/80", "{detail}" }
                        }
                    }
                }
            }
        }
    }
}

/// "[time] [KIND] status | reasons" into (time, first after start, reasons).
fn parse_line(line: &str) -> (String, bool, String) {
    let parse = || {
        let rest = line.strip_prefix('[')?;
        let (when, rest) = rest.split_once("] [")?;
        let (kind, rest) = rest.split_once("] ")?;
        let (_, why) = rest.split_once(" | ")?;
        Some((
            when.replace('T', " ").replace('Z', " UTC"),
            kind == "INIT",
            why.to_string(),
        ))
    };
    parse().unwrap_or_else(|| (String::new(), false, line.to_string()))
}

#[component]
fn History() -> Element {
    let tick = use_tick();
    let logs = use_resource(move || {
        let _ = tick();
        async move {
            let mut out: Vec<(&'static str, &'static str, Result<StatusLog, String>)> = vec![];
            for (status, class) in [
                ("unhealthy", "text-error"),
                ("degraded", "text-warning"),
                ("healthy", "text-success"),
            ] {
                out.push((status, class, api::status_log(status).await));
            }
            out
        }
    });
    let Some(logs) = logs.read().clone() else {
        return rsx! { p { class: "opacity-70", "Reading the logs…" } };
    };
    rsx! {
        div { class: "flex flex-wrap items-start gap-4",
            for (status , class , log) in logs {
                {
                    let name = match status { "healthy" => "Green", "degraded" => "Yellow", _ => "Red" };
                    let (path, entries, total) = match &log {
                        Ok(l) => (
                            l.log_path.clone().unwrap_or_default(),
                            l.content.clone().unwrap_or_default().lines().rev().take(15).map(parse_line).collect::<Vec<_>>(),
                            l.total_lines.unwrap_or(0),
                        ),
                        Err(_) => (String::new(), vec![], 0),
                    };
                    rsx! {
                        Item { key: "{status}", title: format!("{name} ({status})"),
                            info: format!("A line is written each time the light turns {status}, or stays {status} for a different reason. The newest 15 are here; the whole file is {path}. A first check after the app started is marked as such."),
                            div { class: "text-xs text-base-content/60", "{total} lines" }
                            if let Err(e) = &log {
                                div { class: "text-sm text-error", "{e}" }
                            }
                            if entries.is_empty() && log.is_ok() {
                                div { class: "text-sm text-base-content/60", "Not {status} since the log began." }
                            }
                            for (i , (when , init , why)) in entries.into_iter().enumerate() {
                                div { key: "{i}", class: "mt-1 text-xs",
                                    div { class: "font-mono {class}",
                                        "{when}"
                                        if init { span { class: "text-base-content/50", " · first after start" } }
                                    }
                                    div { class: "text-base-content/80", "{why}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Bytes as MiB with one decimal.
fn mib(bytes: f64) -> String {
    format!("{:.1} MiB", bytes / 1_048_576.0)
}

#[component]
fn Service() -> Element {
    let tick = use_tick();
    let slapd = use_resource(move || {
        let _ = tick();
        api::admin_slapd()
    });
    let s = match &*slapd.read() {
        None => return rsx! { p { class: "opacity-70", "Asking systemd…" } },
        Some(Err(e)) => return rsx! { p { class: "text-error", "Backend unreachable: {e}" } },
        Some(Ok(s)) => s.clone(),
    };
    if let Some(e) = &s.error {
        return rsx! {
            p { class: "max-w-3xl text-sm text-warning",
                "{e}. Set LDAP_APP_SLAPD_UNIT to the unit that runs slapd; the app must run on the same machine as slapd to see it."
            }
        };
    }
    let p = |k: &str| s.properties.get(k).cloned().unwrap_or_default();
    let num = |k: &str| p(k).parse::<f64>().ok();
    let memory = num("MemoryCurrent")
        .map(mib)
        .unwrap_or_else(|| "not tracked".into());
    let cpu = num("CPUUsageNSec")
        .map(|n| format!("{:.1} s", n / 1e9))
        .unwrap_or_else(|| "not tracked".into());
    let state = format!("{} ({})", p("ActiveState"), p("SubState"));
    let state_class = if p("ActiveState") == "active" {
        "text-success"
    } else {
        "text-error"
    };
    rsx! {
        div { class: "flex flex-wrap items-start gap-4",
            Item { title: "State".to_string(),
                info: "systemd's view of slapd: active (running) is normal; failed means it exited with an error and the journal says why; activating that it is starting. The unit is the one slapd runs as on this machine.".to_string(),
                div { class: "text-2xl font-semibold {state_class}", "{state}" }
                div { class: "text-xs text-base-content/60", {s.unit.clone().unwrap_or_default()} }
            }
            Item { title: "Running since".to_string(),
                info: "When slapd last started. A restart rebuilds the connection counters in cn=Monitor; on NixOS, a rebuild that changes slapd's configuration restarts it.".to_string(),
                div { class: "text-sm font-medium", {p("ActiveEnterTimestamp")} }
            }
            Item { title: "Restarts".to_string(),
                info: "How often systemd has restarted slapd after a crash since the unit was started. Anything above 0 is worth a look in the journal.".to_string(),
                Figure { value: p("NRestarts") }
            }
            Item { title: "Memory".to_string(),
                info: "Memory the unit uses now, as systemd counts it. LMDB maps the database file into memory, so this includes pages of data.mdb the kernel holds in its cache - it grows with the data and is given back when memory is short.".to_string(),
                Figure { value: memory }
            }
            Item { title: "CPU time".to_string(),
                info: "Processor time slapd has used since it started. A steadily climbing figure on an idle directory means something keeps searching - the journal shows what.".to_string(),
                Figure { value: cpu }
            }
            Item { title: "Tasks".to_string(),
                info: "Threads and processes in the unit: slapd's listener plus its worker threads (olcThreads) as they are in use.".to_string(),
                Figure { value: p("TasksCurrent"), note: format!("main PID {}", p("MainPID")) }
            }
            Item { title: "Unit file".to_string(),
                info: "The file systemd read the unit from. On NixOS it is generated into the Nix store from the NixOS configuration; elsewhere it comes with the package, overridable in /etc/systemd/system.".to_string(),
                div { class: "break-all font-mono text-xs", {p("FragmentPath")} }
            }
        }
    }
}

#[component]
fn Journal() -> Element {
    let tick = use_tick();
    let slapd = use_resource(move || {
        let _ = tick();
        api::admin_slapd()
    });
    let mut filter = use_signal(String::new);
    let s = match &*slapd.read() {
        None => return rsx! { p { class: "opacity-70", "Reading the journal…" } },
        Some(Err(e)) => return rsx! { p { class: "text-error", "Backend unreachable: {e}" } },
        Some(Ok(s)) => s.clone(),
    };
    if let Some(e) = s.error.clone().or(s.journal_error.clone()) {
        return rsx! {
            p { class: "max-w-3xl text-sm text-warning",
                "The journal could not be read: {e}. Reading another unit's journal needs membership of the systemd-journal group (or wheel, on many systems)."
            }
        };
    }
    // err=N on result lines, counted.
    let mut counts: Vec<(String, usize)> = vec![];
    for line in &s.journal {
        if let Some(code) = line
            .split("err=")
            .nth(1)
            .and_then(|r| r.split_whitespace().next())
        {
            match counts.iter_mut().find(|(c, _)| c == code) {
                Some((_, n)) => *n += 1,
                None => counts.push((code.to_string(), 1)),
            }
        }
    }
    counts.sort_by_key(|c| std::cmp::Reverse(c.1));
    let f = filter().to_lowercase();
    let lines: Vec<String> = s
        .journal
        .iter()
        .rev()
        .filter(|l| f.is_empty() || l.to_lowercase().contains(&f))
        .cloned()
        .collect();
    rsx! {
        div { class: "flex flex-wrap items-start gap-4",
            Item { title: "Results".to_string(),
                info: "The err= of every result line in the newest 200 journal lines, counted. 0 is success; 32 is a search under an entry that does not exist (or is hidden by the access rules), 49 a wrong password, 50 a request the access rules refused.".to_string(),
                for (code , n) in counts.iter() {
                    div { key: "{code}", class: "flex justify-between gap-4 text-sm",
                        span {
                            span { class: "font-mono", "err={code}" }
                            span { class: "text-base-content/60",
                                " {RESULT_CODES.iter().find(|r| r.0 == code).map(|r| r.1).unwrap_or(\"\")}"
                            }
                        }
                        span { class: "tabular-nums", "{n}" }
                    }
                }
            }
            div { class: "card w-full bg-base-100 shadow lg:flex-1",
                div { class: "card-body gap-2 p-4",
                    div { class: "flex flex-wrap items-center gap-2",
                        h2 { class: "text-sm font-semibold", "Journal of {s.unit.clone().unwrap_or_default()}" }
                        InfoButton { title: "slapd's journal",
                            body: "The newest 200 lines slapd wrote, newest first, as journalctl -u shows them. With olcLogLevel stats each connection gets a number (conn=), each request on it another (op=); the RESULT line says how it ended (err=), qtime how long it waited and etime how long it took.\n\nThe filter matches any text: err=49 for failed logins, BIND for every login, not indexed for searches that need an index.",
                            p { class: INFO_PARA_CLASS, "This app's own checks show up too, every 10 seconds; their port-636 probe logs closed (TLS negotiation failure) each time." }
                        }
                        input {
                            class: "input input-sm input-bordered ml-auto w-64 font-mono text-xs",
                            placeholder: "filter, e.g. err=49",
                            value: "{filter}",
                            oninput: move |e: Event<FormData>| filter.set(e.value()),
                        }
                    }
                    div { class: "max-h-[70vh] overflow-y-auto font-mono text-xs leading-relaxed",
                        for (i , l) in lines.iter().enumerate() {
                            div {
                                key: "{i}",
                                class: if l.contains("err=") && !l.contains("err=0 ") { "text-warning" } else { "text-base-content/80" },
                                "{l}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The first counter-like value of a cn=Monitor entry.
pub(super) fn mval(t: &AdminTree, dn: &str) -> Option<String> {
    let e = t.entry(dn)?;
    ["monitorCounter", "monitoredInfo", "monitorTimestamp"]
        .iter()
        .find_map(|a| e.first(a))
}

fn monitor_resource(tick: Signal<u64>) -> Resource<Result<AdminTree, String>> {
    use_resource(move || {
        let _ = tick();
        api::admin_monitor()
    })
}

/// "20261212083000Z" to "2026-12-12 08:30:00 UTC".
fn timestamp(s: &str) -> String {
    if s.len() >= 14 && s.ends_with('Z') {
        format!(
            "{}-{}-{} {}:{}:{} UTC",
            &s[0..4],
            &s[4..6],
            &s[6..8],
            &s[8..10],
            &s[10..12],
            &s[12..14]
        )
    } else {
        s.to_string()
    }
}

fn uptime(secs: &str) -> String {
    match secs.parse::<u64>() {
        Ok(s) => format!("{}d {}h {}m", s / 86400, s % 86400 / 3600, s % 3600 / 60),
        Err(_) => secs.to_string(),
    }
}

#[component]
fn MonitorTree() -> Element {
    let tick = use_tick();
    let tree = monitor_resource(tick);
    let t = match &*tree.read() {
        None => return rsx! { p { class: "opacity-70", "Reading cn=Monitor…" } },
        Some(Err(e)) => return rsx! { p { class: "text-error", "Backend unreachable: {e}" } },
        Some(Ok(t)) => t.clone(),
    };
    if t.entries.is_empty() {
        return rsx! { AdminState { admin: t.admin.clone(), what: "cn=Monitor" } };
    }
    let m = |dn: &str| mval(&t, dn).unwrap_or_else(|| "-".into());
    let ops: Vec<(&str, String, String)> = OPERATIONS
        .iter()
        .map(|k| {
            let dn = format!("cn={k},cn=Operations,cn=Monitor");
            let e = t.entry(&dn);
            (
                *k,
                e.and_then(|e| e.first("monitorOpInitiated"))
                    .unwrap_or_default(),
                e.and_then(|e| e.first("monitorOpCompleted"))
                    .unwrap_or_default(),
            )
        })
        .collect();
    let listeners: Vec<String> = t
        .entries
        .iter()
        .filter(|e| {
            e.dn()
                .to_ascii_lowercase()
                .ends_with(",cn=listeners,cn=monitor")
        })
        .flat_map(|e| e.values("labeledURI"))
        .collect();
    let databases: Vec<(String, String)> = t
        .entries
        .iter()
        // Direct children only: a database's overlays sit one level down.
        .filter(|e| {
            let dn = e.dn().to_ascii_lowercase();
            dn.ends_with(",cn=databases,cn=monitor") && dn.matches(',').count() == 2
        })
        .map(|e| {
            let mut ctx = e.values("namingContexts").join(", ");
            let overlays = e.values("monitorOverlay");
            if !overlays.is_empty() {
                ctx.push_str(&format!(" · overlays {}", overlays.join(", ")));
            }
            (e.first("monitoredInfo").unwrap_or_default(), ctx)
        })
        .collect();
    rsx! {
        AdminState { admin: t.admin.clone(), what: "cn=Monitor" }
        div { class: "flex flex-wrap items-start gap-4",
            Item { title: "Connections".to_string(),
                info: "Current: client connections open right now, this app's own included while it checks. Total: every connection since slapd started - a counter that only goes up; how fast it climbs is the connection rate. From cn=Current and cn=Total under cn=Connections,cn=Monitor.".to_string(),
                Figure { value: m("cn=Current,cn=Connections,cn=Monitor"), note: "open now".to_string() }
                Figure { value: m("cn=Total,cn=Connections,cn=Monitor"), note: "since start".to_string() }
            }
            Item { title: "Operations".to_string(),
                info: "Requests by kind since slapd started: initiated (received) and completed (answered). A gap that stays means requests are waiting - slow searches, or too few threads. From cn=Operations,cn=Monitor.".to_string(),
                table { class: "table table-xs",
                    thead { tr { th { "kind" } th { class: "text-right", "initiated" } th { class: "text-right", "completed" } } }
                    tbody {
                        for (k , i , c) in ops {
                            tr { key: "{k}",
                                td { "{k}" }
                                td { class: "text-right tabular-nums", "{i}" }
                                td { class: "text-right tabular-nums", "{c}" }
                            }
                        }
                    }
                }
            }
            Item { title: "Threads".to_string(),
                info: "Max is olcThreads; active threads are working on a request now, open ones exist, pending requests wait for a thread. Pending above 0 for long means the server is saturated. From cn=Threads,cn=Monitor.".to_string(),
                for k in ["Max", "Active", "Open", "Starting", "Pending", "Backload"] {
                    div { key: "{k}", class: "flex justify-between text-sm",
                        span { "{k}" }
                        span { class: "tabular-nums", {m(&format!("cn={k},cn=Threads,cn=Monitor"))} }
                    }
                }
            }
            Item { title: "Time".to_string(),
                info: "When slapd started, its clock now, and the time in between. From cn=Time,cn=Monitor.".to_string(),
                Figure { value: uptime(&m("cn=Uptime,cn=Time,cn=Monitor")), note: "up".to_string() }
                div { class: "text-xs text-base-content/70", "started " {timestamp(&m("cn=Start,cn=Time,cn=Monitor"))} }
            }
            Item { title: "Traffic".to_string(),
                info: "Since start: bytes sent, protocol data units (LDAP messages) sent, entries returned by searches, referrals sent. From cn=Statistics,cn=Monitor.".to_string(),
                for (k , label) in [("Bytes", "bytes sent"), ("PDU", "messages sent"), ("Entries", "entries returned"), ("Referrals", "referrals")] {
                    div { key: "{k}", class: "flex justify-between gap-4 text-sm",
                        span { "{label}" }
                        span { class: "tabular-nums", {m(&format!("cn={k},cn=Statistics,cn=Monitor"))} }
                    }
                }
            }
            Item { title: "Waiters".to_string(),
                info: "Connections waiting for slapd to read a request from them, or to be able to write an answer to them. A write waiter that stays is a client that does not read its results. From cn=Waiters,cn=Monitor.".to_string(),
                for k in ["Read", "Write"] {
                    div { key: "{k}", class: "flex justify-between text-sm",
                        span { "{k}" }
                        span { class: "tabular-nums", {m(&format!("cn={k},cn=Waiters,cn=Monitor"))} }
                    }
                }
            }
            Item { title: "Listeners".to_string(),
                info: "The addresses slapd accepts connections on - slapd's -h option. From cn=Listeners,cn=Monitor.".to_string(),
                for u in listeners.iter() {
                    div { key: "{u}", class: "font-mono text-xs", "{u}" }
                }
            }
            Item { title: "Databases".to_string(),
                info: "Every database slapd runs, by backend type, with the trees it holds. From cn=Databases,cn=Monitor.".to_string(),
                for (i , (kind , ctx)) in databases.iter().enumerate() {
                    div { key: "{i}", class: "text-xs",
                        span { class: "font-medium", "{kind}" }
                        if !ctx.is_empty() { span { class: "font-mono text-base-content/70", " {ctx}" } }
                    }
                }
            }
        }
    }
}

#[component]
fn DatabaseSize() -> Element {
    let tick = use_tick();
    let tree = monitor_resource(tick);
    let t = match &*tree.read() {
        None => return rsx! { p { class: "opacity-70", "Reading cn=Monitor…" } },
        Some(Err(e)) => return rsx! { p { class: "text-error", "Backend unreachable: {e}" } },
        Some(Ok(t)) => t.clone(),
    };
    if t.entries.is_empty() {
        return rsx! { AdminState { admin: t.admin.clone(), what: "cn=Monitor" } };
    }
    let dbs: Vec<_> = t
        .entries
        .iter()
        .filter(|e| e.first("olmMDBPagesMax").is_some())
        .cloned()
        .collect();
    rsx! {
        AdminState { admin: t.admin.clone(), what: "cn=Monitor" }
        if dbs.is_empty() {
            p { class: "max-w-3xl text-sm text-base-content/80",
                "cn=Monitor shows no LMDB page counts (olmMDBPagesMax). They appear for mdb databases whose olcMonitoring is on, the default where the monitor backend is configured."
            }
        }
        div { class: "flex flex-wrap items-start gap-4",
            for e in dbs {
                {
                    let n = |a: &str| e.first(a).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                    let (max, used, free) = (n("olmMDBPagesMax"), n("olmMDBPagesUsed"), n("olmMDBPagesFree"));
                    let pct = if max > 0.0 { used / max * 100.0 } else { 0.0 };
                    let ctx = e.values("namingContexts").join(", ");
                    let bar = if pct > 80.0 { "progress-error" } else if pct > 60.0 { "progress-warning" } else { "progress-success" };
                    rsx! {
                        Item { key: "{e.dn()}", title: if ctx.is_empty() { e.dn() } else { ctx.clone() },
                            info: "LMDB keeps the database in fixed-size pages inside a file with a set ceiling, olcDbMaxSize. Pages max is that ceiling, pages used what the data takes, free pages are used ones given back for reuse - deleting entries frees pages but never shrinks the file. When used nears max, writes fail: raise olcDbMaxSize (Config, Databases) well before. Sizes assume 4 KiB pages.".to_string(),
                            Figure { value: format!("{pct:.1} %"), note: format!("{} of {} used", mib(used * PAGE), mib(max * PAGE)) }
                            progress { class: "progress {bar} w-full", value: "{pct}", max: "100" }
                            div { class: "text-xs text-base-content/60",
                                "{used} pages used · {free} free for reuse · readers {e.first(\"olmMDBReadersUsed\").unwrap_or_default()} of {e.first(\"olmMDBReadersMax\").unwrap_or_default()}"
                            }
                        }
                    }
                }
            }
        }
    }
}
