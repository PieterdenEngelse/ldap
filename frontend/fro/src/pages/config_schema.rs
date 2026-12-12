//! Config's schema editor: write new attribute types and object classes and
//! put them in a schema entry of your own in cn=schema - prepared as LDIF
//! (and, for NixOS, as a schema file to include) for you to apply. Names
//! and OIDs are checked against every definition the server has, read in
//! full from cn=schema,cn=config.
use super::change::Prepared;
use super::tile::PRE;
use crate::api::{self, AdminTree};
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

/// Schema files shipped with OpenLDAP: their entries are left as they are.
const SHIPPED: [&str; 13] = [
    "core",
    "cosine",
    "inetorgperson",
    "nis",
    "misc",
    "dyngroup",
    "ppolicy",
    "collective",
    "duaconf",
    "java",
    "openldap",
    "pmi",
    "corba",
];

/// Syntaxes for a new attribute type: name, OID, equality, substrings.
const SYNTAXES: [(&str, &str, &str, &str); 8] = [
    (
        "Directory String (text)",
        "1.3.6.1.4.1.1466.115.121.1.15",
        "caseIgnoreMatch",
        "caseIgnoreSubstringsMatch",
    ),
    (
        "IA5 String (ASCII: mail, URLs)",
        "1.3.6.1.4.1.1466.115.121.1.26",
        "caseIgnoreIA5Match",
        "caseIgnoreIA5SubstringsMatch",
    ),
    (
        "Integer",
        "1.3.6.1.4.1.1466.115.121.1.27",
        "integerMatch",
        "",
    ),
    (
        "Boolean",
        "1.3.6.1.4.1.1466.115.121.1.7",
        "booleanMatch",
        "",
    ),
    (
        "DN (points at an entry)",
        "1.3.6.1.4.1.1466.115.121.1.12",
        "distinguishedNameMatch",
        "",
    ),
    (
        "Generalized Time (a date and time)",
        "1.3.6.1.4.1.1466.115.121.1.24",
        "generalizedTimeMatch",
        "",
    ),
    (
        "Telephone Number",
        "1.3.6.1.4.1.1466.115.121.1.50",
        "telephoneNumberMatch",
        "telephoneNumberSubstringsMatch",
    ),
    (
        "Octet String (bytes)",
        "1.3.6.1.4.1.1466.115.121.1.40",
        "octetStringMatch",
        "",
    ),
];

const KINDS: [&str; 3] = ["AUXILIARY", "STRUCTURAL", "ABSTRACT"];

/// OpenLDAP's experimental arc - for trying things out only.
const TEST_ARC: &str = "1.3.6.1.4.1.4203.666.11";

/// Names in a definition: NAME 'x' or NAME ( 'x' 'y' ).
fn names(def: &str) -> Vec<String> {
    let Some(rest) = def.split(" NAME ").nth(1) else {
        return vec![];
    };
    let rest = rest.trim_start();
    let part = if let Some(inner) = rest.strip_prefix('(') {
        inner.split(')').next().unwrap_or("")
    } else {
        rest.split_whitespace().next().unwrap_or("")
    };
    part.split('\'')
        .enumerate()
        .filter(|(i, s)| i % 2 == 1 && !s.is_empty())
        .map(|(_, s)| s.to_string())
        .collect()
}

/// The OID a definition starts with, after any {n} order prefix.
fn oid(def: &str) -> String {
    let d = def.trim_start();
    let d = if d.starts_with('{') {
        d.split_once('}').map_or(d, |x| x.1)
    } else {
        d
    };
    d.trim_start_matches('(')
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_string()
}

fn quote(s: &str) -> String {
    s.replace('\\', "\\5c").replace('\'', "\\27")
}

/// Problems with a draft definition, against what the server already has.
fn check(def: &str, taken: &[(String, String)]) -> Vec<String> {
    let mut out = vec![];
    let d = def.trim();
    if !(d.starts_with('(') && d.ends_with(')')) {
        out.push("must start with ( and end with )".into());
    }
    if d.matches('(').count() != d.matches(')').count() {
        out.push("unbalanced parentheses".into());
    }
    let o = oid(d);
    if !o.chars().next().is_some_and(|c| c.is_ascii_digit()) || o.split('.').count() < 3 {
        out.push(format!("{o:?} is not a numeric OID"));
    }
    let ns = names(d);
    if ns.is_empty() {
        out.push("no NAME".into());
    }
    for n in &ns {
        if taken.iter().any(|(t, _)| t.eq_ignore_ascii_case(n)) {
            out.push(format!("the name {n} is already taken"));
        }
    }
    if taken.iter().any(|(_, t)| *t == o) {
        out.push(format!("the OID {o} is already taken"));
    }
    out
}

