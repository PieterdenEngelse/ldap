//! The parts modal's "On this machine": where slapd, the tools, the
//! libraries and the modules really are on the server the app runs on,
//! found live by the backend (parts.rs) - not a distribution's defaults.
use crate::api;
use crate::components::NOTE_CLASS;
use dioxus::prelude::*;

#[component]
pub fn PartsHere() -> Element {
    let parts = use_resource(api::admin_parts);
    let p = match &*parts.read() {
        None => {
            return rsx! { p { class: "mt-5 {NOTE_CLASS}", "Finding the parts on this machine…" } }
        }
        Some(Err(e)) => {
            return rsx! { p { class: "mt-5 text-sm text-error", "Backend unreachable: {e}" } }
        }
        Some(Ok(p)) => p.clone(),
    };
    rsx! {
        h4 { class: "mt-5 text-sm font-semibold", "On this machine" }
        if let Some(e) = &p.error {
            p { class: "mt-1 text-sm text-warning", "{e}: slapd's own location is unknown." }
        }
        table { class: "table table-xs mt-1 w-full table-fixed text-xs",
            tbody {
                for (i , part) in p.parts.iter().enumerate() {
                    tr { key: "{i}",
                        td { class: "w-56 align-top font-medium", {part.part.clone().unwrap_or_default()} }
                        td { class: "align-top break-all font-mono text-base-content/80",
                            match (&part.path, &part.resolved) {
                                (Some(path), Some(real)) if real != path => rsx! {
                                    div { "{path}" }
                                    div { class: "text-base-content/50", "→ {real}" }
                                },
                                (Some(path), _) => rsx! { div { "{path}" } },
                                _ => rsx! { div { class: "text-base-content/50", "-" } },
                            }
                        }
                        td { class: "w-72 align-top text-base-content/70", {part.note.clone().unwrap_or_default()} }
                    }
                }
            }
        }
        p { class: "mt-1 {NOTE_CLASS}",
            "Found just now by the backend: slapd from its systemd unit, the tools on PATH, the libraries slapd and ldapsearch are linked against (ldd), the modules from cn=config's olcModulePath. → is the file a path really is, after symbolic links."
        }
    }
}
