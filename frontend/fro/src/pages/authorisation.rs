//! The Security page's Authorisation tile: what an identity may do once the
//! bind has said who it is - the olcAccess rules, how slapd walks them, and
//! a diagram of that walk. Describes openldap.nix like ACCESS_RULES in
//! security.rs; change them together.
use super::diagram::{Hotspot, Label, Node, Wire};
use super::security::{check_detail, Term, ACCESS_RULES, LEVEL_EXAMPLES};
use crate::api;
use crate::app::Route;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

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
pub fn AuthorisationTile(
    /// Only the info button opening the modal, without the card: for the
    /// topic's sub-page heading.
    #[props(default)]
    info_only: bool,
) -> Element {
    let status = use_resource(api::status);
    let s = status.read().clone();
    let whoami = check_detail(&s, "Who am I");
    let anonymous = whoami.as_deref().map(|w| w.contains("anonymous"));
    let summary = match anonymous {
        Some(true) => "Three access rules decide what each identity may do: users read their own entry, GLPI reads everything, the admin writes. Anonymous - this app - sees only the root DSE and the schema.",
        _ => "Three access rules decide what each identity may do: users read their own entry, GLPI reads everything, the admin writes. Anonymous sees only the root DSE and the schema.",
    };

    let body = rsx! {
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
                    "NixOS writes slapd's configuration afresh from openldap.nix at every start and leaves it read-only, so a rule cannot be changed for good with ldapmodify: change openldap.nix and rebuild."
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
    };
    if info_only {
        return rsx! { InfoButton { title: "Authorisation", wide: true, {body} } };
    }
    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    Link { class: "card-title link link-primary", to: Route::SecurityTopic { topic: "authorisation".into() }, "Authorisation" }
                    InfoButton { title: "Authorisation", wide: true, {body} }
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

/// How one request is authorised: the root dn shortcut, then the rules in
/// order, then the level check - as this server has them.
#[component]
pub(super) fn AuthorisationDiagram() -> Element {
    let rule_mid = |i: usize| RULE_Y[i] + RULE_H / 2.0;
    let decide_mid = 235.0;
    rsx! {
        InfoButton { title: "How a request is authorised, step by step", label: "diagram", wide: true,
            p { class: "mb-3 text-sm text-base-content/80",
                "Every request, once the bind has said who the client is, goes through this for each entry and attribute it touches. The rules are this server's, from openldap.nix."
            }
            // As wide as the modal, but never so tall the modal scrolls. The
            // width is capped rather than the svg's height, so the wrapper is
            // exactly the drawing's size and the hotspots stay over their text.
            div { class: "relative mx-auto w-full", style: "max-width: calc((100vh - 13rem) * {W} / {H})",
                svg {
                    view_box: "0 0 {W} {H}",
                    class: "block h-auto w-full",
                    role: "img",
                    "aria-label": "A request is checked against the root dn, then against three access rules in order, then its level is compared with what it needs: allowed or refused",
                    Node { x: 10.0, y: 110.0, w: 200.0, h: 135.0, title: "Request",
                        lines: vec!["identity: a dn,", "or anonymous", "an operation on", "an entry and attribute", "→ needs a level"],
                        linked: vec!["level"],
                    }
                    Wire { points: vec![(210.0, 145.0), (250.0, 145.0)], dir: 'r' }
                    Node { x: 250.0, y: 110.0, w: 160.0, h: 70.0, title: "olcRootDN?",
                        lines: vec!["the database's root"],
                        title_link: true,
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
                                // The {n} is a link to the rule's own modal.
                                tspan { class: "fill-primary underline", "{&rule[..3]}" }
                                tspan { "{&rule[3..]}" }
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
                    Label { x: 860.0, y: 87.0, text: "a level, from the", middle: true, linked: vec!["level"] }
                    Node { x: 890.0, y: 195.0, w: 135.0, h: 80.0, title: "Enough?",
                        lines: vec!["level covers what", "the request needs"],
                        linked: vec!["level"],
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
                        linked: vec!["disclose", "a search"],
                    }
                }
                // Clickable layers over the linked words, in svg units:
                // each covers its whole line, so it is easy to hit.
                Hotspot { x: 16.0, y: 205.0, w: 188.0, h: 19.0, vw: W, vh: H,
                    Term { term: "level", label: "", trigger: rsx! { span {} } }
                }
                Hotspot { x: 256.0, y: 116.0, w: 148.0, h: 20.0, vw: W, vh: H,
                    Term { term: "rootdn", label: "", trigger: rsx! { span {} } }
                }
                for i in 0..3 {
                    Hotspot { key: "h{i}", x: RULE_X + 6.0, y: RULE_Y[i] + 11.0, w: 32.0, h: 20.0, vw: W, vh: H,
                        RuleLink { i }
                    }
                }
                Hotspot { x: 805.0, y: 75.0, w: 110.0, h: 16.0, vw: W, vh: H,
                    Term { term: "level", label: "", trigger: rsx! { span {} } }
                }
                Hotspot { x: 896.0, y: 223.0, w: 123.0, h: 19.0, vw: W, vh: H,
                    Term { term: "level", label: "", trigger: rsx! { span {} } }
                }
                Hotspot { x: 1056.0, y: 318.0, w: 128.0, h: 19.0, vw: W, vh: H,
                    Term { term: "disclose", label: "", trigger: rsx! { span {} } }
                }
                Hotspot { x: 1056.0, y: 386.0, w: 128.0, h: 19.0, vw: W, vh: H,
                    Term { term: "search", label: "", trigger: rsx! { span {} } }
                }
            }
            p { class: INFO_PARA_CLASS,
                "jdoe reading another user's mail, for example: not the root dn; rule 0 matches every entry but jdoe is neither root nor admin, so by * break; rule 1 is only for userPassword, so its to does not match; rule 2 matches, jdoe is neither svc-glpi nor that entry's owner, so by * none - and the entry is left out of jdoe's search."
            }
        }
    }
}

/// What each rule does in the walk, beyond its one-line meaning.
const RULE_ROLE: [&str; 3] = [
    "First in the list, so it sees every request. root and cn=admin get their level here and the walk stops; everyone else is sent on by by * break, as if this rule were not there.",
    "Only for userPassword: for any other attribute its to does not match and the walk moves on. Its by * none ends the walk for everyone it does not name, so nobody can read a password hash.",
    "Everything rule 1 did not take: svc-glpi and the entry's owner read; for anyone else by * none, so the entry is left out of their searches.",
];

/// A rule's {n} in the diagram: opens that rule with what it means and does.
#[component]
fn RuleLink(i: usize) -> Element {
    let (rule, means) = ACCESS_RULES[i];
    rsx! {
        InfoButton {
            title: format!("Rule {{{i}}}"),
            trigger: rsx! { span {} },
            trigger_title: format!("What rule {{{i}}} does"),
            wide: true,
            div { class: "max-w-3xl",
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "The {{{i}}} is the rule's place in the olcAccess list: slapd tries the rules in this order, and the first whose to matches is the one used."
                }
                pre { class: "mt-2 overflow-x-auto rounded-box bg-base-200 p-3 font-mono text-xs leading-relaxed", "{rule}" }
                p { class: INFO_PARA_CLASS, "In words: {means}." }
                p { class: INFO_PARA_CLASS, "{RULE_ROLE[i]}" }
            }
            WhereToFind { topic: "olcaccess" }
        }
    }
}

/// The Authorisation page's Rules tile: the olcAccess rules this server
/// applies now, read live from cn=config, with how to test and change one.
/// The rule parser is shared with Config's ACL tile; the tile is this
/// page's own.
#[component]
pub(super) fn RulesTile() -> Element {
    use super::config_acl::{control_words, databases, what_words, who_words};
    use super::tile::{Tile, H4, PRE};

    let cfg = use_resource(api::admin_config);
    let state = cfg.read().clone();
    let tree = match &state {
        Some(Ok(t)) if !t.entries.is_empty() => Some(t.clone()),
        _ => None,
    };
    // Databases with a suffix hold data; config and monitor are listed too,
    // since their rules decide who may read and change the server itself.
    let dbs: Vec<_> = tree
        .as_ref()
        .map(databases)
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, _, _)| !name.ends_with("frontend"))
        .collect();
    let data_suffix = dbs.iter().find_map(|(_, s, _)| s.clone());
    let summary = match (&state, dbs.is_empty()) {
        (None, _) => "Reading the access rules from the server...".to_string(),
        (_, true) => "The access rules could not be read: they come from cn=config through the admin connection.".to_string(),
        (_, false) => {
            let parts: Vec<String> = dbs
                .iter()
                .map(|(n, s, r)| {
                    let label = s.clone().unwrap_or_else(|| n.rsplit('}').next().unwrap_or(n).to_string());
                    format!("{} on {label}", r.len())
                })
                .collect();
            format!(
                "{} - tried top to bottom, the first match decides.",
                parts.join(", ")
            )
        }
    };
    let suffix = data_suffix.unwrap_or_else(|| "dc=example,dc=org".into());

    rsx! {
            Tile { title: "Rules", to: Route::AuthorisationSub { sub: "rules".into() }, summary, wide: true,
                div { class: "gap-x-8 lg:columns-3 [&_h4]:break-after-avoid [&_pre]:break-inside-avoid [&_p]:break-inside-avoid",
                    h4 { class: H4, "What a rule is" }
                    p { class: "text-sm leading-relaxed text-base-content/80",
                        "Each database has its own list of olcAccess values. A rule reads to what, then one or more by who level:"
                    }
                    pre { class: PRE, "{{1}}to attrs=userPassword\n   by self write\n   by anonymous auth\n   by * none" }
                    p { class: INFO_PARA_CLASS,
                        "The {{1}} is its place in the list. For each entry and attribute a request touches, slapd uses the first rule whose to matches, and in it the first by that matches the requester. A by may end in break (try the next rule) or continue (try the next by); without one, the walk stops. Nothing matched means none."
                    }
                    p { class: INFO_PARA_CLASS,
                        "Order is the whole design: a broad rule above a narrow one hides it. Put the specific rules - passwords, one subtree - before the general to *."
                    }

                    h4 { class: H4, "On this server" }
                    if tree.is_none() {
                        p { class: "mt-1 text-sm text-warning",
                            "cn=config could not be read through the admin connection (LDAP_APP_ADMIN_URL), so the live rules cannot be shown."
                        }
                    }
                    for (name , sfx , rules) in dbs {
                        div { key: "{name}", class: "mt-2 break-inside-avoid",
                            div { class: "text-sm font-medium",
                                "olcDatabase={name}"
                                if let Some(s) = sfx.clone() {
                                    span { class: "font-normal text-base-content/60", " - {s}" }
                                }
                            }
                            if rules.is_empty() {
                                p { class: "text-sm text-warning",
                                    "No rules: the built-in default applies - anyone may read, only the root identity may write."
                                }
                            }
                            for rule in rules {
                                div { key: "{rule.raw}", class: "mt-1 text-xs",
                                    span { class: "font-mono font-semibold", "{{{rule.n}}} " }
                                    span { "{what_words(&rule.what)}: " }
                                    span { class: "text-base-content/80",
                                        {
                                            let mut parts: Vec<String> = rule
                                                .bys
                                                .iter()
                                                .map(|b| {
                                                    let who = who_words(&b.who);
                                                    match (b.level.is_empty(), b.control.is_empty()) {
                                                        (true, false) => format!("{who}: {}", control_words(&b.control)),
                                                        (false, false) => format!("{who} {}, then {}", b.level, control_words(&b.control)),
                                                        _ => format!("{who} {}", b.level),
                                                    }
                                                })
                                                .collect();
                                            if rule.bys.last().is_none_or(|b| b.who != "*") {
                                                parts.push("anyone else none".into());
                                            }
                                            parts.join("; ")
                                        }
                                    }
                                }
                            }
                        }
                    }
                    p { class: INFO_PARA_CLASS,
                        "A database's olcRootDN is not in its list: it passes every rule. "
                        Link { class: "link link-primary", to: Route::ConfigTopic { topic: "acl".into() }, "Config's ACL page: each rule clause by clause" }
                        "."
                    }

                    div { class: "mt-4 break-inside-avoid",
    h4 { class: H4, "Test a rule" }
                    p { class: "text-sm leading-relaxed text-base-content/80",
                        "slapacl asks the rules directly, without a running request: who, which entry, which attribute and level. It reads the configuration files, so it runs as root on the server."
                    }
                    pre { class: PRE, "sudo slapacl -F <slapd.d> \\\n  -D uid=jdoe,ou=people,{suffix} \\\n  -b uid=jdoe,ou=people,{suffix} \\\n  userPassword/write" }
                    p { class: INFO_PARA_CLASS,
                        "It answers ALLOWED or DENIED for each attribute; with -d acl it also prints which rule and which by decided."
                    }
    }
                    div { class: "mt-4 break-inside-avoid",
    h4 { class: H4, "Change a rule" }
                    p { class: "text-sm leading-relaxed text-base-content/80",
                        "Rules are values of olcAccess on the database's entry in cn=config, changed live with ldapmodify as root. The {{n}} picks the place: adding {{1}} pushes the old {{1}} and those after it down one."
                    }
                    pre { class: PRE, "dn: olcDatabase={{1}}mdb,cn=config\nchangetype: modify\nadd: olcAccess\nolcAccess: {{1}}to dn.subtree=\"ou=people,{suffix}\"\n  attrs=mail by users read by * break" }
                    pre { class: PRE, "sudo ldapmodify -Y EXTERNAL -H ldapi:/// -f rule.ldif" }
                    p { class: INFO_PARA_CLASS,
                        "delete: olcAccess with olcAccess: {{2}} removes the third rule. Where the configuration is generated - NixOS writes slapd.d from services.openldap.settings at every start - change the source and rebuild instead, or the change is lost at the next restart."
                    }
    }
                                }
                WhereToFind { topic: "olcaccess" }
            }
        }
}
