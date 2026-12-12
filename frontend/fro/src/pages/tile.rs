//! The tile every topic page is built from: a card with a title, an info
//! button that opens the topic's modal, and a one- or two-line summary.
use crate::app::Route;
use crate::components::InfoButton;
use dioxus::prelude::*;
use dioxus_router::Link;

/// Code and configuration blocks inside the modals.
pub(super) const PRE: &str =
    "mt-2 overflow-x-auto rounded-box bg-base-200 p-3 font-mono text-xs leading-relaxed";

/// An h4 inside a modal.
pub(super) const H4: &str = "mt-4 text-sm font-semibold first:mt-0";

/// `wide` gives the modal the whole window, for content in columns.
#[component]
pub(super) fn Tile(
    title: &'static str,
    summary: String,
    /// The summary with links in it; replaces `summary` on the card when set.
    #[props(default)]
    summary_el: Option<Element>,
    #[props(default)] wide: bool,
    /// The topic's own page: the title links to it.
    #[props(default)]
    to: Option<Route>,
    /// Beside the info button, such as a diagram link.
    #[props(default)]
    extra: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "card max-w-md bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    match to {
                        Some(to) => rsx! { Link { class: "card-title link link-primary", to, "{title}" } },
                        None => rsx! { h2 { class: "card-title", "{title}" } },
                    }
                    InfoButton { title: title.to_string(), wide, {children} }
                    {extra}
                }
                match summary_el {
                    Some(e) => rsx! { p { class: "text-sm text-base-content/80", {e} } },
                    None => rsx! { p { class: "text-sm text-base-content/80", "{summary}" } },
                }
            }
        }
    }
}
