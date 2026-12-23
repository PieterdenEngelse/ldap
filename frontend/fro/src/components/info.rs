//! Info button: the same object as glpi-inv's (and RERAG's) - same icon
//! geometry, same flat #7C2A02 brand colour in both themes, same dialog.
//! Trimmed to what this app uses so far: a title and a body. Port the
//! sections/links/scroll-lock from glpi-inv's info.rs when a panel needs them.
//!
//! VOICE: written for someone using the app. Say "the app", never "the
//! backend" or "the frontend"; LDAP terms are fine.
//!
//! Avoid the obvious daisyUI word for this overlay in prose: Tailwind scans
//! comments too and would pull that whole component into output.css.
use dioxus::prelude::*;

pub const PARAM_ICON_BUTTON_CLASS: &str =
    "w-6 h-6 min-w-6 min-h-6 shrink-0 rounded flex items-center justify-center cursor-pointer hover:opacity-80";
pub const PARAM_ICON_BUTTON_STYLE: &str = "background-color:#7C2A02;border:1px solid #7C2A02;";
pub const INFO_ICON_SVG_CLASS: &str = "w-5 h-5 text-white";

/// An "i" drawn rather than typeset, so it stays centred without a font.
#[component]
pub fn InfoIcon() -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.5",
            class: "{INFO_ICON_SVG_CLASS}",
            circle { cx: "12", cy: "12", r: "9" }
            line { x1: "12", y1: "8", x2: "12", y2: "14", stroke_width: "1.5" }
            circle { cx: "12", cy: "6.3", r: "1", fill: "currentColor", stroke: "none" }
        }
    }
}

/// Class for a paragraph in the dialog after the first, so markup passed as
/// children matches the paragraphs split out of `body`.
pub const INFO_PARA_CLASS: &str = "mt-3 text-sm leading-relaxed text-base-content/80";

/// A sentence of secondary text: a note under a table, a hint, a status or
/// "found by" line. 14px like the rest of the prose, faded only by colour -
/// 12px sans at low opacity reads smaller than the 12px monospace beside it.
/// Margins go at the call site: class: "mt-2 {NOTE_CLASS}".
pub const NOTE_CLASS: &str = "text-sm leading-relaxed text-base-content/70";

/// A one-line label, such as "Now: <value>" - the only sans text allowed at
/// 12px. Never for a sentence of explanation: that is NOTE_CLASS.
pub const LABEL_CLASS: &str = "text-xs";

/// A button that explains the thing it sits next to. Owns its open state.
/// `body` is split into paragraphs on a blank line; `children` render after
/// it, for paragraphs that need markup (a coloured term) a string cannot hold.
///
/// `label` draws the trigger as a text link instead of the icon - for a term
/// inside running text, which can then open its own modal, even from inside
/// another one. `wide` lets a long modal take the whole window, so it fits
/// unscrolled (see CLAUDE.md: modals never scroll if avoidable); a short
/// one stays narrow so its lines do not run across the whole screen.
///
/// `trigger` replaces both with any markup - the header's status light is a
/// coloured dot that opens its details this way - and `trigger_title` is its
/// hover text.
#[component]
pub fn InfoButton(
    title: String,
    #[props(default)] body: String,
    #[props(default)] label: Option<String>,
    #[props(default)] wide: bool,
    #[props(default)] trigger: Option<Element>,
    #[props(default)] trigger_title: Option<String>,
    #[props(default)] children: Element,
) -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        match (trigger, label) {
            (Some(t), _) => rsx! {
                button {
                    class: "flex cursor-pointer items-center",
                    title: trigger_title.unwrap_or_default(),
                    aria_label: "{title}",
                    onclick: move |_| open.set(true),
                    {t}
                }
            },
            (None, Some(l)) => rsx! {
                button {
                    class: "link link-primary",
                    aria_label: "What \"{title}\" is",
                    onclick: move |_| open.set(true),
                    "{l}"
                }
            },
            (None, None) => rsx! {
                button {
                    class: "{PARAM_ICON_BUTTON_CLASS}",
                    style: "{PARAM_ICON_BUTTON_STYLE}",
                    title: "What this is",
                    aria_label: "What \"{title}\" means",
                    onclick: move |_| open.set(true),
                    InfoIcon {}
                }
            },
        }

        if open() {
            InfoModal { title, body, wide, onclose: move |_| open.set(false), {children} }
        }
    }
}

/// The overlay itself, for a caller that keeps its own open state - such as
/// a drawing whose words each open their own modal. Rendered only while
/// open; `onclose` fires on the backdrop, Close and Escape.
#[component]
pub fn InfoModal(
    title: String,
    #[props(default)] body: String,
    #[props(default)] wide: bool,
    onclose: EventHandler<()>,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        div {
            class: "fixed inset-0 z-[100] flex items-center justify-center bg-black/60 p-4 backdrop-blur-sm",
            onclick: move |_| onclose.call(()),
            // Focusable and focused on mount, so Escape reaches the handler.
            tabindex: "-1",
            onmounted: move |e: Event<MountedData>| async move {
                let _ = e.set_focus(true).await;
            },
            // Stops here, so Escape in a modal opened from inside another
            // closes only the top one, not every modal it bubbles through.
            onkeydown: move |e: Event<KeyboardData>| {
                if e.key() == Key::Escape {
                    e.stop_propagation();
                    onclose.call(());
                }
            },
            div {
                // whitespace-normal: a parent such as .stat-title may be
                // nowrap, and it inherits through position: fixed.
                class: if wide { "max-h-full w-full max-w-none overflow-x-hidden overflow-y-auto whitespace-normal rounded-box border border-base-300 bg-base-100 p-5 font-sans font-normal shadow-2xl" } else { "max-h-[90vh] w-full max-w-lg overflow-x-hidden overflow-y-auto whitespace-normal rounded-box border border-base-300 bg-base-100 p-5 font-sans font-normal shadow-2xl" },
                onclick: move |e: Event<MouseData>| e.stop_propagation(),
                div { class: "mb-3 flex items-start justify-between gap-3",
                    h3 { class: "text-base font-semibold", "{title}" }
                    button {
                        class: "btn btn-ghost btn-sm",
                        onclick: move |_| onclose.call(()),
                        "Close"
                    }
                }
                // A wide modal is the whole window, there for a table or
                // columns among the children; its body text keeps a readable
                // line length, as every wide caller's own prose does.
                div { class: if wide { "max-w-3xl" } else { "" },
                    for (i , para) in body
                        .split("\n\n")
                        .map(str::trim)
                        .filter(|p| !p.is_empty())
                        .enumerate()
                    {
                        p {
                            key: "{i}",
                            class: if i == 0 { "text-sm leading-relaxed text-base-content/80" } else { INFO_PARA_CLASS },
                            "{para}"
                        }
                    }
                }
                {children}
            }
        }
    }
}
