//! Concepts: an index of background topics on LDAP.
use crate::app::Route;
use dioxus::prelude::*;
use dioxus_router::Link;

#[component]
pub fn Concept() -> Element {
    rsx! {
        h1 { class: "mb-4 text-2xl font-semibold", "Concept" }
        ul { class: "list-inside list-disc",
            li {
                Link { class: "link link-primary", to: Route::TextFormat {},
                    "Representing directory data in text format"
                }
            }
            li {
                Link { class: "link link-primary", to: Route::ObjectClasses {}, "Object classes" }
            }
        }
    }
}
