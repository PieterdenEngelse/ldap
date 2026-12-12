//! Monitor's LDAP Performance: how fast this server answers, measured -
//! response times per operation from slapd's own log (etime, qtime on every
//! RESULT line at olcLogLevel stats), throughput and queueing from
//! cn=Monitor. The Concept page's performance tile explains the causes;
//! this shows the figures.
use super::config_topic::AdminState;
use super::monitor_topic::{mval, use_tick, Figure, Item};
use crate::api::{self, AdminTree};
use dioxus::prelude::*;

/// RESULT tags in slapd's log: the response's BER tag, by operation.
const TAGS: [(&str, &str); 8] = [
    ("97", "bind"),
    ("101", "search"),
    ("103", "modify"),
    ("105", "add"),
    ("107", "delete"),
    ("109", "modrdn"),
    ("111", "compare"),
    ("120", "extended"),
];

/// One answered request, from its RESULT line.
#[derive(Clone, PartialEq)]
pub(super) struct Timed {
    pub kind: &'static str,
    /// Seconds from receipt to answer.
    pub etime: f64,
    /// Seconds spent waiting for a worker thread.
    pub qtime: f64,
    pub conn_op: String,
    pub err: String,
}

/// What the journal says about speed.
#[derive(Clone, PartialEq, Default)]
pub(super) struct Perf {
    pub timed: Vec<Timed>,
    /// Searches slapd had to answer without an index.
    pub not_indexed: usize,
    /// conn=N op=M to the request it answered: "SRCH base=... filter=...".
    pub requests: Vec<(String, String)>,
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_whitespace().find_map(|w| w.strip_prefix(key))
}

/// The journal's lines, read for timings.
pub(super) fn analyse(lines: &[String]) -> Perf {
    let mut p = Perf::default();
    for l in lines {
        if l.contains("not indexed") {
            p.not_indexed += 1;
        }
        let Some(at) = l.find("conn=") else { continue };
        let rest = &l[at..];
        let mut words = rest.split_whitespace();
        let (Some(conn), Some(op)) = (words.next(), words.next()) else {
            continue;
        };
        if !op.starts_with("op=") {
            continue;
        }
        let conn_op = format!("{conn} {op}");
        if rest.contains("RESULT tag=") {
            let Some(etime) = field(rest, "etime=").and_then(|v| v.parse::<f64>().ok()) else {
                continue;
            };
            let tag = field(rest, "tag=").unwrap_or("");
            p.timed.push(Timed {
                kind: TAGS.iter().find(|t| t.0 == tag).map_or("other", |t| t.1),
                etime,
                qtime: field(rest, "qtime=")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0),
                conn_op,
                err: field(rest, "err=").unwrap_or("").to_string(),
            });
        } else if let Some(i) = rest.find(" SRCH base=").or_else(|| rest.find(" BIND dn=")) {
            p.requests.push((conn_op, rest[i + 1..].to_string()));
        }
    }
    p
}

/// The q-quantile (0..1) of sorted values.
fn quantile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

pub(super) fn ms(s: f64) -> String {
    if s < 0.001 {
        format!("{:.0} µs", s * 1e6)
    } else {
        format!("{:.1} ms", s * 1e3)
    }
}

/// Median and 95th percentile response time of all timed requests.
pub(super) fn median_p95(p: &Perf) -> Option<(f64, f64)> {
    let mut t: Vec<f64> = p.timed.iter().map(|t| t.etime).collect();
    if t.is_empty() {
        return None;
    }
    t.sort_by(f64::total_cmp);
    Some((quantile(&t, 0.5), quantile(&t, 0.95)))
}

/// A counter from cn=Monitor as a number.
fn counter(t: &AdminTree, dn: &str, attr: Option<&str>) -> Option<f64> {
    match attr {
        Some(a) => t.entry(dn)?.first(a)?.parse().ok(),
        None => mval(t, dn)?.parse().ok(),
    }
}

/// Counters behind the rates, at a reading: completed operations,
/// connections, bytes sent.
#[derive(Clone, Copy, PartialEq)]
struct Sample {
    /// Which 10-second reading this is.
    tick: u64,
    ops: f64,
    conns: f64,
    bytes: f64,
}

