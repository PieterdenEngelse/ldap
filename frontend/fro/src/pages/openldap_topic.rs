//! An OpenLDAP sub-page: one topic of the OpenLDAP page. Its full
//! explanation stays in its tile's modal; this page is for tiles on it.
use crate::app::Route;
use dioxus::prelude::*;
use dioxus_router::Link;

/// Slug, title, one line on what the page covers.
const TOPICS: [(&str, &str, &str); 4] = [
    (
        "project",
        "The project",
        "OpenLDAP as a project: where it came from, who makes it, how it is released.",
    ),
    (
        "parts",
        "The parts",
        "What OpenLDAP is made of: the server, the ldap* and slap* tools, the libraries.",
    ),
    (
        "backends-overlays",
        "Backends and overlays",
        "Where a database's entries come from, and what can sit in front of it.",
    ),
    (
        "installation",
        "Installation",
        "What an OpenLDAP installation is made of, and where each piece lives.",
    ),
];

#[component]
pub fn OpenLdapTopic(topic: String) -> Element {
    let Some((_, title, intro)) = TOPICS.iter().find(|t| t.0 == topic).copied() else {
        return rsx! { p { "No such OpenLDAP topic: {topic}" } };
    };
    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::OpenLdap {}, "OpenLDAP" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{title}" }
        }
        p { class: "mb-4 text-sm text-base-content/80", "{intro}" }
    }
}
