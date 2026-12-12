//! Monitor's LDAP Performance: the threads board - slapd's worker thread
//! pool, live from cn=Threads,cn=Monitor: how many threads exist, how many
//! are busy, how many requests wait, and the recent load.
use super::monitor_topic::{mval, Figure};
use crate::api::AdminTree;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;

const BASE: &str = "cn=Threads,cn=Monitor";

/// The pool's entries under cn=Threads, in the order they make sense.
const ROWS: [&str; 10] = [
    "Max",
    "Open",
    "Starting",
    "Active",
    "Pending",
    "Backload",
    "Max Pending",
    "State",
    "Runqueue",
    "Tasklist",
];

/// How many readings the load history keeps: 30 x 10 s = 5 minutes.
const HISTORY: usize = 30;

fn num(t: &AdminTree, cn: &str) -> Option<u64> {
    mval(t, &format!("cn={cn},{BASE}"))?.parse().ok()
}

#[component]
pub(super) fn ThreadsBoard(tree: Option<AdminTree>) -> Element {
    // Backload (active + pending) at each reading, newest last.
    let mut history = use_signal(Vec::<u64>::new);
    let backload = tree.as_ref().and_then(|t| num(t, "Backload"));
    use_effect(use_reactive!(|tree| {
        if let Some(b) = tree.as_ref().and_then(|t| num(t, "Backload")) {
            let mut h = history.peek().clone();
            h.push(b);
            if h.len() > HISTORY {
                h.remove(0);
            }
            history.set(h);
        }
    }));

    let Some(t) = tree.as_ref().filter(|t| t.entry(BASE).is_some()) else {
        return rsx! {
            Board {
                div { class: "text-sm text-base-content/60",
                    "cn=Threads is not readable: the admin connection is not set up, or cannot read cn=Monitor."
                }
            }
        };
    };
    let max = num(t, "Max").unwrap_or(0);
    let open = num(t, "Open").unwrap_or(0);
    let active = num(t, "Active").unwrap_or(0);
    let pending = num(t, "Pending").unwrap_or(0);
    let pct = |n: u64| {
        if max == 0 {
            0.0
        } else {
            n as f64 / max as f64 * 100.0
        }
    };
    let h = history();
    let peak = h.iter().copied().max().unwrap_or(0).max(1);
    let busiest = h.iter().copied().max().unwrap_or(0);

    rsx! {
        Board {
            div { class: "flex flex-wrap items-end gap-x-8 gap-y-2",
                div {
                    Figure { value: format!("{active} of {max}"), note: "threads busy now".to_string() }
                }
                div {
                    Figure { value: pending.to_string(), note: "requests waiting for a thread".to_string() }
                }
                div {
                    Figure { value: busiest.to_string(), note: format!("most busy or waiting at once, last {} readings", h.len()) }
                }
            }
            // The pool: busy threads, open but idle ones, then room up to Max.
            div {
                class: "mt-2 flex h-3 w-full overflow-hidden rounded bg-base-200",
                title: "{active} busy, {open.saturating_sub(active)} open and idle, {max.saturating_sub(open)} not started, of {max}",
                div { class: "h-full bg-primary", style: "width: {pct(active)}%" }
                div { class: "h-full bg-primary/30", style: "width: {pct(open.saturating_sub(active))}%" }
            }
            div { class: "flex gap-4 text-xs text-base-content/60",
                span { span { class: "mr-1 inline-block h-2 w-2 rounded-sm bg-primary" } "busy {active}" }
                span { span { class: "mr-1 inline-block h-2 w-2 rounded-sm bg-primary/30" } "open, idle {open.saturating_sub(active)}" }
                span { span { class: "mr-1 inline-block h-2 w-2 rounded-sm bg-base-200" } "not started {max.saturating_sub(open)}" }
            }
            // Load over the last readings, one bar per 10 s.
            if h.len() > 1 {
                div {
                    class: "mt-2 flex h-10 items-end gap-0.5",
                    title: "busy plus waiting, every 10 seconds, oldest left",
                    for (i , v) in h.iter().enumerate() {
                        div {
                            key: "{i}",
                            class: if *v > max { "w-2 bg-warning" } else { "w-2 bg-primary/60" },
                            style: "height: {(*v as f64 / peak as f64 * 100.0).max(4.0)}%",
                        }
                    }
                }
            }
            table { class: "table table-xs mt-2",
                thead { tr { th { "entry" } th { class: "text-right", "now" } th { "what slapd says it is" } } }
                tbody {
                    for cn in ROWS {
                        {
                            let dn = format!("cn={cn},{BASE}");
                            let e = t.entry(&dn);
                            let value = mval(t, &dn).unwrap_or_else(|| "-".into());
                            let what = e.and_then(|e| e.first("description")).unwrap_or_default();
                            rsx! {
                                tr { key: "{cn}",
                                    td { class: "whitespace-nowrap", "{cn}" }
                                    td { class: "text-right tabular-nums", "{value}" }
                                    td { class: "text-base-content/70", "{what}" }
                                }
                            }
                        }
                    }
                }
            }
            if backload.is_none() {
                div { class: "text-xs text-base-content/60", "Backload is missing from cn=Monitor, so no history is kept." }
            }
        }
    }
}

