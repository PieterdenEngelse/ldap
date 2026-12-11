//! Talking to the directory server.

use anyhow::{Context, Result};
use std::collections::{BTreeMap, HashMap};

use ldap3::{Ldap, LdapConnAsync, LdapConnSettings, Scope, SearchEntry};

/// Connect the way the app is configured to (plain, StartTLS or ldaps) and
/// start the connection's driver.
async fn connect(url: &str, settings: LdapConnSettings) -> Result<Ldap> {
    let (conn, ldap) = LdapConnAsync::with_settings(settings, url)
        .await
        .with_context(|| format!("connecting to {url}"))?;
    ldap3::drive!(conn);
    Ok(ldap)
}

/// The root DSE's values for some attributes, anonymous like every read here.
async fn root_dse_attrs(ldap: &mut Ldap, attrs: &[&str]) -> Result<HashMap<String, Vec<String>>> {
    let (entries, _) = ldap
        .search("", Scope::Base, "(objectClass=*)", attrs.to_vec())
        .await?
        .success()
        .context("reading the root DSE")?;
    Ok(entries
        .into_iter()
        .next()
        .map(|e| SearchEntry::construct(e).attrs)
        .unwrap_or_default())
}

/// The subschema entry the root DSE names, read for the given attributes.
async fn subschema_attrs(ldap: &mut Ldap, attrs: &[&str]) -> Result<HashMap<String, Vec<String>>> {
    let subschema = root_dse_attrs(ldap, &["subschemaSubentry"])
        .await?
        .remove("subschemaSubentry")
        .and_then(|v| v.into_iter().next())
        .unwrap_or_else(|| "cn=Subschema".into());
    let (entries, _) = ldap
        .search(
            &subschema,
            Scope::Base,
            "(objectClass=subschema)",
            attrs.to_vec(),
        )
        .await?
        .success()
        .with_context(|| format!("reading {subschema}"))?;
    Ok(entries
        .into_iter()
        .next()
        .map(|e| SearchEntry::construct(e).attrs)
        .unwrap_or_default())
}

/// The root DSE's naming contexts - an anonymous read every slapd allows,
/// so it is the cheapest proof the server is there and answering.
pub async fn naming_contexts(url: &str, settings: LdapConnSettings) -> Result<Vec<String>> {
    let mut ldap = connect(url, settings).await?;
    let mut root = root_dse_attrs(&mut ldap, &["namingContexts"]).await?;
    let _ = ldap.unbind().await;
    Ok(root.remove("namingContexts").unwrap_or_default())
}

/// What the server says it can do beyond plain LDAP, each list as OIDs.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct RootDse {
    pub controls: Vec<String>,
    pub extensions: Vec<String>,
    pub features: Vec<String>,
}

/// The root DSE's supportedControl, supportedExtension and supportedFeatures.
/// They change when an overlay is added or a certificate configured, so they
/// are read every time rather than written down.
pub async fn root_dse(url: &str, settings: LdapConnSettings) -> Result<RootDse> {
    let mut ldap = connect(url, settings).await?;
    let mut root = root_dse_attrs(
        &mut ldap,
        &[
            "supportedControl",
            "supportedExtension",
            "supportedFeatures",
        ],
    )
    .await?;
    let _ = ldap.unbind().await;
    let mut take = |k: &str| root.remove(k).unwrap_or_default();
    Ok(RootDse {
        controls: take("supportedControl"),
        extensions: take("supportedExtension"),
        features: take("supportedFeatures"),
    })
}

/// One object class as the server's subschema entry defines it.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ObjectClass {
    pub oid: String,
    /// First NAME; `aliases` holds the rest (`olcDGConfig` for
    /// `olcDynGroupConfig`), so a class with two names is counted once.
    pub name: String,
    pub aliases: Vec<String>,
    pub desc: Option<String>,
    /// STRUCTURAL, AUXILIARY or ABSTRACT. RFC 4512 makes STRUCTURAL the
    /// default when none is given.
    pub kind: String,
    pub sup: Vec<String>,
    pub must: Vec<String>,
    pub may: Vec<String>,
    pub obsolete: bool,
    /// The definition exactly as the server sent it, for the Schema page's
    /// raw view - the parsed fields above are a reading of this, not a
    /// substitute for it.
    pub raw: String,
}

