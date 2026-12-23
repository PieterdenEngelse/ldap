//! Schema: every object class the server has loaded, as a graph of how they
//! relate.
//!
//! The GRAPH is the page: one box per class, a line from each class to the
//! class it builds on (SUP), drawn left to right from `top`. Clicking a box
//! highlights its chain up to `top` and opens the side panel: the class as a
//! CARD (kind, MUST, MAY, what it builds on, what builds on it) and its RAW
//! definition exactly as the server sent it. Same data as the Object classes
//! page (`/api/object-classes`).
use crate::api::{self, ObjectClass, SchemaSources};
use crate::app::Route;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS, NOTE_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;
use std::collections::{HashMap, HashSet};

/// OpenLDAP's own classes - olc* are the entries under cn=config, audit* the
/// access log's entries in its own database. Hidden by default: they are
/// close to half the schema and none is used in the data tree. They ARE
/// entries, just not in the tree the user's data lives in.
fn is_server_internal(c: &ObjectClass) -> bool {
    let n = c.name.as_deref().unwrap_or("");
    n.starts_with("olc") || n.starts_with("audit")
}

fn name_of(c: &ObjectClass) -> String {
    c.name.clone().unwrap_or_default()
}

/// The "schema files" link's modal on the diagram page.
const SCHEMA_FILES: &str = "A schema file defines object classes and attributes. OpenLDAP ships them with the server, one per subject: core (person, organization, groupOfNames), cosine, inetorgperson, nis (posixAccount, posixGroup) and more. Each comes in two forms: name.schema for the old slapd.conf, and name.ldif to load into cn=config.\n\nA file does nothing until it is loaded. Loading adds it to cn=config as an entry under cn=schema,cn=config; slapd then keeps its own copy in slapd.d, and the original file can change or go without affecting the server. Classes from every loaded file are published together in cn=Subschema, which this diagram reads.";

/// The example in that modal: the start of core.ldif, trimmed to the
/// person class and one of its attributes.
const SCHEMA_EXAMPLE: &str = "dn: cn=core,cn=schema,cn=config
objectClass: olcSchemaConfig
cn: core
olcAttributeTypes: ( 2.5.4.4 NAME ( 'sn' 'surname' )
  DESC 'RFC2256: last (family) name(s) for which the entity is known by'
  SUP name )
olcObjectClasses: ( 2.5.6.6 NAME 'person'
  DESC 'RFC2256: a person'
  SUP top STRUCTURAL
  MUST ( sn $ cn )
  MAY ( userPassword $ telephoneNumber $ seeAlso $ description ) )";

// Geometry, in SVG user units (= CSS px at 100%).
const BOX_H: f64 = 26.0;
const ROW: f64 = 34.0;
const COL_GAP: f64 = 56.0;
const CHAR_W: f64 = 7.3; // 12px monospace
const PAD_X: f64 = 12.0;
const MARGIN: f64 = 8.0;

/// Where every class goes, and which class it hangs from.
#[derive(Clone, PartialEq)]
struct Layout {
    classes: Vec<ObjectClass>,
    parent: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
    x: Vec<f64>,
    y: Vec<f64>,
    w: Vec<f64>,
    width: f64,
    height: f64,
}

impl Layout {
    fn find(&self, name: &str) -> Option<usize> {
        self.classes.iter().position(|c| name_of(c) == name)
    }

    /// `i` and every class above it, up to the root.
    fn chain(&self, i: usize) -> Vec<usize> {
        let mut v = vec![i];
        let mut cur = i;
        while let Some(p) = self.parent[cur] {
            if v.contains(&p) || v.len() > 64 {
                break; // a SUP cycle; a valid schema has none
            }
            v.push(p);
            cur = p;
        }
        v
    }
}

