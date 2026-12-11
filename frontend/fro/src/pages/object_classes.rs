//! Concept: every object class the server has loaded, read live from its
//! subschema entry - so the page follows the schema when it changes.
use crate::api::{self, ObjectClass};
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

/// What a class is for, judged by OpenLDAP's naming: olc* describe the
/// server's own configuration, audit* the access log. The rest are for
/// directory entries.
fn purpose(c: &ObjectClass) -> usize {
    let n = c.name.as_deref().unwrap_or("");
    if n.starts_with("olc") {
        1
    } else if n.starts_with("audit") {
        2
    } else {
        0
    }
}

const PURPOSES: [&str; 3] = ["Directory entries", "Server configuration", "Access log"];
const KINDS: [&str; 3] = ["STRUCTURAL", "AUXILIARY", "ABSTRACT"];

#[component]
pub fn ObjectClasses() -> Element {
    let data = use_resource(api::object_classes);

    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Object classes" }
        p { class: "mb-4 text-sm text-base-content/80",
            "An "
            InfoButton {
                title: "Object",
                label: "object".to_string(),
                body: "An object is an entry: one record in the directory standing for one real thing, such as a person, a group or a printer. It has a name (its DN, its place in the tree) and attributes (cn: John Doe), and nothing else: no behaviour, only data.\n\nIts object classes are its types. One structural class says what it is; auxiliary classes add traits, so one entry can be both a person and a Unix account.",
                p { class: INFO_PARA_CLASS,
                    a {
                        class: "link link-primary",
                        href: "https://www.rfc-editor.org/rfc/rfc4512#section-2",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "RFC 4512 §2: the LDAP model of entries, attributes and object classes"
                    }
                }
            }
            " class says what kind of entry something is, and so which attributes it must (MUST) and may (MAY) have. "
            "Structural classes say what an entry is, auxiliary ones add attributes on top, abstract ones are bases other classes build on. "
            "SUP, short for superior, names the class a class builds on: it inherits that class's MUST and MAY attributes, so inetOrgPerson, whose SUP is organizationalPerson, which builds on person, needs cn and sn because person does. Every chain ends at top, the abstract class every class comes from. "
            "This is every class the server has loaded, read from its schema."
        }
        // Loading, backend unreachable, directory error and the list are
        // four distinct states - an unreachable server is never an empty list.
        match &*data.read() {
            None => rsx! { p { class: "opacity-70", "Reading the schema…" } },
            Some(Err(e)) => rsx! { p { class: "text-error", "Backend unreachable: {e}" } },
            Some(Ok(d)) if d.ldap.as_deref() != Some("ok") => rsx! {
                p { class: "text-error",
                    "{d.url.clone().unwrap_or_default()}: {d.error.clone().unwrap_or_default()}"
                }
            },
            Some(Ok(d)) if d.classes.is_empty() => rsx! {
                p { "{d.url.clone().unwrap_or_default()} answered, with no object classes." }
            },
            Some(Ok(d)) => rsx! { Loaded { classes: d.classes.clone() } },
        }
    }
}

#[component]
fn Loaded(classes: Vec<ObjectClass>) -> Element {
    let count = |p: Option<usize>, k: Option<&str>| {
        classes
            .iter()
            .filter(|c| p.is_none_or(|p| purpose(c) == p))
            .filter(|c| k.is_none_or(|k| c.kind.as_deref() == Some(k)))
            .count()
    };
    let total = classes.len();

    rsx! {
        div { class: "card mb-6 w-fit bg-base-100 shadow",
            div { class: "card-body p-4",
                h2 { class: "card-title text-base", "{total} in total" }
                table { class: "table table-sm",
                    thead {
                        tr {
                            th {}
                            for k in KINDS {
                                th { key: "{k}", class: "text-right", "{k.to_lowercase()}" }
                            }
                            th { class: "text-right", "total" }
                        }
                    }
                    tbody {
                        for (p , name) in PURPOSES.iter().enumerate() {
                            tr { key: "{name}",
                                td { "{name}" }
                                for k in KINDS {
                                    td { key: "{k}", class: "text-right tabular-nums", "{count(Some(p), Some(k))}" }
                                }
                                td { class: "text-right font-medium tabular-nums", "{count(Some(p), None)}" }
                            }
                        }
                        tr { class: "font-medium",
                            td { "Total" }
                            for k in KINDS {
                                td { key: "{k}", class: "text-right tabular-nums", "{count(None, Some(k))}" }
                            }
                            td { class: "text-right tabular-nums", "{total}" }
                        }
                    }
                }
            }
        }

        for (p , name) in PURPOSES.iter().enumerate() {
            div { key: "{name}", class: "card mb-6 bg-base-100 shadow",
                div { class: "card-body p-4",
                    h2 { class: "card-title text-base", "{name} ({count(Some(p), None)})" }
                    div { class: "overflow-x-auto",
                        table { class: "table table-sm",
                            thead {
                                tr {
                                    th { "class" }
                                    th { "kind" }
                                    th { "SUP" }
                                    th { "MUST" }
                                    th { "MAY" }
                                    th { "description" }
                                }
                            }
                            tbody {
                                for c in classes.iter().filter(|c| purpose(c) == p) {
                                    tr { key: "{c.oid.clone().unwrap_or_default()}",
                                        td { class: "align-top whitespace-nowrap",
                                            span { class: "font-mono font-medium", "{c.name.clone().unwrap_or_default()}" }
                                            if !c.aliases.is_empty() {
                                                div { class: "text-xs text-base-content/60", "also {c.aliases.join(\", \")}" }
                                            }
                                        }
                                        td { class: "align-top", "{c.kind.clone().unwrap_or_default().to_lowercase()}" }
                                        td { class: "align-top font-mono text-xs", "{c.sup.join(\", \")}" }
                                        td { class: "align-top font-mono text-xs", "{c.must.join(\", \")}" }
                                        td { class: "align-top font-mono text-xs", "{c.may.join(\", \")}" }
                                        td { class: "align-top text-xs text-base-content/80", "{c.desc.clone().unwrap_or_default()}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
