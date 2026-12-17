//! The header's status light, after RERAG's: a coloured dot that sums up
//! every anonymous check on the directory server, re-checked every 10 s.
//! Hover for the summary, click for each check; the info button beside it
//! explains the colours.
//!
//! Like RERAG's, each colour keeps a log - a line each time the status
//! changed to it, and why - and the modals show the log of their colour.
//!
//! Colours are RERAG's hex values, inline rather than Tailwind classes, so
//! they are the same object in both apps and need no stylesheet rebuild.
use crate::api::{self, Status};
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

const INTERVAL_MS: u32 = 10_000;

const GREEN: &str = "#22c55e";
const YELLOW: &str = "#eab308";
const RED: &str = "#ef4444";
const PURPLE: &str = "#c084fc";
const BLUE: &str = "#60a5fa";

/// The colour for one check's state.
fn state_colour(state: &str) -> &'static str {
    match state {
        "ok" => GREEN,
        "warn" => YELLOW,
        "fail" => RED,
        _ => BLUE,
    }
}

#[component]
fn Dot(
    colour: &'static str,
    #[props(default)] pulse: bool,
    #[props(default)] small: bool,
    #[props(default)] large: bool,
) -> Element {
    // large is the header light: 1.4rem, 40% over the 1rem default.
    let size = if small {
        "h-3 w-3 min-w-3"
    } else if large {
        "h-[1.4rem] w-[1.4rem] min-w-[1.4rem]"
    } else {
        "h-4 w-4 min-w-4"
    };
    let pulse = if pulse { "animate-pulse" } else { "" };
    rsx! {
        span {
            class: "inline-block {size} shrink-0 rounded-full border-2 border-base-300 {pulse}",
            style: "background-color: {colour};",
        }
    }
}

#[component]
pub fn StatusLight() -> Element {
    // None until the first answer; afterwards the last answer stays on show
    // while the next check runs, so the light does not flicker every 10 s.
    let mut last = use_signal(|| None::<Result<Status, String>>);

    use_future(move || async move {
        loop {
            let r = api::status().await;
            last.set(Some(r));
            gloo_timers::future::TimeoutFuture::new(INTERVAL_MS).await;
        }
    });

    let (colour, pulse, word) = match &*last.read() {
        None => (PURPLE, true, "checking".to_string()),
        Some(Err(_)) => (RED, false, "app unreachable".to_string()),
        Some(Ok(s)) => match s.overall.as_deref() {
            Some("healthy") => (GREEN, false, "healthy".to_string()),
            Some("degraded") => (YELLOW, false, "degraded".to_string()),
            Some("unhealthy") => (RED, false, "unhealthy".to_string()),
            other => (BLUE, false, other.unwrap_or("unknown").to_string()),
        },
    };

    // Hover text: one line per check that is not merely information.
    let summary = match &*last.read() {
        None => "Checking the directory…".to_string(),
        Some(Err(e)) => format!("App unreachable: {e}"),
        Some(Ok(s)) => {
            let mut lines = vec![format!("Directory: {word}")];
            for c in s
                .checks
                .iter()
                .filter(|c| c.state.as_deref() != Some("info"))
            {
                lines.push(format!(
                    "{}: {}",
                    c.name.clone().unwrap_or_default(),
                    c.state.clone().unwrap_or_default()
                ));
            }
            lines.push("Click for every check".into());
            lines.join("\n")
        }
    };

    rsx! {
        div { class: "flex items-center gap-1.5",
            InfoButton {
                title: "Directory status: {word}",
                trigger: rsx! { Dot { colour, pulse, large: true } },
                trigger_title: summary,
                Details { last: last.read().clone() }
            }
            InfoButton { title: "Status light",
                body: "One light for every check the app can make on the directory server without logging in. It checks again every 10 seconds. Hover over it for a summary; click it for each check and its result.",
                div { class: "mt-3 space-y-2 text-sm",
                    Legend { colour: BLUE, pulse: false, name: "Blue", text: "a finding, not a fault - for example no StartTLS offered by the server. Never changes the light." }
                    Legend { colour: PURPLE, pulse: true, name: "Purple, pulsing", text: "the first check has not answered yet." }
                    Legend { colour: GREEN, pulse: false, log: "healthy", name: "Green", text: "every check passed." }
                    Legend { colour: YELLOW, pulse: false, log: "degraded", name: "Yellow", text: "the server answers, but something is off: slow (over 500 ms), no tree, its schema unreadable, or an encrypted connection whose certificate is not checked." }
                    Legend { colour: RED, pulse: false, log: "unhealthy", name: "Red", text: "the server cannot be reached or read, the app itself is not answering, or the app's connection to the directory is unencrypted on its way to another machine." }
                }
            }
        }
    }
}

#[component]
fn Legend(
    colour: &'static str,
    pulse: bool,
    name: &'static str,
    text: &'static str,
    /// The status whose log this colour has, if it keeps one.
    #[props(default)]
    log: Option<&'static str>,
) -> Element {
    rsx! {
        div { class: "flex items-start gap-2",
            span { class: "mt-1", Dot { colour, pulse } }
            p { class: "leading-relaxed text-base-content/80",
                span { class: "font-medium", "{name}" }
                " - {text} "
                if let Some(status) = log {
                    LogLink { status, label: "Log" }
                }
            }
        }
    }
}