/// A left-to-right tidy tree: depth picks the column, leaves take one row
/// each in name order, and a parent sits level with the middle of its
/// children - so lines never cross.
fn layout(classes: Vec<ObjectClass>) -> Layout {
    let n = classes.len();
    // SUP may name a class by any of its names or by OID, in any case.
    let mut index: HashMap<String, usize> = HashMap::new();
    for (i, c) in classes.iter().enumerate() {
        for key in c.name.iter().chain(c.aliases.iter()).chain(c.oid.iter()) {
            index.insert(key.to_lowercase(), i);
        }
    }
    // RFC 4512 §2.4.1: a class with no SUP is still a subclass of top. Some
    // shipped schemas (OpenLDAP's oath*, subschema itself) leave SUP out.
    // A SUP that is not shown (filtered out) makes the class a root, so
    // nothing drops off the page.
    let top = index.get("top").copied();
    let parent: Vec<Option<usize>> = classes
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let p = match c.sup.first() {
                Some(s) => index.get(&s.to_lowercase()).copied(),
                None => top,
            };
            p.filter(|&p| p != i)
        })
        .collect();
    let mut children = vec![vec![]; n];
    let mut roots = vec![];
    for (i, p) in parent.iter().enumerate() {
        match p {
            Some(p) => children[*p].push(i),
            None => roots.push(i),
        }
    }

    let mut depth = vec![0usize; n];
    let mut y = vec![0.0; n];
    let mut row = 0usize;
    let mut seen = vec![false; n];
    fn place(
        i: usize,
        d: usize,
        children: &[Vec<usize>],
        depth: &mut [usize],
        y: &mut [f64],
        row: &mut usize,
        seen: &mut [bool],
    ) {
        if seen[i] {
            return; // cycle guard
        }
        seen[i] = true;
        depth[i] = d;
        let kids: Vec<usize> = children[i].iter().copied().filter(|&k| !seen[k]).collect();
        if kids.is_empty() {
            y[i] = MARGIN + *row as f64 * ROW;
            *row += 1;
        } else {
            for &k in &kids {
                place(k, d + 1, children, depth, y, row, seen);
            }
            y[i] = (y[kids[0]] + y[*kids.last().unwrap()]) / 2.0;
        }
    }
    for &r in &roots {
        place(r, 0, &children, &mut depth, &mut y, &mut row, &mut seen);
    }
    // Anything unreached sits in a cycle; give it a row rather than lose it.
    for i in 0..n {
        if !seen[i] {
            place(i, 0, &children, &mut depth, &mut y, &mut row, &mut seen);
        }
    }

    let w: Vec<f64> = classes
        .iter()
        .map(|c| name_of(c).chars().count() as f64 * CHAR_W + 2.0 * PAD_X)
        .collect();
    let max_depth = depth.iter().copied().max().unwrap_or(0);
    let mut col_w = vec![0.0f64; max_depth + 1];
    for i in 0..n {
        col_w[depth[i]] = col_w[depth[i]].max(w[i]);
    }
    let mut col_x = vec![MARGIN; max_depth + 1];
    for d in 1..=max_depth {
        col_x[d] = col_x[d - 1] + col_w[d - 1] + COL_GAP;
    }
    let x: Vec<f64> = (0..n).map(|i| col_x[depth[i]]).collect();
    let width = col_x[max_depth] + col_w[max_depth] + MARGIN;
    let height = MARGIN * 2.0 + row.max(1) as f64 * ROW - (ROW - BOX_H);

    Layout {
        classes,
        parent,
        children,
        x,
        y,
        w,
        width,
        height,
    }
}

/// /schema - the header's Schema link: a tile per view of the schema, the
/// diagram first.
#[component]
pub fn Schema() -> Element {
    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Schema" }
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80",
            "The schema says which object classes and attributes the server knows: what an entry may be, and what it must and may hold."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            super::tile::Tile {
                title: "Diagram",
                to: Route::SchemaDiagram {},
                summary: "Every object class the server has loaded, drawn as a tree of what each builds on, read live from the server.".to_string(),
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "One box per object class, with a line from each class to the class it builds on (its SUP), from top on the left. The classes are read live from the server's cn=Subschema, so a schema file loaded into cn=config shows up here."
                }
                p { class: INFO_PARA_CLASS,
                    "Click a class to highlight its chain up to top and see its required (MUST) and allowed (MAY) attributes, its definition as the server sent it, and the schema file it comes from."
                }
            }
        }
    }
}

