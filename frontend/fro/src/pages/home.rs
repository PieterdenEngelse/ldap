//! The front door. For now: whether the directory server answers.
use crate::api;
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    let health = use_resource(api::health);

    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                h2 { class: "card-title", "Directory" }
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