/// Every object class the server has loaded, read from the subschema entry
/// the root DSE names - anonymous, like the root DSE itself. Sorted by name.
pub async fn object_classes(url: &str, settings: LdapConnSettings) -> Result<Vec<ObjectClass>> {
    let mut ldap = connect(url, settings).await?;
    let mut sub = subschema_attrs(&mut ldap, &["objectClasses"]).await?;
    let _ = ldap.unbind().await;
    let mut out: Vec<ObjectClass> = sub
        .remove("objectClasses")
        .unwrap_or_default()
        .iter()
        .filter_map(|d| parse_object_class(d))
        .collect();
    out.sort_by_key(|c| c.name.to_lowercase());
    Ok(out)
}

/// Counts over the server's attribute types, matching rules and syntaxes,
/// for the Attributes explainer. Read live: loading a schema file changes
/// every one of them.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SchemaStats {
    pub attribute_types: usize,
    /// USAGE value -> number of attribute types; userApplications when the
    /// definition names none, as RFC 4512 says.
    pub usage: BTreeMap<String, usize>,
    pub matching_rules: usize,
    /// EQUALITY, ORDERING and SUBSTR, in that order.
    pub matching: Vec<MatchingKind>,
    /// Attribute types whose own EQUALITY is caseExactMatch.
    pub case_exact: usize,
    /// Syntaxes the server defines (ldapSyntaxes).
    pub syntaxes_known: usize,
    /// Distinct syntaxes attribute types name themselves.
    pub syntaxes_used: usize,
    /// The most used syntaxes, most used first.
    pub top_syntaxes: Vec<SyntaxUse>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct MatchingKind {
    pub kind: String,
    /// Attribute types that name a rule of this kind themselves (not via SUP).
    pub types: usize,
    pub most_used: Option<String>,
    pub most_used_types: usize,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SyntaxUse {
    pub oid: String,
    pub desc: Option<String>,
    pub types: usize,
}

pub async fn schema_stats(url: &str, settings: LdapConnSettings) -> Result<SchemaStats> {
    let mut ldap = connect(url, settings).await?;
    let mut sub = subschema_attrs(
        &mut ldap,
        &["attributeTypes", "matchingRules", "ldapSyntaxes"],
    )
    .await?;
    let _ = ldap.unbind().await;
    let mut take = |k: &str| sub.remove(k).unwrap_or_default();
    let (ats, rules, syntaxes) = (
        take("attributeTypes"),
        take("matchingRules"),
        take("ldapSyntaxes"),
    );
    Ok(compute_stats(&ats, rules.len(), &syntaxes))
}

/// The counting, apart from the reading, so it can be tested on fixed text.
pub fn compute_stats(ats: &[String], matching_rules: usize, syntaxes: &[String]) -> SchemaStats {
    let fields: Vec<HashMap<String, String>> = ats.iter().map(|d| keyword_values(d)).collect();
    let mut usage = BTreeMap::new();
    for f in &fields {
        let u = f
            .get("USAGE")
            .cloned()
            .unwrap_or_else(|| "userApplications".into());
        *usage.entry(u).or_insert(0) += 1;
    }
    let matching = ["EQUALITY", "ORDERING", "SUBSTR"]
        .iter()
        .map(|k| {
            let mut by_rule: HashMap<&str, usize> = HashMap::new();
            for f in &fields {
                if let Some(r) = f.get(*k) {
                    *by_rule.entry(r.as_str()).or_insert(0) += 1;
                }
            }
            let best = by_rule
                .iter()
                .max_by_key(|(r, n)| (**n, std::cmp::Reverse(*r)));
            MatchingKind {
                kind: k.to_string(),
                types: by_rule.values().sum(),
                most_used: best.map(|(r, _)| r.to_string()),
                most_used_types: best.map(|(_, n)| *n).unwrap_or(0),
            }
        })
        .collect();
    let case_exact = fields
        .iter()
        .filter(|f| f.get("EQUALITY").map(String::as_str) == Some("caseExactMatch"))
        .count();
    let desc_of: HashMap<String, Option<String>> = syntaxes
        .iter()
        .map(|d| {
            let f = keyword_values(d);
            (
                f.get("OID").cloned().unwrap_or_default(),
                f.get("DESC").cloned(),
            )
        })
        .collect();
    let mut by_syntax: HashMap<String, usize> = HashMap::new();
    for f in &fields {
        if let Some(s) = f.get("SYNTAX") {
            // 1.3.6.1.4.1.1466.115.121.1.15{256}: the braces are a length hint.
            let oid = s.split('{').next().unwrap_or(s).to_string();
            *by_syntax.entry(oid).or_insert(0) += 1;
        }
    }
    let mut top: Vec<SyntaxUse> = by_syntax
        .iter()
        .map(|(oid, n)| SyntaxUse {
            oid: oid.clone(),
            desc: desc_of.get(oid).cloned().flatten(),
            types: *n,
        })
        .collect();
    top.sort_by(|a, b| b.types.cmp(&a.types).then(a.oid.cmp(&b.oid)));
    let syntaxes_used = top.len();
    top.truncate(8);
    SchemaStats {
        attribute_types: ats.len(),
        usage,
        matching_rules,
        matching,
        case_exact,
        syntaxes_known: syntaxes.len(),
        syntaxes_used,
        top_syntaxes: top,
    }
}

/// The single-valued keywords of a schema definition: its OID under "OID",
/// and DESC, EQUALITY, ORDERING, SUBSTR, SYNTAX and USAGE with their values.
fn keyword_values(def: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut it = tokenize(def).into_iter().peekable();
    if it.next() != Some(Tok::Open) {
        return out;
    }
    if let Some(Tok::Word(oid)) = it.next() {
        out.insert("OID".into(), oid);
    }
    while let Some(t) = it.next() {
        if let Tok::Word(k) = t {
            if matches!(
                k.as_str(),
                "DESC" | "EQUALITY" | "ORDERING" | "SUBSTR" | "SYNTAX" | "USAGE"
            ) {
                if let Some(Tok::Word(v) | Tok::Quoted(v)) = it.next() {
                    out.insert(k, v);
                }
            }
        }
    }
    out
}

/// Parse one RFC 4512 ObjectClassDescription. None for anything that does
/// not even start with "( oid", which the server never sends.
pub fn parse_object_class(def: &str) -> Option<ObjectClass> {
    let toks = tokenize(def);
    let mut it = toks.into_iter().peekable();
    if it.next()? != Tok::Open {
        return None;
    }
    let Tok::Word(oid) = it.next()? else {
        return None;
    };
    let mut c = ObjectClass {
        oid,
        name: String::new(),
        aliases: vec![],
        desc: None,
        kind: "STRUCTURAL".into(),
        sup: vec![],
        must: vec![],
        may: vec![],
        obsolete: false,
        raw: def.trim().to_string(),
    };
    // One value or a parenthesised list; `$` separates oids in a list.
    fn list(it: &mut std::iter::Peekable<std::vec::IntoIter<Tok>>) -> Vec<String> {
        match it.next() {
            Some(Tok::Open) => {
                let mut v = vec![];
                for t in it.by_ref() {
                    match t {
                        Tok::Close => break,
                        Tok::Word(w) | Tok::Quoted(w) if w != "$" => v.push(w),
                        _ => {}
                    }
                }
                v
            }
            Some(Tok::Word(w) | Tok::Quoted(w)) => vec![w],
            _ => vec![],
        }
    }
    while let Some(t) = it.next() {
        let Tok::Word(k) = t else { continue };
        match k.as_str() {
            "NAME" => {
                let mut names = list(&mut it).into_iter();
                c.name = names.next().unwrap_or_default();
                c.aliases = names.collect();
            }
            "DESC" => c.desc = list(&mut it).into_iter().next(),
            "OBSOLETE" => c.obsolete = true,
            "SUP" => c.sup = list(&mut it),
            "MUST" => c.must = list(&mut it),
            "MAY" => c.may = list(&mut it),
            "STRUCTURAL" | "AUXILIARY" | "ABSTRACT" => c.kind = k,
            // Extensions (X-ORIGIN and the like) take a value; skip it.
            x if x.starts_with("X-") => {
                list(&mut it);
            }
            _ => {}
        }
    }
    if c.name.is_empty() {
        c.name = c.oid.clone();
    }
    Some(c)
}

#[derive(Debug, PartialEq)]
enum Tok {
    Open,
    Close,
    Word(String),
    Quoted(String),
}

fn tokenize(s: &str) -> Vec<Tok> {
    let mut out = vec![];
    let mut chars = s.chars().peekable();
    while let Some(&ch) = chars.peek() {
        match ch {
            '(' => {
                chars.next();
                out.push(Tok::Open);
            }
            ')' => {
                chars.next();
                out.push(Tok::Close);
            }
            '\'' => {
                chars.next();
                let q: String = chars.by_ref().take_while(|&c| c != '\'').collect();
                out.push(Tok::Quoted(q));
            }
            c if c.is_whitespace() => {
                chars.next();
            }
            _ => {
                let mut w = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_whitespace() || c == '(' || c == ')' || c == '\'' {
                        break;
                    }
                    w.push(c);
                    chars.next();
                }
                out.push(Tok::Word(w));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lists_aliases_and_kind() {
        let c = parse_object_class(
            "( 1.3.6.1.4.1.4203.1.12.2.4.0.4 NAME ( 'olcDynGroupConfig' 'olcDGConfig' ) \
             DESC 'Dynamic Group configuration' SUP olcOverlayConfig STRUCTURAL \
             MAY ( olcDGAttrPair $ olcDGFoo ) X-ORIGIN 'test' )",
        )
        .unwrap();
        assert_eq!(c.name, "olcDynGroupConfig");
        assert_eq!(c.aliases, vec!["olcDGConfig"]);
        assert_eq!(c.desc.as_deref(), Some("Dynamic Group configuration"));
        assert_eq!(c.sup, vec!["olcOverlayConfig"]);
        assert_eq!(c.kind, "STRUCTURAL");
        assert_eq!(c.may, vec!["olcDGAttrPair", "olcDGFoo"]);
        assert!(c.must.is_empty());
    }

    #[test]
    fn parses_person() {
        let c = parse_object_class(
            "( 2.5.6.6 NAME 'person' DESC 'RFC2256: a person' SUP top STRUCTURAL \
             MUST ( sn $ cn ) MAY ( userPassword $ telephoneNumber ) )",
        )
        .unwrap();
        assert_eq!(c.must, vec!["sn", "cn"]);
        assert_eq!(c.may.len(), 2);
    }

    #[test]
    fn stats_count_kinds_usage_and_syntax() {
        let ats = [
            "( 2.5.4.3 NAME 'cn' SUP name )",
            "( 2.5.4.41 NAME 'name' EQUALITY caseIgnoreMatch SUBSTR caseIgnoreSubstringsMatch \
             SYNTAX 1.3.6.1.4.1.1466.115.121.1.15{32768} )",
            "( 1.3.6.1.1.1.1.0 NAME 'uidNumber' EQUALITY integerMatch ORDERING integerOrderingMatch \
             SYNTAX 1.3.6.1.4.1.1466.115.121.1.27 SINGLE-VALUE )",
            "( 2.5.18.1 NAME 'createTimestamp' EQUALITY generalizedTimeMatch \
             SYNTAX 1.3.6.1.4.1.1466.115.121.1.24 USAGE directoryOperation )",
            "( 9.9 NAME 'x' EQUALITY caseExactMatch SYNTAX 1.3.6.1.4.1.1466.115.121.1.15 )",
        ]
        .map(String::from);
        let syn = ["( 1.3.6.1.4.1.1466.115.121.1.15 DESC 'Directory String' )".to_string()];
        let s = compute_stats(&ats, 38, &syn);
        assert_eq!(s.attribute_types, 5);
        assert_eq!(s.usage["userApplications"], 4);
        assert_eq!(s.usage["directoryOperation"], 1);
        assert_eq!(s.matching[0].types, 4);
        assert_eq!(s.matching[1].types, 1);
        assert_eq!(
            s.matching[2].most_used.as_deref(),
            Some("caseIgnoreSubstringsMatch")
        );
        assert_eq!(s.case_exact, 1);
        assert_eq!(s.syntaxes_used, 3);
        assert_eq!(s.top_syntaxes[0].types, 2);
        assert_eq!(s.top_syntaxes[0].desc.as_deref(), Some("Directory String"));
    }

    #[test]
    fn kind_defaults_to_structural() {
        let c = parse_object_class("( 1.2.3 NAME 'x' MUST cn )").unwrap();
        assert_eq!(c.kind, "STRUCTURAL");
        assert_eq!(c.must, vec!["cn"]);
    }
}