/// /schema/diagram - every object class as a graph of what it builds on.
#[component]
pub fn SchemaDiagram() -> Element {
    let data = use_resource(api::object_classes);
    // Which file each class comes from; needs the admin connection.
    let sources = use_resource(api::admin_schema_sources);
    let sources: Option<SchemaSources> = match &*sources.read() {
        Some(Ok(s)) => Some(s.clone()),
        _ => None,
    };
    let show_internal = use_signal(|| false);
    // By name, not index: indices move when the filter changes.
    let selected = use_signal(|| Some("inetOrgPerson".to_string()));

    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::Schema {}, "Schema" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "Diagram" }
        }
        p { class: "mb-4 text-sm text-base-content/80",
            "How the server's object classes relate: each line joins a class to the class it builds on ("
            InfoButton {
                title: "SUP",
                label: "SUP".to_string(),
                body: "SUP names a class's superclass: the class it builds on. A class inherits everything its superclass requires and allows, so an entry of inetOrgPerson must also satisfy organizationalPerson, person and top.\n\nEvery class except top has one; a class whose definition leaves SUP out still builds on top.",
                p { class: INFO_PARA_CLASS,
                    a {
                        class: "link link-primary",
                        href: "https://www.rfc-editor.org/rfc/rfc4512#section-2.4",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "RFC 4512 §2.4: object classes and how they inherit from a superclass"
                    }
                }
            }
            "), from top on the left. "
            "Click a class to see its chain, its attributes, its definition and the schema file it comes from."
        }
        p { class: "mb-4 text-sm text-base-content/80",
            "The classes come from "
            InfoButton { title: "Schema files", label: "schema files", wide: true,
                body: SCHEMA_FILES.to_string(),
                div { class: "mt-4 max-w-4xl",
                    h4 { class: super::tile::H4, "Example: person, from core.ldif" }
                    pre { class: super::tile::PRE, "{SCHEMA_EXAMPLE}" }
                    p { class: INFO_PARA_CLASS,
                        "The dn names the file's entry under cn=schema,cn=config. Each olcAttributeTypes line defines an attribute by its OID and names; each olcObjectClasses line a class: its OID, its name, the class it builds on (SUP), its kind (STRUCTURAL, AUXILIARY or ABSTRACT), and the attributes an entry of it MUST and MAY hold. A line that goes on starts with a space."
                    }
                }
                WhereToFind { topic: "schema" }
            }
            " - here core, cosine and inetorgperson - loaded into cn=config, merged with the classes slapd defines itself, and published in cn=Subschema, which is what this page reads. "
            Link { class: "link link-primary", to: Route::Config {}, "The files themselves, core.schema first, are on the Config page" }
            "."
        }
        p { class: "mb-4 text-sm text-base-content/80",
            span { class: "font-medium text-base-content", "An entry of a class must also satisfy every class it builds on. " }
            "A class's own MUST and MAY lists are only part of the story: an entry gets the MUST and MAY attributes of every class in its chain up to top, added together. "
            "Take inetOrgPerson, which builds on organizationalPerson, then person, then top. inetOrgPerson itself requires nothing, but person requires cn and sn, and top requires objectClass - "
            "so an inetOrgPerson entry without a cn is refused. It may hold any attribute that any of the four allows."
        }
        // Loading, backend unreachable, directory error, empty and loaded are
        // distinct states - an unreachable server never draws as an empty graph.
        match &*data.read() {
            None => rsx! { p { class: "opacity-70", "Reading the schema…" } },
            Some(Err(e)) => rsx! { p { class: "text-error", "{e}" } },
            Some(Ok(d)) if d.ldap.as_deref() != Some("ok") => rsx! {
                p { class: "text-error",
                    "{d.url.clone().unwrap_or_default()}: {d.error.clone().unwrap_or_default()}"
                }
            },
            Some(Ok(d)) if d.classes.is_empty() => rsx! {
                p { "{d.url.clone().unwrap_or_default()} answered, with no object classes." }
            },
            Some(Ok(d)) => rsx! {
                Loaded { classes: d.classes.clone(), show_internal, selected, sources: sources.clone() }
            },
        }
    }
}

