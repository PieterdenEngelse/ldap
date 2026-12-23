//! SSO: single sign-on, one page per operating system: the header's SSO
//! menu opens these. Each is a place for tiles on it.
use dioxus::prelude::*;

/// Slug, title.
const PAGES: [(&str, &str); 2] = [("linux", "Linux"), ("windows", "Windows")];

/// /sso/:os
#[component]
pub fn Sso(os: String) -> Element {
    let Some((_, title)) = PAGES.iter().find(|p| p.0 == os).copied() else {
        return rsx! { p { "No such page: {os}" } };
    };
    rsx! {
        div { class: "mb-4 flex items-baseline gap-3",
            span { class: "text-sm text-base-content/70", "SSO" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{title}" }
        }
        p { class: "text-sm text-base-content/60", "Nothing here yet." }
    }
}
