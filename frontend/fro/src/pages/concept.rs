//! Concepts: an index of background topics on LDAP.
use super::performance::PerformanceTile;
use crate::app::Route;
use dioxus::prelude::*;
use dioxus_router::Link;

#[component]
pub fn Concept() -> Element {
    rsx! {
        // Title and topics on one line; the topics wrap under each other only
        // when the window is too narrow to hold them side by side.
        div { class: "mb-4 flex flex-wrap items-baseline gap-x-6 gap-y-2",
            h1 { class: "text-2xl font-semibold", "Concept" }
            nav { class: "flex flex-wrap items-baseline gap-x-6 gap-y-2",
                Link { class: "link link-primary", to: Route::TextFormat {},
                    "Representing directory data in text format"
                }
                Link { class: "link link-primary", to: Route::ObjectClasses {}, "Object classes" }
                Link { class: "link link-primary", to: Route::DistributedDirectories {}, "Distributed Directories" }
            }
        }
        div { class: "flex flex-wrap items-stretch gap-4", PerformanceTile {} }
    }
}
