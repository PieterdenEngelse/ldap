//! Sub-pages that tile titles link to where no topic page of their own
//! exists yet: a way back, the title and a line on the subject. Each is a
//! place for tiles on that subject; the tile's modal keeps its full text.
use crate::app::Route;
use crate::components::InfoButton;
use dioxus::prelude::*;
use dioxus_router::Link;

/// Section, topic: parent label, title, one line on the subject.
const PAGES: [(&str, &str, &str, &str, &str); 31] = [
    (
        "ds389",
        "directory-studio",
        "389 DS",
        "Apache Directory Studio",
        "Browsing and editing 389 DS with Apache Directory Studio: what it reaches there and how to connect.",
    ),
    (
        "ds389",
        "web-console",
        "389 DS",
        "389 DS web console",
        "389 DS's own graphical tool in Cockpit: what it manages and how to log in.",
    ),
    (
        "ds389",
        "next-to-openldap",
        "389 DS",
        "Next to OpenLDAP",
        "Running 389 DS and OpenLDAP at the same time, and how they can work together.",
    ),
    (
        "authentication",
        "sasl",
        "Authentication",
        "SASL",
        "Logins by named mechanism: how they work, what this server offers, how to set one up.",
    ),
    (
        "authentication",
        "windows-logins",
        "Authentication",
        "Windows logins",
        "How the password is checked when Windows logs in with directory accounts.",
    ),
    (
        "authorisation",
        "rules",
        "Authorisation",
        "Rules",
        "The access rules this server applies, database by database: who may do what, and in which order they are tried.",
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
    ("plugins", "backends", "Plugins", "Backends", "Where a database's entries come from: storage, proxies, and entries made from other sources."),
    ("plugins", "overlays", "Plugins", "Overlays", "Pieces in front of a database that change what its operations do."),
    ("plugins", "password-modules", "Plugins", "Password modules", "Extra password hash schemes for userPassword."),
    ("plugins", "contrib", "Plugins", "Contrib modules", "The modules in OpenLDAP's contrib tree, built only by some distributions."),
    ("plugins", "sasl", "Plugins", "SASL mechanisms", "The login mechanisms the Cyrus SASL library on the server offers."),
    (
        "home",
        "healthcheck",
        "Home",
        "Directory healthcheck",
        "Whether the app can reach the directory server, and the trees it holds.",
    ),
    (
        "home",
        "connecting",
        "Home",
        "Connecting",
        "How operating systems and applications reach the directory, and what each needs from it.",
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
    ("replication", "what-it-is", "Replication", "What replication is", "Why a tree is kept on several servers, and what replication does not do."),
    ("replication", "syncrepl", "Replication", "How syncrepl works", "The consumer, the provider, the cookie, and the two stamps that say what changed."),
    ("replication", "topologies", "Replication", "Topologies", "One provider and consumers, delta-syncrepl, multi-provider: when to use which."),
    ("replication", "setup", "Replication", "Setting it up", "The cn=config changes on the provider and the consumer."),
    ("replication", "checking", "Replication", "Checking it works", "How to see that servers are in step, and the usual faults."),
    ("replication", "other-servers", "Replication", "Other servers", "Replication in 389 DS and Active Directory, next to OpenLDAP."),
];

/// The parent page for a section.
fn parent(section: &str) -> Route {
    match section {
        "authentication" => Route::SecurityTopic {
            topic: "authentication".into(),
        },
        "authorisation" => Route::SecurityTopic {
            topic: "authorisation".into(),
        },
        "distributed" => Route::DistributedDirectories {},
        "replication" => Route::DistributedTopic {
            topic: "replication".into(),
        },
        "plugins" => Route::Plugins {},
        "home" => Route::Home {},
        "text-format" => Route::TextFormat {},
        "concept" => Route::Concept {},
        "ds389" => Route::Ds389 {},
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
        if section == "authentication" && topic == "sasl" {
            // The intro's three subjects open the SASL tile's own sections.
            p { class: "mb-4 text-sm text-base-content/80",
                "Logins by named mechanism: "
                InfoButton { title: "How a SASL login works", label: "how they work", super::auth_sasl::SaslHow {} }
                ", "
                InfoButton { title: "What this server offers", label: "what this server offers", super::auth_sasl::SaslServer {} }
                ", "
                InfoButton { title: "How to set one up", label: "how to set one up", super::auth_sasl::SaslSetup {} }
                "."
            }
        } else {
            p { class: "mb-4 text-sm text-base-content/80", "{intro}" }
        }
        if section == "distributed" && topic == "replication" {
            super::replication::ReplicationTiles {}
        }
    }
}

/// /security/authentication/:sub
#[component]
pub fn AuthenticationSub(sub: String) -> Element {
    rsx! { SubPage { section: "authentication", topic: sub } }
}

/// /security/authorisation/:sub
#[component]
pub fn AuthorisationSub(sub: String) -> Element {
    rsx! { SubPage { section: "authorisation", topic: sub } }
}

/// /concept/distributed-directories/:topic
#[component]
pub fn DistributedTopic(topic: String) -> Element {
    rsx! { SubPage { section: "distributed", topic } }
}

/// /concept/distributed-directories/replication/:sub
#[component]
pub fn ReplicationSub(sub: String) -> Element {
    rsx! { SubPage { section: "replication", topic: sub } }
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

/// /389-ds/:topic
#[component]
pub fn Ds389Topic(topic: String) -> Element {
    rsx! { SubPage { section: "ds389", topic } }
}
