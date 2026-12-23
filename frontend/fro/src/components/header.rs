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
        header { class: "navbar sticky top-0 z-10 min-h-0 gap-6 border-b border-base-300 bg-base-100 px-4 py-1.5",
            // Three columns: both flanks flex-1, so the status light in the
            // middle sits at the true centre while the links fit in the left
            // half. The links never wrap, so the left flank's minimum width
            // is all of them: when they need more than half, it grows and the
            // status light and its button move right.
            div { class: "flex flex-1 items-center gap-3",
                Link { class: "text-lg font-semibold", to: Route::Home {}, "LDAP" }
                nav { class: "ml-6 flex gap-4 whitespace-nowrap",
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
                    // A focus dropdown: opens on click, closes when focus
                    // leaves it; a chosen entry drops focus so it closes.
                    div { class: "dropdown",
                        div { tabindex: "0", role: "button", class: "link link-hover", "Identification" }
                        ul { tabindex: "0", class: "dropdown-content menu z-20 mt-2 w-40 rounded-box bg-base-100 p-2 shadow",
                            li { onclick: move |_| { document::eval("document.activeElement?.blur()"); },
                                Link { to: Route::Identification { os: "linux".into() }, "Linux" }
                            }
                            li { onclick: move |_| { document::eval("document.activeElement?.blur()"); },
                                Link { to: Route::Identification { os: "windows".into() }, "Windows" }
                            }
                        }
                    }
                    div { class: "dropdown",
                        div { tabindex: "0", role: "button", class: "link link-hover", "Authentication" }
                        ul { tabindex: "0", class: "dropdown-content menu z-20 mt-2 w-40 rounded-box bg-base-100 p-2 shadow",
                            li { onclick: move |_| { document::eval("document.activeElement?.blur()"); },
                                Link { to: Route::AuthenticationOs { os: "linux".into() }, "Linux" }
                            }
                            li { onclick: move |_| { document::eval("document.activeElement?.blur()"); },
                                Link { to: Route::AuthenticationOs { os: "windows".into() }, "Windows" }
                            }
                        }
                    }
                    div { class: "dropdown",
                        div { tabindex: "0", role: "button", class: "link link-hover", "SSO" }
                        ul { tabindex: "0", class: "dropdown-content menu z-20 mt-2 w-40 rounded-box bg-base-100 p-2 shadow",
                            li { onclick: move |_| { document::eval("document.activeElement?.blur()"); },
                                Link { to: Route::Sso { os: "linux".into() }, "Linux" }
                            }
                            li { onclick: move |_| { document::eval("document.activeElement?.blur()"); },
                                Link { to: Route::Sso { os: "windows".into() }, "Windows" }
                            }
                        }
                    }
                    Link { class: "link link-hover", to: Route::Interop {}, "InterOP" }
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