#[component]
fn Loaded(
    classes: Vec<ObjectClass>,
    show_internal: Signal<bool>,
    selected: Signal<Option<String>>,
    sources: Option<SchemaSources>,
) -> Element {
    let internal = classes.iter().filter(|c| is_server_internal(c)).count();
    let shown: Vec<ObjectClass> = classes
        .iter()
        .filter(|c| show_internal() || !is_server_internal(c))
        .cloned()
        .collect();
    let count = shown.len();
    let lay = layout(shown);
    let sel = selected().and_then(|s| lay.find(&s));

    let total = classes.len();
    rsx! {
        // First on the page, above the note that explains it: the one choice
        // that changes what the graph contains.
        label { class: "mb-3 flex w-fit cursor-pointer items-center gap-3 text-sm",
            input {
                r#type: "checkbox",
                class: "toggle toggle-primary",
                checked: show_internal(),
                onchange: move |e| show_internal.set(e.checked()),
            }
            span { class: "font-medium",
                if show_internal() {
                    "Showing all {total} classes"
                } else {
                    "Show all {total} classes, including the server's own {internal}"
                }
            }
        }
        div { class: "mb-3 rounded-box border border-base-content/15 bg-base-100 p-3 text-sm text-base-content/80",
            p {
                span { class: "font-medium text-base-content", "The server's own classes are hidden by default. " }
                "{internal} of the {total} classes describe the server, not your data:"
            }
            ul { class: "mt-1 list-inside list-disc",
                li {
                    span { class: "font-mono text-red-orange", "olc…" }
                    " classes are for the entries under cn=config, where OpenLDAP keeps its own configuration."
                }
                li {
                    span { class: "font-mono text-red-orange", "audit…" }
                    " classes describe the change log the access-log feature writes, in a separate log database."
                }
            }
            p { class: "mt-1",
                "Neither is used on entries in your data tree (people, groups, units). Showing them would nearly double the graph. The toggle above shows them."
            }
        }
        div { class: "mb-3 flex flex-wrap items-center gap-x-6 gap-y-2 text-sm",
            span { class: "font-medium", "{count} classes in the graph" }
            Legend {}
        }
        div { class: "flex flex-col items-start gap-4 lg:flex-row",
            div { class: "max-h-[calc(100vh-12rem)] w-full overflow-auto rounded-box border border-base-content/15 bg-base-100 lg:flex-1",
                Graph { lay: lay.clone(), sel, selected }
            }
            div { class: "w-full lg:sticky lg:top-20 lg:w-[30rem] lg:shrink-0",
                match sel {
                    Some(i) => rsx! { Panel { lay: lay.clone(), i, selected, sources: sources.clone() } },
                    None => rsx! {
                        p { class: "text-sm text-base-content/70", "Click a class in the graph." }
                    },
                }
            }
        }
    }
}

/// Box fill and outline by kind. Structural classes are what an entry IS, so
/// they get the strong colour; auxiliary ones are add-ons, dashed; abstract
/// ones are only ever built on.
fn kind_style(kind: &str) -> (&'static str, Option<&'static str>) {
    match kind {
        "STRUCTURAL" => ("fill-primary/15 stroke-primary", None),
        "AUXILIARY" => ("fill-secondary/10 stroke-secondary", Some("4 3")),
        _ => ("fill-base-200 stroke-base-content/40", None),
    }
}

#[component]
fn Legend() -> Element {
    rsx! {
        div { class: "flex items-center gap-4 text-xs text-base-content/70",
            for (kind , label) in [("STRUCTURAL", "structural"), ("AUXILIARY", "auxiliary"), ("ABSTRACT", "abstract")] {
                span { key: "{kind}", class: "flex items-center gap-1.5",
                    svg { width: "22", height: "14", view_box: "0 0 22 14",
                        rect {
                            x: "1",
                            y: "1",
                            width: "20",
                            height: "12",
                            rx: "3",
                            class: kind_style(kind).0,
                            stroke_width: "1.5",
                            stroke_dasharray: kind_style(kind).1.unwrap_or("none"),
                        }
                    }
                    "{label}"
                }
            }
        }
    }
}

