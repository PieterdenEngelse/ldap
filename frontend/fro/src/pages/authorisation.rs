//! The Security page's Authorisation tile: what an identity may do once the
//! bind has said who it is - the olcAccess rules, how slapd walks them, and
//! a diagram of that walk. Describes openldap.nix like ACCESS_RULES in
//! security.rs; change them together.
use super::security::{check_detail, Term, ACCESS_RULES, LEVEL_EXAMPLES};
use crate::api;
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

/// OpenLDAP's access levels, lowest first: each includes those above it.
const LEVELS: [(&str, &str); 8] = [
    ("none", "nothing - not even that the entry exists"),
    (
        "disclose",
        "may learn that it exists: refusals give the honest error",
    ),
    (
        "auth",
        "may use it to log in: a bind is checked against userPassword",
    ),
    ("compare", "may ask whether it holds a value: yes or no"),
    ("search", "may use it in a search filter"),
    ("read", "may see its values"),
    ("write", "may add, change and delete values"),
    (
        "manage",
        "write, plus what normal checks forbid, such as operational attributes",
    ),
];

#[component]
pub fn AuthorisationTile() -> Element {
    let status = use_resource(api::status);
    let s = status.read().clone();
    let whoami = check_detail(&s, "Who am I");
    let anonymous = whoami.as_deref().map(|w| w.contains("anonymous"));
    let summary = match anonymous {
        Some(true) => "Three access rules decide what each identity may do: users read their own entry, GLPI reads everything, the admin writes. Anonymous - this app - sees only the root DSE and the schema.",
        _ => "Three access rules decide what each identity may do: users read their own entry, GLPI reads everything, the admin writes. Anonymous sees only the root DSE and the schema.",
    };

    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    h2 { class: "card-title", "Authorisation" }
                    InfoButton { title: "Authorisation", wide: true,
                        div { class: "grid gap-x-8 lg:grid-cols-4",
                            div {
                                h4 { class: "text-sm font-semibold", "What it is" }
                                p { class: INFO_PARA_CLASS,
                                    "Authentication says who a client is; authorisation decides what that identity may do. In OpenLDAP that is the "
                                    Term { term: "access", label: "access rules" }
                                    ": the " Term { term: "olcaccess", label: "olcAccess" } " values on each database, checked on every request."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "A rule grants a level. Each level includes the ones above it in this list:"
                                }
                                table { class: "table table-sm mt-1 text-sm",
                                    tbody {
                                        for (level , what) in LEVELS {
                                            tr { key: "{level}",
                                                td { class: "align-top font-mono text-xs font-medium",
                                                    if level == "disclose" {
                                                        Term { term: "disclose", label: "disclose" }
                                                    } else {
                                                        "{level}"
                                                    }
                                                }
                                                td { class: "align-top text-base-content/80", "{what}" }
                                            }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The database's " Term { term: "rootdn", label: "olcRootDN" } " needs no level: it passes every rule."
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "How a level is decided" }
                                p { class: INFO_PARA_CLASS,
                                    "The level is not stored on the user. " Term { term: "slapd", label: "slapd works it out" } " on every request, separately for each entry and attribute the request touches."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "1. What the request needs. " }
                                    Term { term: "search", label: "A search needs search on the attributes in its filter" } ", then read on each attribute it returns; a compare needs compare; a modify write on every attribute it changes; an add or delete write on the entry and on its parent's children; a password " Term { term: "bind", label: "bind" } " auth on userPassword."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "2. Which rule applies. " }
                                    "slapd walks the olcAccess list from the top. The first rule whose to matches the entry and attribute is the one used: all entries (*), a subtree, a filter, certain attributes. Within it, the first by that matches the requester decides: everyone (*), anonymous, any logged-in user (users), the entry's owner (self), a dn or subtree of dns, a group's members, or the connection (ssf=, peername=)."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "That by gives a level. Then a control word: normally it stops there; break goes on to the next rule, continue to the next by in the same rule. If nothing matches, the answer is no - every list ends in an unwritten by * none."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "3. Grant or refuse. " }
                                    "If the level reached covers the need, the request goes through. If not, it fails - or the item just does not show up: a search leaves the entry out, and without disclose the server does not even admit the entry exists."
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "On NixOS" }
                                p { class: INFO_PARA_CLASS, "The data tree's rules, in openldap.nix:" }
                                table { class: "table table-sm mt-1 text-sm",
                                    tbody {
                                        for (rule , means) in ACCESS_RULES {
                                            tr { key: "{rule}",
                                                td { class: "align-top",
                                                    div { class: "font-mono text-xs", "{rule}" }
                                                    div { class: "mt-0.5 text-base-content/80", "{means}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Root is olcRootDN too, so it passes regardless; cn=config has one rule of its own, manage for root and none for anyone else. The last rule ends in by * none, so an anonymous connection sees no entry under the tree at all - this app works anonymously only because it reads the root DSE and the schema, which sit outside these rules and are open to anyone."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "NixOS writes slapd's configuration afresh from openldap.nix at every start, so a rule changed with ldapmodify works at once but is gone after the next restart. To change a rule for good, change openldap.nix and rebuild."
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Walked through" }
                                table { class: "table table-sm mt-2 text-sm",
                                    tbody {
                                        for row in LEVEL_EXAMPLES {
                                            tr { key: "{row[0]}",
                                                td { class: "align-top",
                                                    div {
                                                        span { class: "font-medium", "{row[0]}" }
                                                        span { class: "text-base-content/80", " - {row[4]}" }
                                                    }
                                                    div { class: "mt-0.5 font-mono text-xs text-base-content/70",
                                                        "rule 0: {row[1]} · rule 1: {row[2]} · rule 2: {row[3]}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "So jdoe has write on their own password, read on the rest of their own entry, and nothing on anyone else's: a level is where an identity lands in this list, for one entry and one attribute."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.openldap.org/doc/admin26/access-control.html",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "OpenLDAP Admin Guide: access control"
                                    }
                                }
                            }
                        }
                    }
                    AuthorisationDiagram {}
                }
                p { class: "text-sm text-base-content/80", "{summary}" }
            }
        }
    }
}

// The diagram: one request's walk through the rules, left to right.
const W: f64 = 1200.0;
const H: f64 = 450.0;
const RULE_X: f64 = 450.0;
const RULE_W: f64 = 400.0;
const RULE_H: f64 = 70.0;
const RULE_Y: [f64; 3] = [110.0, 200.0, 290.0];
const NONE_Y: f64 = 380.0;
const NONE_H: f64 = 50.0;
/// Where the rules' outcomes join before the level check.
const JOIN_X: f64 = 870.0;

/// The three rules as drawn: two lines each, short enough for the box.
const RULE_LINES: [(&str, &str); 3] = [
    (
        "{0} to *",
        "by root manage · by cn=admin write · by * break",
    ),
    (
        "{1} to attrs=userPassword",
        "by self write · by anonymous auth · by * none",
    ),
    ("{2} to *", "by svc-glpi read · by self read · by * none"),
];

/// An arrowhead whose tip is at (x, y), pointing right, left, up or down.
fn head(x: f64, y: f64, dir: char) -> String {
    let (a, b) = match dir {
        'r' => ((x - 9.0, y - 4.5), (x - 9.0, y + 4.5)),
        'l' => ((x + 9.0, y - 4.5), (x + 9.0, y + 4.5)),
        'u' => ((x - 4.5, y + 9.0), (x + 4.5, y + 9.0)),
        _ => ((x - 4.5, y - 9.0), (x + 4.5, y - 9.0)),
    };
    format!("{x},{y} {},{} {},{}", a.0, a.1, b.0, b.1)
}

/// A box with an orange heading and plain lines under it.
#[component]
fn Node(x: f64, y: f64, w: f64, h: f64, title: &'static str, lines: Vec<&'static str>) -> Element {
    rsx! {
        rect {
            x: "{x}", y: "{y}", width: "{w}", height: "{h}", rx: "8",
            class: "fill-base-100 stroke-base-content/30",
            stroke_width: "1",
        }
        text { x: "{x + 10.0}", y: "{y + 22.0}", font_size: "13", font_weight: "600", class: "text-red-orange", fill: "currentColor",
            "{title}"
        }
        for (j , line) in lines.iter().enumerate() {
            text { key: "{j}", x: "{x + 10.0}", y: "{y + 42.0 + j as f64 * 17.0}", font_size: "12", class: "fill-base-content/80",
                "{line}"
            }
        }
    }
}

/// A connector: a polyline through `points`, an arrowhead at its end.
#[component]
fn Wire(points: Vec<(f64, f64)>, dir: char) -> Element {
    let path = points
        .iter()
        .map(|(x, y)| format!("{x},{y}"))
        .collect::<Vec<_>>()
        .join(" ");
    let (tx, ty) = *points.last().unwrap_or(&(0.0, 0.0));
    rsx! {
        polyline { points: "{path}", fill: "none", class: "stroke-base-content/60", stroke_width: "1.5" }
        polygon { points: head(tx, ty, dir), class: "fill-base-content/60" }
    }
}

/// A small label beside a connector.
#[component]
fn Label(x: f64, y: f64, text: &'static str, #[props(default)] middle: bool) -> Element {
    rsx! {
        text {
            x: "{x}", y: "{y}", font_size: "11.5",
            text_anchor: if middle { "middle" } else { "start" },
            class: "fill-base-content/70",
            "{text}"
        }
    }
}

/// How one request is authorised: the root dn shortcut, then the rules in
/// order, then the level check - as this server has them.
#[component]
fn AuthorisationDiagram() -> Element {
    let rule_mid = |i: usize| RULE_Y[i] + RULE_H / 2.0;
    let decide_mid = 235.0;
    rsx! {
        InfoButton { title: "How a request is authorised, step by step", label: "diagram", wide: true,
            p { class: "mb-3 text-sm text-base-content/80",
                "Every request, once the bind has said who the client is, goes through this for each entry and attribute it touches. The rules are this server's, from openldap.nix."
            }
            // As wide as the modal, but never so tall the modal scrolls.
            div { class: "w-full",
                svg {
                    view_box: "0 0 {W} {H}",
                    class: "block h-auto w-full",
                    style: "max-height: calc(100vh - 13rem)",
                    role: "img",
                    "aria-label": "A request is checked against the root dn, then against three access rules in order, then its level is compared with what it needs: allowed or refused",
                    Node { x: 10.0, y: 110.0, w: 200.0, h: 135.0, title: "Request",
                        lines: vec!["identity: a dn,", "or anonymous", "an operation on", "an entry and attribute", "→ needs a level"],
                    }
                    Wire { points: vec![(210.0, 145.0), (250.0, 145.0)], dir: 'r' }
                    Node { x: 250.0, y: 110.0, w: 160.0, h: 70.0, title: "olcRootDN?",
                        lines: vec!["the database's root"],
                    }
                    // yes: past every rule, straight to allowed.
                    Wire { points: vec![(330.0, 110.0), (330.0, 60.0), (1120.0, 60.0), (1120.0, 108.0)], dir: 'd' }
                    Label { x: 725.0, y: 52.0, text: "yes - skips every rule", middle: true }
                    Wire { points: vec![(410.0, 145.0), (448.0, 145.0)], dir: 'r' }
                    Label { x: 418.0, y: 138.0, text: "no" }
                    for (i , (rule , bys)) in RULE_LINES.iter().enumerate() {
                        g { key: "r{i}",
                            rect {
                                x: "{RULE_X}", y: "{RULE_Y[i]}", width: "{RULE_W}", height: "{RULE_H}", rx: "8",
                                class: "fill-base-100 stroke-base-content/30",
                                stroke_width: "1",
                            }
                            text { x: "{RULE_X + 10.0}", y: "{RULE_Y[i] + 26.0}", font_size: "12.5", font_weight: "600", class: "fill-base-content font-mono",
                                "{rule}"
                            }
                            text { x: "{RULE_X + 10.0}", y: "{RULE_Y[i] + 50.0}", font_size: "11.5", class: "fill-base-content/80 font-mono",
                                "{bys}"
                            }
                            // Out to the join: a by matched, here is a level.
                            line {
                                x1: "{RULE_X + RULE_W}", y1: "{rule_mid(i)}", x2: "{JOIN_X}", y2: "{rule_mid(i)}",
                                class: "stroke-base-content/60", stroke_width: "1.5",
                            }
                            // Down to the next: to did not match, or by * break.
                            Wire {
                                points: vec![(RULE_X + 200.0, RULE_Y[i] + RULE_H), (RULE_X + 200.0, if i < 2 { RULE_Y[i + 1] - 2.0 } else { NONE_Y - 2.0 })],
                                dir: 'd',
                            }
                        }
                    }
                    Label { x: RULE_X + 210.0, y: RULE_Y[0] + RULE_H + 14.0, text: "break: on to the next rule" }
                    Label { x: RULE_X + 210.0, y: RULE_Y[1] + RULE_H + 14.0, text: "to does not match: next rule" }
                    Label { x: RULE_X + 210.0, y: RULE_Y[2] + RULE_H + 14.0, text: "to does not match" }
                    rect {
                        x: "{RULE_X}", y: "{NONE_Y}", width: "{RULE_W}", height: "{NONE_H}", rx: "8",
                        class: "fill-base-200 stroke-base-content/30",
                        stroke_width: "1", stroke_dasharray: "5 4",
                    }
                    text { x: "{RULE_X + 10.0}", y: "{NONE_Y + 30.0}", font_size: "12", class: "fill-base-content/80",
                        "no rule left: the unwritten by * none"
                    }
                    line {
                        x1: "{RULE_X + RULE_W}", y1: "{NONE_Y + NONE_H / 2.0}", x2: "{JOIN_X}", y2: "{NONE_Y + NONE_H / 2.0}",
                        class: "stroke-base-content/60", stroke_width: "1.5",
                    }
                    line {
                        x1: "{JOIN_X}", y1: "{rule_mid(0)}", x2: "{JOIN_X}", y2: "{NONE_Y + NONE_H / 2.0}",
                        class: "stroke-base-content/60", stroke_width: "1.5",
                    }
                    Wire { points: vec![(JOIN_X, decide_mid), (888.0, decide_mid)], dir: 'r' }
                    Label { x: 860.0, y: 100.0, text: "first by that matches", middle: true }
                    Label { x: 860.0, y: 87.0, text: "a level, from the", middle: true }
                    Node { x: 890.0, y: 195.0, w: 135.0, h: 80.0, title: "Enough?",
                        lines: vec!["level covers what", "the request needs"],
                    }
                    Wire { points: vec![(1025.0, 220.0), (1037.0, 220.0), (1037.0, 150.0), (1048.0, 150.0)], dir: 'r' }
                    Label { x: 1029.0, y: 212.0, text: "yes" }
                    Wire { points: vec![(1025.0, 250.0), (1037.0, 250.0), (1037.0, 345.0), (1048.0, 345.0)], dir: 'r' }
                    Label { x: 1029.0, y: 268.0, text: "no" }
                    Node { x: 1050.0, y: 110.0, w: 140.0, h: 75.0, title: "Allowed",
                        lines: vec!["the operation", "goes ahead"],
                    }
                    Node { x: 1050.0, y: 290.0, w: 140.0, h: 140.0, title: "Refused",
                        lines: vec!["with disclose:", "insufficientAccess", "without: noSuchObject,", "or left out of", "a search"],
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "jdoe reading another user's mail, for example: not the root dn; rule 0 matches every entry but jdoe is neither root nor admin, so by * break; rule 1 is only for userPassword, so its to does not match; rule 2 matches, jdoe is neither svc-glpi nor that entry's owner, so by * none - and the entry is left out of jdoe's search."
            }
        }
    }
}
