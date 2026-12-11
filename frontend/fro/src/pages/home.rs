//! The front door. For now: whether the directory server answers.
use crate::api;
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    let health = use_resource(api::health);

    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    h2 { class: "card-title", "Directory healthcheck" }
                    InfoButton {
                        title: "Directory healthcheck",
                        body: "Whether the app can reach the directory server, checked each time this page opens.",
                        p { class: INFO_PARA_CLASS,
                            span { class: "font-medium text-success", "answers" }
                            " means the server at that address replied. If it cannot be reached, the error shows here in red instead - never an empty list."
                        }
                        p { class: INFO_PARA_CLASS,
                            "The names below it are the server's "
                            span { class: "font-medium text-red-orange", "naming contexts" }
                            ": the top of each directory tree it holds, the entry every other entry sits under. dc=example,dc=local reads as the domain example.local, so a user there is named like uid=jdoe,ou=people,dc=example,dc=local."
                        }
                    }
                }
                // Three distinct states: loading, backend unreachable, and the
                // backend's own answer - which may itself be an LDAP error.
                match &*health.read() {
                    None => rsx! { p { class: "opacity-70", "Checking…" } },
                    Some(Err(e)) => rsx! {
                        p { class: "text-error", "{e}" }
                    },
                    Some(Ok(h)) if h.ldap.as_deref() == Some("ok") => rsx! {
                        p { class: "text-success", "{h.url.clone().unwrap_or_default()} answers" }
                        ul { class: "list-inside list-disc",
                            for ctx in h.naming_contexts.iter() {
                                li { key: "{ctx}", code { "{ctx}" } }
                            }
                        }
                    },
                    Some(Ok(h)) => rsx! {
                        p { class: "text-error",
                            "{h.url.clone().unwrap_or_default()}: {h.error.clone().unwrap_or_default()}"
                        }
                    },
                }
            }
        }
    }
}
