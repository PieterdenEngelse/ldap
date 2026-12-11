//! The header's status light, after RERAG's: a coloured dot that sums up
//! every anonymous check on the directory server, re-checked every 10 s.
//! Hover for the summary, click for each check; the info button beside it
//! explains the colours.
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
                    Legend { colour: BLUE, pulse: false, name: "Blue", text: "a finding, not a fault - for example no encryption offered. Never changes the light." }
                    Legend { colour: PURPLE, pulse: true, name: "Purple, pulsing", text: "the first check has not answered yet." }
                    Legend { colour: GREEN, pulse: false, name: "Green", text: "every check passed." }
                    Legend { colour: YELLOW, pulse: false, name: "Yellow", text: "the server answers, but something is off: slow (over 500 ms), no tree, or its schema unreadable." }
                    Legend { colour: RED, pulse: false, name: "Red", text: "the server cannot be reached or read, or the app itself is not answering." }
                }
            }
        }
    }
}

#[component]
fn Legend(colour: &'static str, pulse: bool, name: &'static str, text: &'static str) -> Element {
    rsx! {
        div { class: "flex items-start gap-2",
            span { class: "mt-1", Dot { colour, pulse } }
            p { class: "leading-relaxed text-base-content/80",
                span { class: "font-medium", "{name}" }
                " - {text}"
            }
        }
    }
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
        Some(Ok(s)) => rsx! {
            p { class: "text-sm text-base-content/80",
                "Every check on {s.url.clone().unwrap_or_default()} the app can make without logging in. Checked again every 10 seconds."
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
        },
    }
}
