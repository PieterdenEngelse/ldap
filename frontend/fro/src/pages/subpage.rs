//! Sub-pages that tile titles link to where no topic page of their own
//! exists yet: a way back, the title and a line on the subject. Each is a
//! place for tiles on that subject; the tile's modal keeps its full text.
use crate::app::Route;
use dioxus::prelude::*;
use dioxus_router::Link;

/// Section, topic: parent label, title, one line on the subject.
const PAGES: [(&str, &str, &str, &str, &str); 14] = [
    (
        "authentication",
        "sasl",
        "Authentication",
        "SASL",
        "Logins by named mechanism: how they work, what this server offers, how to set one up.",
    ),
    (
        "authentication",
        "plugins",
        "Authentication",
        "Plugins",
        "Modules, overlays and SASL mechanisms that change how logins work.",
    ),
    (
        "distributed",
        "partitioning",
        "Distributed directories",
        "Partitioning",
        "One directory tree split over several servers, each holding part of it.",
    ),
    (
        "distributed",
        "referrals-chaining",
        "Distributed directories",
        "Referrals and chaining",
        "How a server sends a client - or a request - on to the server that holds an entry.",
    ),
    (
        "distributed",
        "replication",
        "Distributed directories",
        "Replication",
        "Copies of a tree kept on several servers, and how they stay in step.",
    ),
    (
        "distributed",
        "this-server",
        "Distributed directories",
        "This server",
        "Where this server stands: one server, one tree, no replicas.",
    ),
    (
        "concept",
        "performance",
        "Concept",
        "LDAP performance",
        "What makes a directory fast or slow, how to measure it, and what to tune.",
    ),
    (
        "plugins",
        "all",
        "Plugins",
        "All plugins",
        "Every module, overlay and backend OpenLDAP offers, and which this server has.",
    ),
    (
        "home",
        "healthcheck",
        "Home",
        "Directory healthcheck",
        "Whether the app can reach the directory server, and the trees it holds.",
    ),
    (
        "home",
        "systemd",
        "Home",
        "systemd",
        "This app as a systemd user service: its state, its commands, its log.",
    ),
    (
        "text-format",
        "ldif",
        "Text format",
        "LDAP Data Interchange Format (LDIF)",
        "Entries and changes as plain text: the format, comments, generated entries.",
    ),
    (
        "text-format",
        "attributes",
        "Text format",
        "Attributes",
        "What an entry is made of: attribute types, their syntaxes, matching rules and kinds.",
    ),
    (
        "text-format",
        "oid",
        "Text format",
        "OID",
        "Object identifiers: the numbers that name every schema element, control and extension.",
    ),
    (
        "text-format",
        "rdn",
        "Text format",
        "Relative distinguished name (RDN)",
        "An entry's own name within its parent, and how names are written and compared.",
    ),
];

/// The parent page for a section.
fn parent(section: &str) -> Route {
    match section {
        "authentication" => Route::SecurityTopic {
            topic: "authentication".into(),
        },
        "distributed" => Route::DistributedDirectories {},
        "plugins" => Route::Plugins {},
        "home" => Route::Home {},
        "text-format" => Route::TextFormat {},
        "concept" => Route::Concept {},
        _ => Route::Home {},
    }
}

#[component]
fn SubPage(section: &'static str, topic: String) -> Element {
    let Some((_, _, label, title, intro)) = PAGES
        .iter()
        .find(|p| p.0 == section && p.1 == topic)
        .copied()
    else {
        return rsx! { p { "No such page: {topic}" } };
    };
    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: parent(section), "{label}" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{title}" }
        }
        p { class: "mb-4 text-sm text-base-content/80", "{intro}" }
    }
}

/// /security/authentication/:sub
#[component]
pub fn AuthenticationSub(sub: String) -> Element {
    rsx! { SubPage { section: "authentication", topic: sub } }
}

/// /concept/distributed-directories/:topic
#[component]
pub fn DistributedTopic(topic: String) -> Element {
    rsx! { SubPage { section: "distributed", topic } }
}

/// /concept/text-format/:topic
#[component]
pub fn TextFormatTopic(topic: String) -> Element {
    rsx! { SubPage { section: "text-format", topic } }
}

/// /concept/performance
#[component]
pub fn ConceptPerformance() -> Element {
    rsx! { SubPage { section: "concept", topic: "performance".to_string() } }
}

/// /plugins/:topic
#[component]
pub fn PluginsTopic(topic: String) -> Element {
    rsx! { SubPage { section: "plugins", topic } }
}

/// /home/:topic
#[component]
pub fn HomeTopic(topic: String) -> Element {
    rsx! { SubPage { section: "home", topic } }
}
