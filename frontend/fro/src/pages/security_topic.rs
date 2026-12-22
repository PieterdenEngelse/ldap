//! A Security sub-page: tiles on one topic. The topic's full explanation
//! stays in its tile's modal on the Security page.
use super::auth_plugins::AuthPlugins;
use super::auth_sasl::AuthSasl;
use super::auth_windows::AuthWindows;
use super::authentication_diagram::AuthenticationDiagram;
use super::authorisation::AuthorisationDiagram;
use crate::app::Route;
use dioxus::prelude::*;
use dioxus_router::Link;

/// Slug, title, one line on what the page covers.
const TOPICS: [(&str, &str, &str); 3] = [
    ("encryption", "Encryption", "How connections to the directory are protected: TLS on the server, and how this app connects."),
    ("authentication", "Authentication", "How clients prove who they are: the kinds of bind, the accounts this server has, what can be tightened."),
    ("authorisation", "Authorisation", "What an identity may do once it has bound: the access rules and how slapd applies them."),
];

#[component]
pub fn SecurityTopic(topic: String) -> Element {
    let Some((slug, title, intro)) = TOPICS.iter().find(|t| t.0 == topic).copied() else {
        return rsx! { p { "No such security topic: {topic}" } };
    };
    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::Security {}, "Security" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{title}" }
            // The topic's own modal, the same as its tile's on Security.
            match slug {
                "encryption" => rsx! { super::security::EncryptionTile { info_only: true } },
                "authentication" => rsx! { super::security::AuthenticationTile { info_only: true } },
                "authorisation" => rsx! { super::authorisation::AuthorisationTile { info_only: true } },
                _ => rsx! {},
            }
            match slug {
                "authentication" => rsx! { AuthenticationDiagram {} },
                "authorisation" => rsx! { AuthorisationDiagram {} },
                _ => rsx! {},
            }
        }
        p { class: "mb-4 text-sm text-base-content/80", "{intro}" }
        if slug == "authorisation" {
            div { class: "flex flex-wrap items-stretch gap-4", super::authorisation::RulesTile {} }
        }
        if slug == "authentication" {
            div { class: "flex flex-wrap items-stretch gap-4", AuthSasl {}
                AuthPlugins {}
                AuthWindows {} }
        }
    }
}