fn sample(tick: u64, t: &AdminTree) -> Option<Sample> {
    Some(Sample {
        tick,
        ops: counter(t, "cn=Operations,cn=Monitor", Some("monitorOpCompleted"))?,
        conns: counter(t, "cn=Total,cn=Connections,cn=Monitor", None)?,
        bytes: counter(t, "cn=Bytes,cn=Statistics,cn=Monitor", None)?,
    })
}

#[component]
pub(super) fn Performance() -> Element {
    let tick = use_tick();
    let slapd = use_resource(move || {
        let _ = tick();
        api::admin_slapd()
    });
    // Each reading carries its tick, so a rate never pairs counters with
    // the wrong time.
    let monitor = use_resource(move || {
        let t = tick();
        async move { (t, api::admin_monitor().await) }
    });
    // The previous cn=Monitor reading, so counters become rates.
    let mut prev = use_signal(|| None::<Sample>);
    let mut rates = use_signal(|| None::<(f64, f64, f64)>);
    let (tree, now) = match &*monitor.read() {
        Some((tick, Ok(t))) => (Some(t.clone()), sample(*tick, t)),
        _ => (None, None),
    };
    use_effect(use_reactive!(|now| {
        if let Some(n) = now {
            if let Some(p) = *prev.peek() {
                let secs = n.tick.saturating_sub(p.tick) as f64 * 10.0;
                if secs > 0.0 {
                    rates.set(Some((
                        (n.ops - p.ops) / secs,
                        (n.conns - p.conns) / secs,
                        (n.bytes - p.bytes) / secs,
                    )));
                }
            }
            prev.set(Some(n));
        }
    }));

    let perf = match &*slapd.read() {
        Some(Ok(s)) => analyse(&s.journal),
        _ => Perf::default(),
    };
    let journal_error = match &*slapd.read() {
        Some(Ok(s)) => s.error.clone().or(s.journal_error.clone()),
        Some(Err(e)) => Some(e.clone()),
        None => None,
    };

    // Per kind: count, median, p95, max.
    let mut kinds: Vec<(&str, usize, f64, f64, f64)> = vec![];
    for (_, kind) in TAGS.iter().chain([("", "other")].iter()) {
        let mut t: Vec<f64> = perf
            .timed
            .iter()
            .filter(|x| x.kind == *kind)
            .map(|x| x.etime)
            .collect();
        if t.is_empty() {
            continue;
        }
        t.sort_by(f64::total_cmp);
        kinds.push((
            kind,
            t.len(),
            quantile(&t, 0.5),
            quantile(&t, 0.95),
            *t.last().unwrap_or(&0.0),
        ));
    }
    let mut slowest = perf.timed.clone();
    slowest.sort_by(|a, b| b.etime.total_cmp(&a.etime));
    slowest.truncate(5);
    let queued = perf.timed.iter().filter(|t| t.qtime > 0.001).count();
    let max_q = perf.timed.iter().map(|t| t.qtime).fold(0.0, f64::max);
    let (median, p95) = median_p95(&perf).unwrap_or((0.0, 0.0));

    let backlog = tree.as_ref().map(|t| {
        let i = counter(t, "cn=Operations,cn=Monitor", Some("monitorOpInitiated")).unwrap_or(0.0);
        let c = counter(t, "cn=Operations,cn=Monitor", Some("monitorOpCompleted")).unwrap_or(0.0);
        (
            i - c,
            mval(t, "cn=Pending,cn=Threads,cn=Monitor").unwrap_or_default(),
            mval(t, "cn=Active,cn=Threads,cn=Monitor").unwrap_or_default(),
            mval(t, "cn=Max,cn=Threads,cn=Monitor").unwrap_or_default(),
        )
    });

    rsx! {
        if let Some(e) = journal_error {
            p { class: "mb-4 max-w-3xl text-sm text-warning", "slapd's journal could not be read: {e}. Response times come from it." }
        }
        if let Some(t) = tree.as_ref().filter(|t| t.entries.is_empty()) {
            AdminState { admin: t.admin.clone(), what: "cn=Monitor" }
        }
        div { class: "flex flex-wrap items-start gap-4",
            Item { title: "Response time".to_string(),
                info: "How long slapd took to answer, from receiving a request to sending its result: the etime on each RESULT line in the newest 200 lines of its journal. The median is the typical request; the 95th percentile the slow end - 1 in 20 took longer. On a directory this size, well under a millisecond to a few milliseconds is normal; tens of milliseconds for a plain search points at a missing index.".to_string(),
                Figure { value: ms(median), note: "median".to_string() }
                Figure { value: ms(p95), note: format!("95th percentile, of {} requests", perf.timed.len()) }
            }
            Item { title: "Throughput".to_string(),
                info: "Requests answered, new connections and bytes sent per second, worked out from cn=Monitor's counters between two readings 10 seconds apart - so the first figure appears after the second reading. On this machine most of it is this app's own checks.".to_string(),
                match rates() {
                    Some((ops, conns, bytes)) => rsx! {
                        Figure { value: format!("{ops:.1}/s"), note: "operations".to_string() }
                        div { class: "text-sm", "{conns:.2} connections/s · {bytes / 1024.0:.1} KiB/s sent" }
                    },
                    None => rsx! { div { class: "text-sm text-base-content/60", "after the next reading…" } },
                }
            }
            Item { title: "By operation".to_string(),
                info: "Response times per kind of request, from the RESULT lines' tags: 97 bind, 101 search, 120 extended operation and so on. A bind includes the password check - Argon2 is slow on purpose, so binds taking tens of milliseconds are the hash doing its job, not a fault.".to_string(),
                table { class: "table table-xs",
                    thead { tr { th { "kind" } th { class: "text-right", "count" } th { class: "text-right", "median" } th { class: "text-right", "95th" } th { class: "text-right", "max" } } }
                    tbody {
                        for (kind , n , med , p , max) in kinds {
                            tr { key: "{kind}",
                                td { "{kind}" }
                                td { class: "text-right tabular-nums", "{n}" }
                                td { class: "text-right tabular-nums", {ms(med)} }
                                td { class: "text-right tabular-nums", {ms(p)} }
                                td { class: "text-right tabular-nums", {ms(max)} }
                            }
                        }
                    }
                }
            }
            Item { title: "Queueing".to_string(),
                info: "Whether requests wait for a worker thread. qtime on a RESULT line is how long the request waited before a thread took it; from cn=Monitor, pending threads are requests waiting now and the gap between operations initiated and completed is what is in progress. Waiting that persists means more requests than olcThreads can serve - or slow operations holding the threads.".to_string(),
                div { class: "text-sm", "{queued} of {perf.timed.len()} requests waited over 1 ms; longest wait {ms(max_q)}" }
                if let Some((gap, pending, active, max)) = backlog {
                    div { class: "text-sm", "now: {gap} in progress · {active} of {max} threads active · {pending} pending" }
                }
            }
            Item { title: "Unindexed searches".to_string(),
                info: "Lines where slapd logged that a filter attribute has no index, in the newest 200 journal lines. Each such search reads every entry in its scope instead of going straight to the matches - cheap on 11 entries, slow on 100,000. Add an index for the attribute in Config, Indexes.".to_string(),
                Figure { value: perf.not_indexed.to_string(), note: if perf.not_indexed == 0 { "none - every filter had an index".to_string() } else { "see the Log page, filter not indexed".to_string() } }
            }
            div { class: "card w-full max-w-2xl bg-base-100 shadow",
                div { class: "card-body gap-1 p-4",
                    div { class: "flex items-center gap-2",
                        h2 { class: "text-sm font-semibold", "Slowest requests" }
                        crate::components::InfoButton { title: "Slowest requests",
                            body: "The five longest etimes in the newest 200 journal lines, with the request each answered when its line is still in view: the search base and filter, or the bind dn. A slow search with a filter on an unindexed attribute is the usual find." }
                    }
                    for (i , t) in slowest.iter().enumerate() {
                        div { key: "{i}", class: "text-xs",
                            span { class: "font-medium tabular-nums", {ms(t.etime)} }
                            span { class: "text-base-content/70", " {t.kind} · {t.conn_op} · err={t.err}" }
                            if let Some((_, req)) = perf.requests.iter().find(|(k, _)| *k == t.conn_op) {
                                div { class: "break-all font-mono text-base-content/60", "{req}" }
                            }
                        }
                    }
                }
            }
            super::monitor_threads::ThreadsBoard { tree: tree.clone() }
        }
    }
}