/// The colour and name of a status that keeps a log.
fn log_colour(status: &str) -> (&'static str, &'static str) {
    match status {
        "healthy" => (GREEN, "green"),
        "degraded" => (YELLOW, "yellow"),
        _ => (RED, "red"),
    }
}

/// A link that opens one colour's log in its own modal.
#[component]
fn LogLink(status: &'static str, label: &'static str) -> Element {
    let (_, name) = log_colour(status);
    rsx! {
        InfoButton { title: "Log: {name} ({status})", label: label.to_string(), wide: true,
            LogView { status }
        }
    }
}

/// One colour's log, read when its modal opens: newest first, each entry
/// with when, whether it was the first status after the app started, and
/// every reason on its own line.
#[component]
fn LogView(status: &'static str) -> Element {
    let log = use_resource(move || api::status_log(status));
    let (colour, name) = log_colour(status);
    // Cloned out of the signal, so the markup below borrows nothing from it.
    let current = log.read().clone();
    match &current {
        None => rsx! { p { class: "text-sm text-base-content/70", "Reading the log…" } },
        Some(Err(e)) => rsx! { p { class: "text-sm text-error", "Could not read the log: {e}" } },
        Some(Ok(l)) => {
            let content = l.content.clone().unwrap_or_default();
            let entries: Vec<(String, String, Vec<String>)> =
                content.lines().rev().map(parse_line).collect();
            let total = l.total_lines.unwrap_or(0);
            let shown = l.showing_lines.unwrap_or(0);
            rsx! {
                p { class: "text-sm text-base-content/80",
                    "Each time the light turned {name}, or stayed {name} for a different reason, the app wrote a line here. Newest first."
                }
                p { class: "mt-1 break-all font-mono text-xs text-base-content/60",
                    "{l.log_path.clone().unwrap_or_default()} - "
                    if shown < total { "the newest {shown} of {total} lines" } else if total == 1 { "1 line" } else { "{total} lines" }
                }
                if entries.is_empty() {
                    p { class: INFO_PARA_CLASS, "The light has not been {name} since this log was started." }
                }
                div { class: "mt-3 space-y-3",
                    for (i , (when , kind , reasons)) in entries.into_iter().enumerate() {
                        div { key: "{i}", class: "flex items-start gap-2 text-sm",
                            span { class: "mt-1", Dot { colour, small: true } }
                            div {
                                div { class: "font-mono text-xs text-base-content/60",
                                    "{when}"
                                    if kind == "INIT" { " - first check after the app started" }
                                }
                                for (j , r) in reasons.into_iter().enumerate() {
                                    div { key: "{j}", class: "leading-relaxed text-base-content/80", "{r}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// "[time] [KIND] status | reason; reason" into its parts. A line in any
/// other shape is shown whole rather than dropped.
fn parse_line(line: &str) -> (String, String, Vec<String>) {
    let parse = || {
        let rest = line.strip_prefix('[')?;
        let (when, rest) = rest.split_once("] [")?;
        let (kind, rest) = rest.split_once("] ")?;
        let (_, why) = rest.split_once(" | ")?;
        let when = when.replace('T', " ").replace('Z', " UTC");
        Some((
            when,
            kind.to_string(),
            why.split("; ").map(str::to_string).collect(),
        ))
    };
    parse().unwrap_or_else(|| (String::new(), String::new(), vec![line.to_string()]))
}

#[component]
fn Details(last: Option<Result<Status, String>>) -> Element {
    match last {
        None => {
            rsx! { p { class: "text-sm text-base-content/80", "The first check has not answered yet." } }
        }
        Some(Err(e)) => rsx! {
            p { class: "text-sm text-error", "The app is not answering: {e}" }
        },
        Some(Ok(s)) => {
            let log = match s.overall.as_deref() {
                Some("healthy") => Some("healthy"),
                Some("degraded") => Some("degraded"),
                Some("unhealthy") => Some("unhealthy"),
                _ => None,
            };
            rsx! {
            p { class: "text-sm text-base-content/80",
                "Every check on {s.url.clone().unwrap_or_default()} the app can make without logging in. Checked again every 10 seconds. "
                if let Some(status) = log {
                    LogLink { status, label: "Log of this colour" }
                }
            }
            table { class: "table table-sm mt-3 text-sm",
                tbody {
                    for (i , c) in s.checks.iter().enumerate() {
                        tr { key: "{i}",
                            td { class: "w-4 align-top",
                                span { class: "mt-1 flex", Dot { colour: state_colour(c.state.as_deref().unwrap_or("")), small: true } }
                            }
                            td { class: "align-top whitespace-nowrap font-medium", "{c.name.clone().unwrap_or_default()}" }
                            td { class: "align-top text-base-content/80", "{c.detail.clone().unwrap_or_default()}" }
                            td { class: "align-top whitespace-nowrap text-right tabular-nums text-base-content/60",
                                if let Some(ms) = c.ms { "{ms} ms" }
                            }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "Green passed, yellow is a problem, red a failure, blue a finding about the server that is not a fault."
            }
            }
        }
    }
}