#[component]
pub(super) fn SchemaEditor(nixos: Option<String>, looks_nixos: bool) -> Element {
    let schema = use_resource(api::admin_schema);
    let t: AdminTree = match &*schema.read() {
        Some(Ok(t)) => t.clone(),
        _ => AdminTree::default(),
    };
    // Every name and OID in use: built-ins under cn=schema and every file.
    let taken: Vec<(String, String)> = t
        .entries
        .iter()
        .flat_map(|e| {
            let mut v = e.values("olcAttributeTypes");
            v.extend(e.values("olcObjectClasses"));
            v
        })
        .flat_map(|d| {
            let o = oid(&d);
            names(&d).into_iter().map(move |n| (n, o.clone()))
        })
        .collect();
    let children: Vec<(String, String)> = t
        .entries
        .iter()
        .filter(|e| {
            e.dn()
                .to_ascii_lowercase()
                .ends_with(",cn=schema,cn=config")
        })
        .map(|e| {
            let cn = e.first("cn").unwrap_or_default();
            let bare = cn.rsplit('}').next().unwrap_or(&cn).to_string();
            (cn, bare)
        })
        .collect();
    let own: Vec<String> = children
        .iter()
        .filter(|(_, b)| !SHIPPED.contains(&b.as_str()))
        .map(|(_, b)| b.clone())
        .collect();

    // Drafts, one definition per line.
    let mut attr_draft = use_signal(String::new);
    let mut class_draft = use_signal(String::new);
    let mut target = use_signal(|| "local".to_string());

    // The attribute-type form.
    let mut a_oid = use_signal(|| format!("{TEST_ARC}.1.1"));
    let mut a_name = use_signal(String::new);
    let mut a_desc = use_signal(String::new);
    let mut a_syntax = use_signal(|| 0usize);
    let mut a_single = use_signal(|| false);
    let (_, syn, eq, sub) = SYNTAXES[a_syntax()];
    let a_def = format!(
        "( {} NAME '{}'{} EQUALITY {eq}{} SYNTAX {syn}{} )",
        a_oid(),
        a_name(),
        if a_desc().is_empty() {
            String::new()
        } else {
            format!(" DESC '{}'", quote(&a_desc()))
        },
        if sub.is_empty() {
            String::new()
        } else {
            format!(" SUBSTR {sub}")
        },
        if a_single() { " SINGLE-VALUE" } else { "" }
    );

    // The object-class form.
    let mut c_oid = use_signal(|| format!("{TEST_ARC}.2.1"));
    let mut c_name = use_signal(String::new);
    let mut c_desc = use_signal(String::new);
    let mut c_sup = use_signal(|| "top".to_string());
    let mut c_kind = use_signal(|| "AUXILIARY".to_string());
    let mut c_must = use_signal(String::new);
    let mut c_may = use_signal(String::new);
    let list = |s: &str| {
        let v: Vec<&str> = s.split([',', ' ', '$']).filter(|x| !x.is_empty()).collect();
        match v.len() {
            0 => String::new(),
            1 => v[0].to_string(),
            _ => format!("( {} )", v.join(" $ ")),
        }
    };
    let c_def = format!(
        "( {} NAME '{}'{} SUP {} {}{}{} )",
        c_oid(),
        c_name(),
        if c_desc().is_empty() {
            String::new()
        } else {
            format!(" DESC '{}'", quote(&c_desc()))
        },
        c_sup(),
        c_kind(),
        if list(&c_must()).is_empty() {
            String::new()
        } else {
            format!(" MUST {}", list(&c_must()))
        },
        if list(&c_may()).is_empty() {
            String::new()
        } else {
            format!(" MAY {}", list(&c_may()))
        },
    );

    let lines = |s: &str| -> Vec<String> {
        s.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect()
    };
    let attrs = lines(&attr_draft());
    let classes = lines(&class_draft());
    let problems: Vec<String> = attrs
        .iter()
        .chain(classes.iter())
        .flat_map(|d| {
            check(d, &taken).into_iter().map(move |p| {
                format!(
                    "{}: {p}",
                    names(d).first().cloned().unwrap_or_else(|| "?".into())
                )
            })
        })
        .collect();

    let name = target();
    let exists = own.contains(&name);
    let dn = format!("cn={name},cn=schema,cn=config");
    let (ldif, nix) = if exists {
        let mut l = format!("dn: {dn}\nchangetype: modify\n");
        if !attrs.is_empty() {
            l.push_str("add: olcAttributeTypes\n");
            for a in &attrs {
                l.push_str(&format!("olcAttributeTypes: {a}\n"));
            }
            l.push_str("-\n");
        }
        if !classes.is_empty() {
            l.push_str("add: olcObjectClasses\n");
            for c in &classes {
                l.push_str(&format!("olcObjectClasses: {c}\n"));
            }
            l.push('-');
        }
        (l.trim_end().to_string(), format!("# add these lines to the LDIF file that defines cn={name},\n# in services.openldap.settings.children.\"cn=schema\".includes"))
    } else {
        let mut body = format!("dn: {dn}\nobjectClass: olcSchemaConfig\ncn: {name}\n");
        for a in &attrs {
            body.push_str(&format!("olcAttributeTypes: {a}\n"));
        }
        for c in &classes {
            body.push_str(&format!("olcObjectClasses: {c}\n"));
        }
        let l = body.replacen(
            &format!("dn: {dn}\n"),
            &format!("dn: {dn}\nchangetype: add\n"),
            1,
        );
        (l.trim_end().to_string(), format!("# save as {name}.ldif next to openldap.nix:\n{}\n\n# then, after the files already there:\nservices.openldap.settings.children.\"cn=schema\".includes = [\n  ./{name}.ldif\n];", body.trim_end()))
    };
    let input = "input input-sm input-bordered w-full font-mono text-xs";

    rsx! {
        // New attribute type.
        div { class: "card w-full max-w-md bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "New attribute type" }
                    InfoButton { title: "Writing an attribute type",
                        body: "An attribute type is one kind of value entries can hold - employeeBadge, say. Its definition gives it a numeric OID that no one else uses, a NAME, how values are written (SYNTAX) and how they are compared (EQUALITY, SUBSTR for searching on parts). SINGLE-VALUE allows one value per entry.\\n\\nThe OID must be unique in the world: use a number under your organisation's arc - a Private Enterprise Number from IANA is free - or, only to try things out, OpenLDAP's experimental arc, which the form starts with. Pick the syntax and the matching rules follow.\\n\\nAdd to draft puts the definition in the schema entry's draft; nothing changes on the server until you apply the prepared change." }
                }
                label { class: "mt-1 text-xs text-base-content/70", "OID" }
                input { class: input, value: "{a_oid}", oninput: move |e: Event<FormData>| a_oid.set(e.value()) }
                label { class: "text-xs text-base-content/70", "NAME" }
                input { class: input, value: "{a_name}", placeholder: "employeeBadge", oninput: move |e: Event<FormData>| a_name.set(e.value()) }
                label { class: "text-xs text-base-content/70", "DESC" }
                input { class: input, value: "{a_desc}", placeholder: "what it holds", oninput: move |e: Event<FormData>| a_desc.set(e.value()) }
                label { class: "text-xs text-base-content/70", "SYNTAX" }
                select { class: "select select-sm select-bordered w-full text-xs",
                    onchange: move |e: Event<FormData>| a_syntax.set(e.value().parse().unwrap_or(0)),
                    for (i , (label , _ , _ , _)) in SYNTAXES.iter().enumerate() {
                        option { key: "{i}", value: "{i}", selected: a_syntax() == i, "{label}" }
                    }
                }
                label { class: "mt-1 flex cursor-pointer items-center gap-2 text-xs",
                    input { r#type: "checkbox", class: "checkbox checkbox-xs", checked: a_single(),
                        onchange: move |e: Event<FormData>| a_single.set(e.checked()) }
                    "SINGLE-VALUE: one value per entry"
                }
                pre { class: "{PRE} whitespace-pre-wrap break-all", "{a_def}" }
                button { class: "btn btn-sm mt-1", disabled: a_name().is_empty(),
                    onclick: {
                        let d = a_def.clone();
                        move |_| {
                            let mut v = attr_draft();
                            if !v.is_empty() { v.push('\n'); }
                            v.push_str(&d);
                            attr_draft.set(v);
                        }
                    },
                    "Add to draft"
                }
            }
        }
        // New object class.
        div { class: "card w-full max-w-md bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "New object class" }
                    InfoButton { title: "Writing an object class",
                        body: "An object class says which attribute types an entry may (MAY) and must (MUST) have. To give existing entries new attributes, make it AUXILIARY: it is added to an entry beside its structural class (inetOrgPerson) without changing what the entry is. STRUCTURAL makes a new kind of entry; ABSTRACT a base for others.\\n\\nSUP names the class it builds on - top for a new auxiliary class. MUST and MAY take attribute names, yours or existing ones, separated by spaces or commas.\\n\\nGive it its own OID, under the same arc as your attribute types but a different branch." }
                }
                label { class: "mt-1 text-xs text-base-content/70", "OID" }
                input { class: input, value: "{c_oid}", oninput: move |e: Event<FormData>| c_oid.set(e.value()) }
                label { class: "text-xs text-base-content/70", "NAME" }
                input { class: input, value: "{c_name}", placeholder: "companyPerson", oninput: move |e: Event<FormData>| c_name.set(e.value()) }
                label { class: "text-xs text-base-content/70", "DESC" }
                input { class: input, value: "{c_desc}", oninput: move |e: Event<FormData>| c_desc.set(e.value()) }
                div { class: "flex gap-2",
                    div { class: "flex-1",
                        label { class: "text-xs text-base-content/70", "SUP" }
                        input { class: input, value: "{c_sup}", oninput: move |e: Event<FormData>| c_sup.set(e.value()) }
                    }
                    div { class: "flex-1",
                        label { class: "text-xs text-base-content/70", "kind" }
                        select { class: "select select-sm select-bordered w-full text-xs",
                            onchange: move |e: Event<FormData>| c_kind.set(e.value()),
                            for k in KINDS {
                                option { key: "{k}", value: "{k}", selected: c_kind() == k, "{k}" }
                            }
                        }
                    }
                }
                label { class: "text-xs text-base-content/70", "MUST" }
                input { class: input, value: "{c_must}", placeholder: "employeeBadge", oninput: move |e: Event<FormData>| c_must.set(e.value()) }
                label { class: "text-xs text-base-content/70", "MAY" }
                input { class: input, value: "{c_may}", placeholder: "description, manager", oninput: move |e: Event<FormData>| c_may.set(e.value()) }
                pre { class: "{PRE} whitespace-pre-wrap break-all", "{c_def}" }
                button { class: "btn btn-sm mt-1", disabled: c_name().is_empty(),
                    onclick: {
                        let d = c_def.clone();
                        move |_| {
                            let mut v = class_draft();
                            if !v.is_empty() { v.push('\n'); }
                            v.push_str(&d);
                            class_draft.set(v);
                        }
                    },
                    "Add to draft"
                }
            }
        }
        // The schema entry and the prepared change.
        div { class: "card w-full max-w-xl bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "Your schema entry" }
                    InfoButton { title: "A schema entry of your own",
                        body: "Your definitions go into a schema entry of their own under cn=schema - cn=local, say - not into the shipped files (core, cosine, inetorgperson): those stay as OpenLDAP ships them, so an upgrade never collides with your changes.\\n\\nA new entry is added with ldapadd; definitions for an entry that exists are added to it with ldapmodify. slapd checks every definition when it is applied and refuses one that is malformed, reuses a name or OID, or names an attribute that does not exist.\\n\\nOnce in, a definition can be used at once: add the auxiliary class to an entry's objectClass and give it the new attributes. Changing or removing a definition later is harder - not while any entry uses it - so try new ones on the experimental arc first." }
                }
                p { class: "text-xs text-base-content/70",
                    if own.is_empty() { "No schema entry of your own yet; the draft prepares a new one." } else { "Your entries: {own.join(\", \")}" }
                }
                label { class: "mt-1 text-xs text-base-content/70", "Entry name (cn)" }
                input { class: input, value: "{target}", oninput: move |e: Event<FormData>| target.set(e.value()) }
                label { class: "mt-1 text-xs text-base-content/70", "Attribute types (one definition per line)" }
                textarea { class: "textarea textarea-bordered w-full font-mono text-xs", rows: "3", value: "{attr_draft}",
                    oninput: move |e: Event<FormData>| attr_draft.set(e.value()) }
                label { class: "text-xs text-base-content/70", "Object classes (one definition per line)" }
                textarea { class: "textarea textarea-bordered w-full font-mono text-xs", rows: "3", value: "{class_draft}",
                    oninput: move |e: Event<FormData>| class_draft.set(e.value()) }
                for (i , p) in problems.iter().enumerate() {
                    p { key: "{i}", class: "text-xs text-warning", "{p}" }
                }
                if !attrs.is_empty() || !classes.is_empty() {
                    p { class: INFO_PARA_CLASS,
                        if exists { "cn={name} exists: the definitions are added to it." } else { "cn={name} is new: the change adds it, with the definitions." }
                    }
                    Prepared { ldif, nix, nixos: nixos.clone(), looks_nixos }
                }
            }
        }
    }
}
