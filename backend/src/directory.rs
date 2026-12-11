//! Talking to the directory server.

use anyhow::{Context, Result};
use ldap3::{LdapConnAsync, Scope, SearchEntry};

/// The root DSE's naming contexts - an anonymous read every slapd allows,
/// so it is the cheapest proof the server is there and answering.
pub async fn naming_contexts(url: &str) -> Result<Vec<String>> {
    let (conn, mut ldap) = LdapConnAsync::new(url)
        .await
        .with_context(|| format!("connecting to {url}"))?;
    ldap3::drive!(conn);
    let (entries, _) = ldap
        .search("", Scope::Base, "(objectClass=*)", vec!["namingContexts"])
        .await?
        .success()
        .context("reading the root DSE")?;
    let _ = ldap.unbind().await;
    Ok(entries
        .into_iter()
        .flat_map(|e| {
            SearchEntry::construct(e)
                .attrs
                .remove("namingContexts")
                .unwrap_or_default()
        })
        .collect())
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
pub async fn object_classes(url: &str) -> Result<Vec<ObjectClass>> {
    let (conn, mut ldap) = LdapConnAsync::new(url)
        .await
        .with_context(|| format!("connecting to {url}"))?;
    ldap3::drive!(conn);
    let (root, _) = ldap
        .search(
            "",
            Scope::Base,
            "(objectClass=*)",
            vec!["subschemaSubentry"],
        )
        .await?
        .success()
        .context("reading the root DSE")?;
    let subschema = root
        .into_iter()
        .find_map(|e| {
            SearchEntry::construct(e)
                .attrs
                .remove("subschemaSubentry")
                .and_then(|v| v.into_iter().next())
        })
        .unwrap_or_else(|| "cn=Subschema".into());
    let (entries, _) = ldap
        .search(
            &subschema,
            Scope::Base,
            "(objectClass=subschema)",
            vec!["objectClasses"],
        )
        .await?
        .success()
        .with_context(|| format!("reading {subschema}"))?;
    let _ = ldap.unbind().await;
    let mut out: Vec<ObjectClass> = entries
        .into_iter()
        .flat_map(|e| {
            SearchEntry::construct(e)
                .attrs
                .remove("objectClasses")
                .unwrap_or_default()
        })
        .filter_map(|d| parse_object_class(&d))
        .collect();
    out.sort_by_key(|c| c.name.to_lowercase());
    Ok(out)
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
    fn kind_defaults_to_structural() {
        let c = parse_object_class("( 1.2.3 NAME 'x' MUST cn )").unwrap();
        assert_eq!(c.kind, "STRUCTURAL");
        assert_eq!(c.must, vec!["cn"]);
    }
}
