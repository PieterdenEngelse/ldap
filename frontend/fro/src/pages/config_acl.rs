//! Config's ACL tile: the access rules (olcAccess) of every database, read
//! live from cn=config through the admin connection and spelled out clause
//! by clause. The Authorisation tile on Security explains how slapd walks
//! them; this shows what is configured now.
use super::tile::{Tile, H4};
use crate::api::{self, AdminTree};
use crate::app::Route;
use crate::components::{WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

/// One by clause: who, level, what happens after.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct By {
    pub(super) who: String,
    pub(super) level: String,
    pub(super) control: String,
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Rule {
    pub(super) n: String,
    pub(super) what: String,
    pub(super) bys: Vec<By>,
    pub(super) raw: String,
}

/// Words of a rule, keeping "quoted values" whole.
fn tokens(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut quoted = false;
    for ch in s.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                cur.push(ch);
            }
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// "{1}to attrs=userPassword by self write by * none" into its parts.
fn parse(raw: &str) -> Rule {
    let (n, rest) = match raw.strip_prefix('{').and_then(|r| r.split_once('}')) {
        Some((n, r)) => (n.to_string(), r),
        None => (String::new(), raw),
    };
    let t = tokens(rest);
    let mut what = vec![];
    let mut bys = vec![];
    let mut i = 0;
    if t.first().map(String::as_str) == Some("to") {
        i = 1;
    }
    while i < t.len() && t[i] != "by" {
        what.push(t[i].clone());
        i += 1;
    }
    while i < t.len() {
        // t[i] == "by"
        let who = t.get(i + 1).cloned().unwrap_or_default();
        let mut j = i + 2;
        let mut level = String::new();
        let mut control = String::new();
        while j < t.len() && t[j] != "by" {
            match t[j].as_str() {
                "stop" | "continue" | "break" => control = t[j].clone(),
                w if level.is_empty() => level = w.to_string(),
                _ => {}
            }
            j += 1;
        }
        bys.push(By {
            who,
            level,
            control,
        });
        i = j;
    }
    Rule {
        n,
        what: what.join(" "),
        bys,
        raw: raw.to_string(),
    }
}

/// A who in words, with the identities this server uses named.
pub(super) fn who_words(who: &str) -> String {
    let unq = |v: &str| v.trim_matches('"').to_string();
    match who {
        "*" => "everyone".into(),
        "anonymous" => "anyone not logged in".into(),
        "users" => "anyone logged in".into(),
        "self" => "the entry itself".into(),
        w => {
            if let Some((kind, v)) = w.split_once('=') {
                let v = unq(v);
                let named = if v == "gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth" {
                    "root over the local socket".to_string()
                } else if let Some(rest) = v.strip_prefix("gidNumber=") {
                    match rest
                        .split_once("+uidNumber=")
                        .and_then(|(_, u)| u.split_once(','))
                    {
                        Some((uid, _)) => format!("Unix user {uid} over the local socket"),
                        None => v.clone(),
                    }
                } else {
                    v.clone()
                };
                match kind {
                    "dn" | "dn.exact" | "dn.base" => named,
                    "dn.subtree" | "dn.sub" => format!("anyone under {named}"),
                    "dn.one" | "dn.onelevel" => format!("anyone directly under {named}"),
                    "dn.children" => format!("anyone below {named}"),
                    "dn.regex" => format!("any identity matching {named}"),
                    k if k.starts_with("group") => format!("members of {named}"),
                    "dnattr" => format!("those the entry's {named} names"),
                    "peername.ip" | "peername" => format!("clients from {named}"),
                    "ssf" | "tls_ssf" | "sasl_ssf" | "transport_ssf" => {
                        format!("connections of strength {named} or more")
                    }
                    _ => w.to_string(),
                }
            } else {
                w.to_string()
            }
        }
    }
}

pub(super) fn what_words(what: &str) -> String {
    if what == "*" || what.is_empty() {
        return "every entry and attribute".into();
    }
    what.split_whitespace()
        .map(|p| match p.split_once('=') {
            Some(("attrs", a)) => format!("the attributes {a}"),
            Some(("filter", f)) => format!("entries matching {f}"),
            Some((k, v)) if k.starts_with("dn") => format!(
                "{} {}",
                match k {
                    "dn.subtree" | "dn.sub" => "the subtree of",
                    "dn.one" | "dn.onelevel" => "the children of",
                    "dn.children" => "everything below",
                    _ => "the entry",
                },
                v.trim_matches('"')
            ),
            _ => p.to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn control_words(c: &str) -> &'static str {
    match c {
        "break" => "go on to the next rule",
        "continue" => "go on to the next by",
        _ => "stop",
    }
}

/// Databases with their rules, in cn=config order.
pub(super) fn databases(t: &AdminTree) -> Vec<(String, Option<String>, Vec<Rule>)> {
    let mut out = vec![];
    for e in &t.entries {
        let dn = e.dn();
        if !(dn.starts_with("olcDatabase=")
            && dn.ends_with(",cn=config")
            && dn.matches(',').count() == 1)
        {
            continue;
        }
        let name = dn
            .trim_start_matches("olcDatabase=")
            .trim_end_matches(",cn=config")
            .to_string();
        let suffix = e.first("olcSuffix");
        let rules = e.values("olcAccess").iter().map(|r| parse(r)).collect();
        out.push((name, suffix, rules));
    }
    out
}

#[component]
pub(super) fn ConfigAclTile() -> Element {
    let cfg = use_resource(api::admin_config);
    let tree: Option<AdminTree> = match &*cfg.read() {
        Some(Ok(t)) if !t.entries.is_empty() => Some(t.clone()),
        _ => None,
    };
    let dbs = tree.as_ref().map(databases).unwrap_or_default();
    let summary = if dbs.is_empty() {
        "The access rules (olcAccess) of every database, spelled out clause by clause - read live from cn=config.".to_string()
    } else {
        let parts: Vec<String> = dbs
            .iter()
            .map(|(n, _, r)| format!("{n} {}", r.len()))
            .collect();
        format!(
            "Access rules per database, read live: {}.",
            parts.join(", ")
        )
    };

    rsx! {
        Tile { title: "ACL", to: Route::ConfigTopic { topic: "acl".into() }, summary, wide: true,
            p { class: "text-sm leading-relaxed text-base-content/80",
                "The access control lists - olcAccess values - of every database, as the server has them now, each clause in words. slapd tries a database's rules from the top: the first whose to matches the entry and attribute is used, and in it the first by that matches the requester gives the level. "
                Link { class: "link link-primary", to: Route::SecurityTopic { topic: "authorisation".into() }, "Authorisation, on Security: how slapd walks the rules, with a diagram" }
                "."
            }
            if tree.is_none() {
                p { class: "mt-2 text-sm text-warning",
                    "cn=config could not be read through the admin connection, so the rules cannot be shown."
                }
            }
            div { class: "mt-3 gap-x-6 lg:columns-3 [&_h4]:break-after-avoid",
                for (name , suffix , rules) in dbs {
                    div { key: "{name}", class: "mb-4",
                        h4 { class: H4,
                            "olcDatabase={name}"
                            if let Some(s) = suffix.clone() {
                                span { class: "font-normal text-base-content/60", " - {s}" }
                            }
                        }
                        if rules.is_empty() {
                            p { class: if name.ends_with("frontend") { "text-xs text-base-content/60" } else { "text-xs text-warning" },
                                if name.ends_with("frontend") {
                                    "No rules: none are added to every database's."
                                } else {
                                    "No rules: the built-in default applies - anyone may read everything, only the root identity may write."
                                }
                            }
                        }
                        for rule in rules {
                            div { key: "{rule.raw}", class: "mt-2 break-inside-avoid rounded-box border border-base-content/10 p-2",
                                div { class: "text-sm",
                                    span { class: "font-mono font-semibold", "{{{rule.n}}} " }
                                    span { class: "font-medium", "{what_words(&rule.what)}" }
                                }
                                table { class: "table table-xs mt-1 text-xs",
                                    tbody {
                                        for (k , b) in rule.bys.iter().enumerate() {
                                            tr { key: "{k}",
                                                td { class: "align-top", "{who_words(&b.who)}" }
                                                td { class: "align-top font-mono font-medium",
                                                    if b.level.is_empty() { "-" } else { "{b.level}" }
                                                }
                                                td { class: "align-top text-base-content/60", "then {control_words(&b.control)}" }
                                            }
                                        }
                                        if rule.bys.last().is_none_or(|b| b.who != "*") {
                                            tr {
                                                td { class: "align-top text-base-content/60", "anyone else" }
                                                td { class: "align-top font-mono text-base-content/60", "none" }
                                                td { class: "align-top text-base-content/60", "(the unwritten by * none)" }
                                            }
                                        }
                                    }
                                }
                                div { class: "mt-1 rounded bg-base-200 px-2 py-1 font-mono text-xs break-all text-base-content/70", "{rule.raw}" }
                            }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "Levels, least to most, each including the ones before: none, disclose, auth, compare, search, read, write, manage. The root identity of a database (olcRootDN) is not in its list: it passes every rule."
            }
            WhereToFind { topic: "olcaccess" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_rule() {
        let r = parse("{1}to attrs=userPassword by self write by anonymous auth by * none");
        assert_eq!(r.n, "1");
        assert_eq!(r.what, "attrs=userPassword");
        assert_eq!(r.bys.len(), 3);
        assert_eq!(r.bys[1].who, "anonymous");
        assert_eq!(r.bys[1].level, "auth");
        let r = parse("{0}to * by dn.exact=\"cn=admin,dc=x\" write by * break");
        assert_eq!(r.bys[0].who, "dn.exact=\"cn=admin,dc=x\"");
        assert_eq!(r.bys[1].control, "break");
        assert_eq!(r.bys[1].level, "");
    }
}
