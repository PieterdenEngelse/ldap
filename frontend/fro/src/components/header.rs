use crate::app::{use_system, Route};
use crate::components::{StatusLight, ThemeToggle};
use dioxus::prelude::*;
use dioxus_router::Link;

#[component]
pub fn Header() -> Element {
    // On Windows the server tab is OpenDJ, the server the MSI sets up:
    // OpenLDAP and 389 DS are Linux servers, and their pages read their
    // systemd units. Their addresses still work when typed.
    let windows = use_system().is_some_and(|s| s.windows());
    rsx! {
        // min-h-0 py-1.5: daisyUI's navbar holds 4rem whatever it contains;
        // this sizes the bar to its tallest item, the 2rem theme button.
        header { class: "navbar sticky top-0 z-10 min-h-0 border-b border-base-300 bg-base-100 px-4 py-1.5",
            // Three columns: both flanks flex-1, so the status light in the
            // middle sits at the true centre whatever the flanks hold.
            div { class: "flex flex-1 items-center gap-3",
                Link { class: "text-lg font-semibold", to: Route::Home {}, "LDAP" }
                nav { class: "ml-6 flex gap-4",
                    Link { class: "link link-hover", to: Route::Concept {}, "Concept" }
                    Link { class: "link link-hover", to: Route::Schema {}, "Schema" }
                    Link { class: "link link-hover", to: Route::Security {}, "Security" }
                    Link { class: "link link-hover", to: Route::Config {}, "Config" }
                    Link { class: "link link-hover", to: Route::Monitor {}, "Monitor" }
                    Link { class: "link link-hover", to: Route::Log {}, "Log" }
                    // The Replication page lives under Concept > Distributed
                    // directories; this is a shortcut to it.
                    Link { class: "link link-hover", to: Route::DistributedTopic { topic: "replication".into() }, "Replication" }
                    if windows {
                        Link { class: "link link-hover", to: Route::OpenDj {}, "OpenDJ" }
                    } else {
                        Link { class: "link link-hover", to: Route::OpenLdap {}, "OpenLDAP" }
                        Link { class: "link link-hover", to: Route::Ds389 {}, "389 DS" }
                    }
                    Link { class: "link link-hover", to: Route::Plugins {}, "Plugins" }
                    Link { class: "link link-hover", to: Route::Commands {}, "Commands" }
                    Link { class: "link link-hover", to: Route::Gui {}, "GUI" }
                }
            }
            div { class: "flex flex-none items-center justify-center", StatusLight {} }
            // Right flank: justify-end keeps its contents against the edge.
            div { class: "flex flex-1 items-center justify-end gap-3", ThemeToggle {} }
        }
    }
}