/// The card around the board, with its info modal.
#[component]
fn Board(children: Element) -> Element {
    rsx! {
        div { class: "card w-full max-w-2xl bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "Threads" }
                    InfoButton { title: "Threads", wide: true,
                        div { class: "gap-x-8 lg:columns-2 [&_p]:break-inside-avoid",
                            p { class: "text-sm leading-relaxed text-base-content/80",
                                "slapd answers requests with a pool of worker threads. A request arrives on a connection, waits in a queue, and the next free thread takes it, runs it to the end and returns to the pool. The board reads the pool's state from cn=Threads,cn=Monitor every 10 seconds."
                            }
                            p { class: INFO_PARA_CLASS,
                                span { class: "font-medium text-red-orange", "Max" }
                                " is olcThreads, the most threads the pool may have (16 unless set). "
                                span { class: "font-medium text-red-orange", "Open" }
                                " is how many exist now: threads are started as load needs them, up to Max. "
                                span { class: "font-medium text-red-orange", "Active" }
                                " are running a request; "
                                span { class: "font-medium text-red-orange", "Pending" }
                                " are requests waiting for a thread; "
                                span { class: "font-medium text-red-orange", "Backload" }
                                " is the two together - the load the pool is carrying."
                            }
                            p { class: INFO_PARA_CLASS,
                                "Runqueue and Tasklist list slapd's own background tasks, such as replication or building an index, which also take threads; they are empty when nothing like that runs. State is the pool's own state word."
                            }
                            p { class: INFO_PARA_CLASS,
                                span { class: "font-medium", "Reading it: " }
                                "pending at 0 and backload well under Max is a pool with room. Pending that stays above 0 means more requests than threads - qtime on the Response time readings shows how long they wait. Raise olcThreads only when the machine has idle CPU cores: if the threads are busy because requests are slow (an unindexed search, a slow bind), more threads only queue the slowness elsewhere. In the history, a bar in the warning colour is a reading where backload exceeded Max."
                            }
                            p { class: INFO_PARA_CLASS,
                                "On this machine most of the load is this app's own checks, every 10 seconds: a busy thread or two at a time is expected."
                            }
                            p { class: INFO_PARA_CLASS,
                                a { class: "link link-primary", href: "https://www.openldap.org/doc/admin26/monitoringslapd.html", target: "_blank", rel: "noopener noreferrer",
                                    "OpenLDAP Admin Guide: monitoring slapd, the cn=Threads entries"
                                }
                            }
                        }
                        WhereToFind { topic: "threads" }
                    }
                }
                {children}
            }
        }
    }
}