#[component]
fn Graph(lay: Layout, sel: Option<usize>, selected: Signal<Option<String>>) -> Element {
    let chain: HashSet<usize> = sel
        .map(|i| lay.chain(i))
        .unwrap_or_default()
        .into_iter()
        .collect();
    let n = lay.classes.len();
    let mid = |i: usize| lay.y[i] + BOX_H / 2.0;

    rsx! {
        svg {
            width: "{lay.width}",
            height: "{lay.height}",
            view_box: "0 0 {lay.width} {lay.height}",
            class: "block",
            // Lines first, so boxes sit on top of them.
            for i in (0..n).filter(|&i| lay.parent[i].is_some()) {
                {
                    let p = lay.parent[i].unwrap();
                    let (x1, y1) = (lay.x[p] + lay.w[p], mid(p));
                    let (x2, y2) = (lay.x[i], mid(i));
                    let cx = (x1 + x2) / 2.0;
                    let on = chain.contains(&i);
                    rsx! {
                        path {
                            key: "e{i}",
                            d: "M{x1},{y1} C{cx},{y1} {cx},{y2} {x2},{y2}",
                            fill: "none",
                            class: if on { "stroke-primary" } else { "stroke-base-content/25" },
                            stroke_width: if on { "2.5" } else { "1.2" },
                        }
                    }
                }
            }
            for i in 0..n {
                {
                    let c = &lay.classes[i];
                    let name = name_of(c);
                    let (style, dash) = kind_style(c.kind.as_deref().unwrap_or(""));
                    let is_sel = sel == Some(i);
                    let on = chain.contains(&i);
                    let click_name = name.clone();
                    rsx! {
                        g {
                            key: "n{i}",
                            class: "cursor-pointer",
                            onclick: move |_| selected.set(Some(click_name.clone())),
                            title { "{name} - {c.kind.clone().unwrap_or_default().to_lowercase()}" }
                            rect {
                                x: "{lay.x[i]}",
                                y: "{lay.y[i]}",
                                width: "{lay.w[i]}",
                                height: "{BOX_H}",
                                rx: "5",
                                class: "{style}",
                                stroke_width: if is_sel { "3" } else if on { "2" } else { "1.2" },
                                stroke_dasharray: dash.unwrap_or("none"),
                            }
                            text {
                                x: "{lay.x[i] + PAD_X}",
                                y: "{mid(i)}",
                                dominant_baseline: "central",
                                class: if is_sel { "fill-base-content font-mono text-xs font-bold" } else { "fill-base-content font-mono text-xs" },
                                "{name}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The selected class: its chain up to top, the card, what builds on it, and
/// the raw definition.
#[component]
fn Panel(
    lay: Layout,
    i: usize,
    selected: Signal<Option<String>>,
    sources: Option<SchemaSources>,
) -> Element {
    let c = lay.classes[i].clone();
    // Root first, so it reads top › … › this class.
    let mut chain = lay.chain(i);
    chain.reverse();
    let kids: Vec<String> = lay.children[i]
        .iter()
        .map(|&k| name_of(&lay.classes[k]))
        .collect();

    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "flex flex-wrap items-center gap-1 text-sm",
                span { class: "mr-1 text-xs font-semibold text-base-content/60", "Builds on" }
                for (n , &k) in chain.iter().enumerate() {
                    span { key: "{k}", class: "flex items-center gap-1",
                        if n > 0 {
                            span { class: "text-base-content/40", "›" }
                        }
                        ClassChip { name: name_of(&lay.classes[k]), selected, current: k == i }
                    }
                }
            }
            ClassCard { class: c.clone() }
            SourceLine { class: c.clone(), sources }
            if !kids.is_empty() {
                div { class: "flex flex-wrap items-center gap-1 text-sm",
                    span { class: "mr-1 text-xs font-semibold text-base-content/60", "Built on by" }
                    for k in kids {
                        ClassChip { key: "{k}", name: k.clone(), selected, current: false }
                    }
                }
            }
        }
    }
}

/// Where the selected class comes from: a loaded schema file, or slapd.
#[component]
fn SourceLine(class: ObjectClass, sources: Option<SchemaSources>) -> Element {
    let mut names = vec![name_of(&class)];
    names.extend(class.aliases.iter().cloned());
    let line = match &sources {
        None => rsx! { "unknown - reading which file defines it needs the admin connection" },
        Some(s) if s.files.is_empty() => {
            rsx! { "unknown - the admin connection could not read cn=schema,cn=config" }
        }
        Some(s) => match s.file_of(&names) {
            Some(f) => {
                let file = f.file.clone().unwrap_or_default();
                let order = f.order.unwrap_or(0);
                rsx! {
                    span { class: "font-mono", "{file}.ldif" }
                    " (also shipped as {file}.schema), loaded as cn={{{order}}}{file},cn=schema,cn=config - "
                    Link { class: "link link-primary", to: Route::Config {}, "the schema files, on Config" }
                }
            }
            None if names[0].starts_with("olc") => {
                rsx! { "built into slapd: the schema of its own configuration, cn=config" }
            }
            None => {
                rsx! { "built into slapd, from no file: one of the classes slapd needs to run, such as top, or of its monitor and access log" }
            }
        },
    };
    rsx! {
        div { class: "flex flex-wrap items-baseline gap-1 text-sm",
            span { class: "mr-1 text-xs font-semibold text-base-content/60", "Comes from" }
            span { class: "text-base-content/80", {line} }
        }
    }
}

/// A class name that selects that class.
#[component]
fn ClassChip(name: String, selected: Signal<Option<String>>, current: bool) -> Element {
    let n = name.clone();
    rsx! {
        button {
            class: if current { "btn btn-xs btn-primary font-mono" } else { "btn btn-xs btn-ghost font-mono" },
            onclick: move |_| selected.set(Some(n.clone())),
            "{name}"
        }
    }
}

#[component]
fn ClassCard(class: ObjectClass) -> Element {
    let c = class;
    let name = c.name.clone().unwrap_or_default();
    let kind = c.kind.clone().unwrap_or_default();
    let kind_class = match kind.as_str() {
        "STRUCTURAL" => "badge badge-sm badge-primary",
        "AUXILIARY" => "badge badge-sm badge-secondary badge-outline",
        _ => "badge badge-sm badge-ghost",
    };

    rsx! {
        div { class: "card w-full border border-base-content/15 bg-base-100 shadow-sm",
            div { class: "card-body gap-2 p-3",
                div { class: "flex flex-wrap items-baseline gap-2",
                    span { class: "font-mono font-semibold", "{name}" }
                    span { class: kind_class, "{kind.to_lowercase()}" }
                    if c.obsolete == Some(true) {
                        span { class: "badge badge-sm badge-warning", "obsolete" }
                    }
                    if !c.aliases.is_empty() {
                        span { class: "text-xs text-base-content/60", "also {c.aliases.join(\", \")}" }
                    }
                }
                if let Some(d) = c.desc.clone() {
                    p { class: "text-sm text-base-content/80", "{d}" }
                }
                if !c.must.is_empty() {
                    AttrRow { label: "MUST", attrs: c.must.clone(), strong: true }
                }
                if !c.may.is_empty() {
                    AttrRow { label: "MAY", attrs: c.may.clone(), strong: false }
                }
                if c.must.is_empty() && c.may.is_empty() {
                    p { class: NOTE_CLASS, "No attributes of its own." }
                }
                if !c.raw.is_empty() {
                    div { class: "text-xs",
                        div { class: "text-base-content/60", "Definition, as the server states it" }
                        pre { class: "mt-1 overflow-x-auto whitespace-pre-wrap break-all rounded bg-base-200 p-2 font-mono leading-snug",
                            "{c.raw}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AttrRow(label: &'static str, attrs: Vec<String>, strong: bool) -> Element {
    let chip = if strong {
        "badge badge-sm font-mono badge-neutral"
    } else {
        "badge badge-sm font-mono badge-ghost"
    };
    rsx! {
        div { class: "flex items-start gap-2",
            span { class: "w-10 shrink-0 pt-0.5 text-xs font-semibold text-base-content/60", "{label}" }
            div { class: "flex flex-wrap gap-1",
                for a in attrs {
                    span { key: "{a}", class: chip, "{a}" }
                }
            }
        }
    }
}
