use crate::app::Route;
use crate::components::ThemeToggle;
use dioxus::prelude::*;
use dioxus_router::Link;

#[component]
pub fn Header() -> Element {
    rsx! {
        header { class: "navbar sticky top-0 z-10 border-b border-base-300 bg-base-100 px-4",
            div { class: "flex flex-1 items-center gap-3",
                Link { class: "text-lg font-semibold", to: Route::Home {}, "LDAP" }
                nav { class: "ml-6 flex gap-4",
                    Link { class: "link link-hover", to: Route::Concept {}, "Concept" }
                    Link { class: "link link-hover", to: Route::Schema {}, "Schema" }
                }
            }
            // Right flank: justify-end keeps its contents against the edge.
            div { class: "flex items-center justify-end gap-1", ThemeToggle {} }
        }
    }
}
