//! Concept: representing directory data in text format.
use crate::api::{self, SchemaStats};
use crate::app::Route;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

const PRE_CLASS: &str =
    "mt-2 overflow-x-auto rounded bg-base-200 p-2 font-mono text-xs leading-snug";

const CONTENT_EXAMPLE: &str = "dn: uid=jdoe,ou=people,dc=example,dc=com
objectClass: inetOrgPerson
uid: jdoe
cn: John Doe
sn: Doe
mail: jdoe@example.com";

const CHANGE_EXAMPLE: &str = "dn: uid=jdoe,ou=people,dc=example,dc=com
changetype: modify
replace: mail
mail: john.doe@example.com
-
add: telephoneNumber
telephoneNumber: +31 20 123 4567
-";

// Every user in a CSV of uid,given name,surname becomes one content record.
const GENERATE_EXAMPLE: &str = "ldapsearch -x -LLL -b dc=example,dc=com '(uid=jdoe)' > jdoe.ldif

while IFS=, read uid given sn; do
  echo \"dn: uid=$uid,ou=people,dc=example,dc=com\"
  echo \"objectClass: inetOrgPerson\"
  echo \"uid: $uid\"
  echo \"cn: $given $sn\"
  echo \"sn: $sn\"
  echo
done < users.csv > users.ldif

ldapadd -x -D cn=admin,dc=example,dc=com -W -f users.ldif";

const CHANGETYPES: [(&str, &str); 4] = [
    ("add", "Creates the entry; attributes follow as in a content record."),
    ("delete", "Removes the entry; nothing follows."),
    (
        "modify",
        "Changes attributes, one add:, delete: or replace: block per attribute, each ended by a line holding only -.",
    ),
    (
        "modrdn / moddn",
        "Renames or moves the entry: newrdn:, deleteoldrdn: 0 or 1, and optionally newsuperior:.",
    ),
];

const RULES: [&str; 5] = [
    "version: 1 may open the file.",
    "A long line is continued by starting the next line with one space, not by ending it with \\ as in a Linux shell; the space is dropped when the lines are joined.",
    "attr:: value means the value is base64 - needed for binary, non-ASCII or leading-space values.",
    "attr:< file:///path takes the value from a file or URL.",
    "control: lines before changetype: attach LDAP controls to a change.",
];

#[component]
pub fn TextFormat() -> Element {
    rsx! {
        h1 { class: "mb-4 text-2xl font-semibold", "Representing directory data in text format" }
        // Side by side, one row, wrapping only on a narrow screen.
        div { class: "flex flex-wrap items-stretch gap-4",
            div { class: "card max-w-xl bg-base-100 shadow",
                div { class: "card-body",
                    div { class: "flex items-center gap-2",
                        Link { class: "card-title link link-primary", to: Route::TextFormatTopic { topic: "ldif".into() }, "LDAP Data Interchange Format (LDIF)" }
                        InfoButton {
                            title: "LDAP Data Interchange Format (LDIF)",
                            wide: true,
                            // Three columns across the whole window, so the modal fits unscrolled.
                            div { class: "grid gap-x-8 lg:grid-cols-3",
                                div {
                                p { class: "text-sm leading-relaxed text-base-content/80",
                                    "A plain-text format for directory entries and for changes to them. Each entry is a "
                                    InfoButton {
                                        title: "dn",
                                        body: describe("dn"),
                                        label: "dn".to_string(),
                                        p { class: INFO_PARA_CLASS,
                                            a {
                                                class: "link link-primary",
                                                href: "https://www.rfc-editor.org/info/rfc4514",
                                                target: "_blank",
                                                rel: "noopener noreferrer",
                                                "RFC 4514: how a distinguished name is written as text"
                                            }
                                        }
                                    }
                                    ": line followed by one attribute: value line per value, with a blank line between entries. "
                                    ManLink { name: "ldapadd" }
                                    ", "
                                    ManLink { name: "ldapmodify" }
                                    " and "
                                    ManLink { name: "slapcat" }
                                    " read or write it."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Comments in the file start with #: a line beginning with # is ignored."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "dn" }
                                    " is the distinguished name: the entry's full, unique name in the directory, read from the entry itself up to the top of the tree, e.g. uid=jdoe,ou=people,dc=example,dc=com."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "rdn" }
                                    " is the relative distinguished name: the first, leftmost part of the dn, here uid=jdoe. It names the entry among its siblings, so it must be unique under the same parent; the rest of the dn, ou=people,dc=example,dc=com, is the parent's dn. Renaming an entry (modrdn) changes its rdn."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "dc" }
                                    " is a domain component: one label of a DNS domain name. dc=example,dc=com is example.com, and is typically the top of the tree that every other entry sits under."
                                }

                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "objectClass" }
                                    " says what kind of entry this is, and so which attributes it must have and which it may have. An entry can list several; inetOrgPerson builds on person, which is why it needs cn and sn."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "sn" }
                                    " is the surname, the family name. The person object class, and so inetOrgPerson, requires it together with cn, the common name."
                                }
                                }
                                div {
                                h4 { class: "text-sm font-semibold", "What a file can hold" }
                                p { class: INFO_PARA_CLASS,
                                    "One of two kinds of record, never both in the same file:"
                                }
                                div { class: "mt-2 grid gap-4",
                                    div {
                                        p { class: "text-sm leading-relaxed text-base-content/80",
                                            span { class: "font-medium text-red-orange", "Content records" }
                                            " say what an entry is. "
                                            ManLink { name: "slapcat" }
                                            " writes them, "
                                            ManLink { name: "ldapadd" }
                                            " reads them."
                                        }
                                        pre { class: PRE_CLASS, "{CONTENT_EXAMPLE}" }
                                    }
                                    div {
                                        p { class: "text-sm leading-relaxed text-base-content/80",
                                            span { class: "font-medium text-red-orange", "Change records" }
                                            " say what to do to an entry. "
                                            ManLink { name: "ldapmodify" }
                                            " reads them. Each has a "
                                            ManLink { name: "ldif", label: "changetype" }
                                            ": line."
                                        }
                                        pre { class: PRE_CLASS, "{CHANGE_EXAMPLE}" }
                                    }
                                }
                                table { class: "table table-sm mt-2 text-sm",
                                    tbody {
                                        for (name , meaning) in CHANGETYPES {
                                            tr { key: "{name}",
                                                td { class: "align-top whitespace-nowrap font-mono font-medium", "{name}" }
                                                td { class: "align-top text-base-content/80", "{meaning}" }
                                            }
                                        }
                                    }
                                }

                                }
                                div {
                                h4 { class: "text-sm font-semibold", "Generating entries" }
                                p { class: INFO_PARA_CLASS,
                                    "Entries do not have to be typed by hand; LDIF can be generated. "
                                    ManLink { name: "ldapsearch" }
                                    " -LLL writes the entries it finds as LDIF, from a running server. "
                                    ManLink { name: "slapcat" }
                                    " writes the whole database. For many new entries, a script prints one record per row of a list, such as a CSV export, and "
                                    ManLink { name: "ldapadd" }
                                    " loads the result:"
                                }
                                pre { class: PRE_CLASS, "{GENERATE_EXAMPLE}" }
                                h4 { class: "mt-4 text-sm font-semibold", "In either kind" }
                                ul { class: "mt-1 list-inside list-disc text-sm leading-relaxed text-base-content/80",
                                    for rule in RULES {
                                        li { key: "{rule}", "{rule}" }
                                    }
                                }
                                }
                            }
                        }
                    }
                    a {
                        class: "link link-primary",
                        href: "https://www.rfc-editor.org/info/rfc2849/",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "RFC 2849"
                    }
                }
            }
            RdnTile {}
            AttributesTile {}
            OidTile {}
        }
    }
}

const RDN_EXAMPLES: &str = "uid=jdoe                  one attribute, the usual case
cn=John Doe+uid=jdoe      multi-valued: two attributes joined by +
cn=Doe\\, John             a comma inside a value is escaped with \\
ou=people                 the parent's rdn, one level up";

const SAME_NAME_EXAMPLE: &str = "cn=John Doe+uid=jdoe,ou=people,dc=example,dc=com
cn=John Doe+uid=jdoe2,ou=people,dc=example,dc=com";

const ESCAPE_EXAMPLES: &str = "cn=Doe\\, John        a comma would end the rdn
cn=R&D\\+QA           a + would join a second attribute
cn=\\#1 fan           a leading # would mean hex
cn=\\ padded\\         leading and trailing space
ou=sales/emea         / needs no escape
cn=Doe\\2C John        \\2C is the hex form of the comma";

const NORMALIZE_EXAMPLE: &str = "CN=John  Doe,OU=People,DC=Example,DC=com
cn=john doe,ou=people,dc=example,dc=com
                               the same entry

commonName=Doe\\, John+uid=jdoe
uid=jdoe+cn=Doe\\2C John
                               the same rdn";

const RDN_RENAME: &str = "dn: uid=jdoe,ou=people,dc=example,dc=com
changetype: modrdn
newrdn: uid=john.doe
deleteoldrdn: 1
newsuperior: ou=staff,dc=example,dc=com";

const ATTRIBUTE_EXAMPLE: &str = "cn: John Doe
sn: Doe
mail: jdoe@example.com
mail: john.doe@example.com
telephoneNumber: +31 20 123 4567";

/// A filter that uses each kind of matching rule. The counts beside them
/// are read live from the server (/api/schema-stats).
const MATCHING_FILTERS: [(&str, &str); 3] = [
    ("EQUALITY", "(cn=John Doe)"),
    ("ORDERING", "(uidNumber>=1000)"),
    ("SUBSTR", "(cn=Jo*)"),
];

/// An example value per syntax OID, for whichever syntaxes the server's
/// live counts put on top. A syntax not listed here shows its OID only.
const SYNTAX_EXAMPLES: [(&str, &str); 12] = [
    ("1.3.6.1.4.1.1466.115.121.1.15", "John Doe"),
    ("1.3.6.1.4.1.1466.115.121.1.27", "1000"),
    ("1.3.6.1.4.1.1466.115.121.1.7", "TRUE"),
    ("1.3.6.1.4.1.1466.115.121.1.12", "cn=admins,ou=groups,..."),
    ("1.3.6.1.4.1.1466.115.121.1.26", "jdoe@example.com"),
    ("1.3.6.1.4.1.1466.115.121.1.24", "20261211093000Z"),
    ("1.3.6.1.4.1.1466.115.121.1.40", "raw bytes"),
    ("1.3.6.1.4.1.1466.115.121.1.38", "2.5.4.3 or cn"),
    ("1.3.6.1.4.1.1466.115.121.1.50", "+31 20 123 4567"),
    ("1.3.6.1.4.1.1466.115.121.1.44", "printable text"),
    ("1.3.6.1.4.1.1466.115.121.1.36", "12345"),
    ("1.3.6.1.4.1.1466.115.121.1.5", "raw bytes"),
];

fn syntax_example(oid: &str) -> &'static str {
    SYNTAX_EXAMPLES
        .iter()
        .find(|(o, _)| *o == oid)
        .map(|(_, e)| *e)
        .unwrap_or("")
}

/// A live count, or an ellipsis while it is loading or could not be read
/// (the modal then says why at the top).
fn num(n: Option<usize>) -> String {
    n.map(|n| n.to_string()).unwrap_or_else(|| "…".into())
}

/// RFC 4512 §4.1.2 USAGE values. Examples are from this server's schema.
const ATTRIBUTE_USAGES: [(&str, &str); 4] = [
    (
        "userApplications",
        "User attributes, the default: the data itself, such as cn and mail.",
    ),
    (
        "directoryOperation",
        "Operational: kept by the server about each entry, such as createTimestamp, modifiersName and entryUUID.",
    ),
    (
        "distributedOperation",
        "Operational: shared between directory servers (DSAs), such as ref, a referral to another server.",
    ),
    (
        "dSAOperation",
        "Operational: specific to one server, such as namingContexts and supportedControl in the root DSE, and contextCSN for replication.",
    ),
];

/// The attributes tile: the name: value pairs an entry is made of.
#[component]
fn AttributesTile() -> Element {
    // Every count in this modal is read live: loading a schema file on the
    // server changes them, and a written-down number would not follow.
    let stats = use_resource(api::schema_stats);
    let (st, err): (Option<SchemaStats>, Option<String>) = match &*stats.read() {
        None => (None, None),
        Some(Err(e)) => (None, Some(e.clone())),
        Some(Ok(r)) => match &r.stats {
            Some(s) => (Some(s.clone()), None),
            None => (
                None,
                Some(format!(
                    "{}: {}",
                    r.url.clone().unwrap_or_default(),
                    r.error.clone().unwrap_or_default()
                )),
            ),
        },
    };
    let usage = |u: &str| st.as_ref().and_then(|s| s.usage.get(u).copied());
    let n_types = st.as_ref().and_then(|s| s.attribute_types);
    let n_user = usage("userApplications");
    let n_oper = n_types.zip(n_user).map(|(t, u)| t - u);
    let n_known = st.as_ref().and_then(|s| s.syntaxes_known);
    let n_used = st.as_ref().and_then(|s| s.syntaxes_used);
    let n_case_exact = st.as_ref().and_then(|s| s.case_exact);
    let n_rules = st.as_ref().and_then(|s| s.matching_rules);
    let top_syntaxes = st
        .as_ref()
        .map(|s| s.top_syntaxes.clone())
        .unwrap_or_default();
    let kinds: Vec<(&str, &str, Option<usize>, String)> = MATCHING_FILTERS
        .iter()
        .map(|(kind, filter)| {
            let k = st
                .as_ref()
                .and_then(|s| s.matching.iter().find(|m| m.kind.as_deref() == Some(*kind)));
            (
                *kind,
                *filter,
                k.and_then(|k| k.types),
                k.and_then(|k| k.most_used.clone()).unwrap_or_default(),
            )
        })
        .collect();
    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    Link { class: "card-title link link-primary", to: Route::TextFormatTopic { topic: "attributes".into() }, "Attributes" }
                    InfoButton { title: "Attributes", wide: true,
                        if let Some(e) = err {
                            p { class: "mb-2 text-sm text-error", "The counts below could not be read from the server: {e}" }
                        }
                        div { class: "grid gap-x-8 lg:grid-cols-6",
                            div {
                                h4 { class: "text-sm font-semibold", "What they are" }
                                p { class: INFO_PARA_CLASS,
                                    "An entry is nothing but its attributes. Each has a name, the attribute type, and one or more values. In LDIF every value is one line, name: value, so an attribute with three values is three lines with the same name:"
                                }
                                pre { class: PRE_CLASS, "{ATTRIBUTE_EXAMPLE}" }
                                p { class: INFO_PARA_CLASS,
                                    "The values of one attribute have no order and must differ from each other; mail: jdoe@example.com twice is one value."
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Where the rules come from" }
                                p { class: INFO_PARA_CLASS,
                                    "Which attributes an entry must and may have is set by its "
                                    span { class: "font-medium text-red-orange", "objectClass" }
                                    " values: inetOrgPerson needs cn and sn and allows mail, uid, telephoneNumber and many more. An attribute no class allows is refused."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "What a value may look like is set by the attribute type in the schema: its syntax (text, number, time, binary), its matching rules (whether case counts when comparing and searching), and whether it is SINGLE-VALUE, as uidNumber is."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "A type can build on another with SUP: cn, sn and ou are all subtypes of name, so a search for name finds them all."
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Kinds and forms" }
                                p { class: INFO_PARA_CLASS,
                                    "Operational attributes are kept by the server itself (see How many kinds), and a search returns them only when asked for, by name or with +."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "An option after a semicolon makes a variant of an attribute: cn;lang-nl holds the Dutch name, userCertificate;binary the certificate as raw bytes."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "name:: value means the value is base64, for binary data such as jpegPhoto or for text that is not plain ASCII."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4512#section-2.5",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4512 §2.5: attribute descriptions, types and values"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "How many kinds" }
                                p { class: INFO_PARA_CLASS,
                                    "There is no single number; it depends on what is counted. The standard sorting is by the USAGE field each attribute type has in the schema (RFC 4512 §4.1.2): one kind of user attribute and three kinds of operational attribute."
                                    }
                                    p { class: INFO_PARA_CLASS,
                                        "Kinds, not types, on purpose: in LDAP an attribute type is the definition of one attribute, such as cn or mail - this server's schema holds {num(n_types)} of them right now. These four are groups of those types, so calling them types too would make \"how many types\" mean two different things."
                                }
                                table { class: "table table-sm mt-2 text-sm",
                                    tbody {
                                        for (u , meaning) in ATTRIBUTE_USAGES {
                                            tr { key: "{u}",
                                                td { class: "align-top whitespace-nowrap",
                                                    div { class: "font-mono font-medium", "{u}" }
                                                    div { class: "text-xs tabular-nums text-base-content/70",
                                                        // A usage no loaded type has yet is 0, not unknown.
                                                        {match (st.is_some(), usage(u).unwrap_or(0)) {
                                                            (false, _) => num(None),
                                                            (true, 1) => "1 type".to_string(),
                                                            (true, n) => format!("{n} types"),
                                                        }}
                                                    }
                                                }
                                                td { class: "align-top text-base-content/80", "{meaning}" }
                                            }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Two other counts get confused with this one. Syntaxes are the formats a value can have - Directory String, Integer, Boolean, Generalized Time and so on; RFC 4517 defines about thirty; this server lists {num(n_known)} in ldapSyntaxes, and its attribute types name {num(n_used)}. And the number of attribute types itself has no fixed limit: it is whatever the loaded schema files define, so it grows with every file loaded later - {num(n_types)} on this server right now, {num(n_user)} user and {num(n_oper)} operational. Loading nis, for example, adds Unix account attributes such as homeDirectory and loginShell."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4512#section-4.1.2",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4512 §4.1.2: attribute type definitions and USAGE"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Syntax" }
                                p { class: INFO_PARA_CLASS,
                                    "An attribute type's syntax says what its values must look like: text, a number, a dn, a time. The server refuses a value that does not fit with invalidAttributeSyntax, so telephoneNumber: call me or createTimestamp: yesterday never gets in."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "A syntax is named by an OID; the server lists the ones it knows in ldapSyntaxes on cn=Subschema, each with a description. The most used on this server, by number of attribute types:"
                                }
                                table { class: "table table-sm mt-2 text-sm",
                                    tbody {
                                        for s in top_syntaxes {
                                            tr { key: "{s.oid.clone().unwrap_or_default()}",
                                                td { class: "align-top",
                                                    div { class: "font-medium",
                                                        {s.desc.clone().or(s.oid.clone()).unwrap_or_default()}
                                                    }
                                                    div { class: "break-all font-mono text-xs text-base-content/70",
                                                        {syntax_example(s.oid.as_deref().unwrap_or(""))}
                                                    }
                                                }
                                                td { class: "align-top text-right tabular-nums", {num(s.types)} }
                                            }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Syntax is the format, not the comparison: that is the matching rule. Both are needed - an Integer with integerOrderingMatch sorts 9 before 10, a Directory String with caseIgnoreMatch finds Doe when you search for doe."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "A number in braces after the OID, as in Directory String{{64}}, is a suggested maximum length, not a hard limit. A subtype without a syntax of its own takes its SUP's: cn has none and uses name's. Syntaxes marked X-NOT-HUMAN-READABLE, such as Certificate and JPEG, hold raw bytes, which LDIF writes as base64 with ::."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4517#section-3.3",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4517 §3.3: the standard syntaxes"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Matching rules" }
                                p { class: INFO_PARA_CLASS,
                                    "A matching rule says how two values of an attribute compare. An attribute type names up to three, one for each kind of comparison a search filter can make. On this server, the number of attribute types that name each kind themselves, and the rule most of them use:"
                                }
                                table { class: "table table-sm mt-2 text-sm",
                                    tbody {
                                        for (kind , filter , n , common) in kinds {
                                                                                        tr { key: "{kind}",
                                                td { class: "align-top",
                                                    div { class: "font-medium", "{kind}" }
                                                    div { class: "font-mono text-xs text-base-content/70", "{filter}" }
                                                }
                                                td { class: "align-top text-right tabular-nums", {num(n)} }
                                                td { class: "align-top break-all font-mono text-xs text-base-content/80", "{common}" }
                                            }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "EQUALITY does more than searching: it decides whether two values of one attribute are duplicates, and whether an rdn is already taken - that is the normalization in the RDN modal. caseIgnoreMatch makes Doe and DOE equal; the {num(n_case_exact)} attribute types on this server with caseExactMatch keep them apart."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "A subtype without rules of its own takes its SUP's: cn has none and uses name's caseIgnoreMatch. And a filter needing a rule the attribute lacks matches nothing rather than failing: name has no ORDERING, so (cn>=M) finds no entry at all."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "This server lists the {num(n_rules)} rules it knows in matchingRules on cn=Subschema, and in matchingRuleUse which attributes each can be applied to. A search can pick a rule itself: (cn:caseExactMatch:=John Doe) compares case-exact even though cn ignores case."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4517#section-4",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4517 §4: the standard matching rules"
                                    }
                                }
                            }
                        }
                    }
                }
                p { class: "text-sm text-base-content/80",
                    "What an entry is made of: name: value pairs such as cn: John Doe, each name holding one or more values."
                }
            }
        }
    }
}

const OID_ARCS: [(&str, &str); 5] = [
    ("cn", "2.5.4.3"),
    ("person", "2.5.6.6"),
    ("top", "2.5.6.0"),
    ("inetOrgPerson", "2.16.840.1.113730.3.2.2"),
    (
        "Directory String (a syntax)",
        "1.3.6.1.4.1.1466.115.121.1.15",
    ),
];

const OID_USE: &str = "2.5.4.3=John Doe,ou=people,dc=example,dc=com
(2.5.4.3=John Doe)";

/// Schema files OpenLDAP ships, what they are for, and a class each one
/// defines. Whether a file is loaded is read live: its class is in the
/// server's schema or it is not.
const SHIPPED_SCHEMAS: [(&str, &str, &str); 13] = [
    (
        "core",
        "the X.500 basics: person, organizationalUnit, ...",
        "alias",
    ),
    (
        "cosine",
        "the COSINE pilot: uid, mail, domain",
        "pilotPerson",
    ),
    ("inetorgperson", "the usual person entry", "inetOrgPerson"),
    (
        "nis",
        "Unix accounts and groups (posixAccount 1.3.6.1.1.1.2.0)",
        "posixAccount",
    ),
    ("dyngroup", "groups defined by a search", "groupOfURLs"),
    ("misc", "mail routing", "inetLocalMailRecipient"),
    ("namedobject", "an entry that is only a name", "namedObject"),
    ("openldap", "OpenLDAP's example person", "OpenLDAPperson"),
    (
        "duaconf",
        "client configuration profiles",
        "DUAConfigProfile",
    ),
    ("java", "Java objects", "javaContainer"),
    ("corba", "CORBA objects", "corbaContainer"),
    ("pmi", "X.509 privilege management", "pmiUser"),
    ("msuser", "Active Directory style users", "mstop"),
];

/// One dictionary entry: name, OID, and where it comes from when missing.
type Known = (&'static str, &'static str, &'static str);

/// What LDAP and OpenLDAP can offer, by OID - a dictionary, not this
/// server's list. Each entry is marked live against its own root DSE
/// attribute; the note says where a missing one comes from. An OID the server
/// lists that is not here is shown too, as a bare number.
const KNOWN_CONTROLS: [Known; 22] = [
    ("Paged results", "1.2.840.113556.1.4.319", ""),
    (
        "Server-side sort",
        "1.2.840.113556.1.4.473",
        "sssvlv overlay",
    ),
    (
        "Virtual list view",
        "2.16.840.1.113730.3.4.9",
        "sssvlv overlay",
    ),
    ("Proxied authorization", "2.16.840.1.113730.3.4.18", ""),
    (
        "Authorization identity",
        "2.16.840.1.113730.3.4.16",
        "returned on bind",
    ),
    (
        "Sync (replication)",
        "1.3.6.1.4.1.4203.1.9.1.1",
        "syncprov overlay",
    ),
    (
        "Password policy",
        "1.3.6.1.4.1.42.2.27.8.5.1",
        "ppolicy overlay",
    ),
    (
        "Password expired",
        "2.16.840.1.113730.3.4.4",
        "ppolicy overlay",
    ),
    (
        "Password expiring",
        "2.16.840.1.113730.3.4.5",
        "ppolicy overlay",
    ),
    ("Account usability", "1.3.6.1.4.1.42.2.27.9.5.8", ""),
    (
        "ManageDsaIT",
        "2.16.840.1.113730.3.4.2",
        "treat referrals as entries",
    ),
    ("Subentries", "1.3.6.1.4.1.4203.1.10.1", ""),
    ("Assertion", "1.3.6.1.1.12", "act only if a filter matches"),
    ("Pre-read", "1.3.6.1.1.13.1", "entry before the change"),
    ("Post-read", "1.3.6.1.1.13.2", "entry after the change"),
    (
        "Matched values",
        "1.2.826.0.1.3344810.2.3",
        "return only matching values",
    ),
    ("Don't use copy", "1.3.6.1.1.22", "no replica answers"),
    ("Relax rules", "1.3.6.1.4.1.4203.666.5.12", "experimental"),
    ("No-op", "1.3.6.1.4.1.4203.666.5.2", "experimental"),
    ("Dereference", "1.3.6.1.4.1.4203.666.5.16", "deref overlay"),
    (
        "Persistent search",
        "2.16.840.1.113730.3.4.3",
        "other servers; OpenLDAP uses sync",
    ),
    ("Tree delete", "1.2.840.113556.1.4.805", "Active Directory"),
];
const KNOWN_EXTENSIONS: [Known; 9] = [
    ("Password modify", "1.3.6.1.4.1.4203.1.11.1", "ldappasswd"),
    ("Who am I", "1.3.6.1.4.1.4203.1.11.3", "ldapwhoami"),
    ("Cancel", "1.3.6.1.1.8", ""),
    ("Start transaction", "1.3.6.1.1.21.1", ""),
    ("End transaction", "1.3.6.1.1.21.3", ""),
    (
        "StartTLS",
        "1.3.6.1.4.1.1466.20037",
        "needs a TLS certificate",
    ),
    (
        "Refresh",
        "1.3.6.1.4.1.1466.101.119.1",
        "dds overlay, dynamic entries",
    ),
    (
        "Verify credentials",
        "1.3.6.1.4.1.4203.666.6.5",
        "vc overlay",
    ),
    ("Turn", "1.3.6.1.1.19", "other servers"),
];
const KNOWN_FEATURES: [Known; 6] = [
    (
        "All operational attributes (+)",
        "1.3.6.1.4.1.4203.1.5.1",
        "RFC 3673",
    ),
    (
        "Object classes in attribute lists (@)",
        "1.3.6.1.4.1.4203.1.5.2",
        "RFC 4529",
    ),
    (
        "True and false filters (&) (|)",
        "1.3.6.1.4.1.4203.1.5.3",
        "RFC 4526",
    ),
    ("Language tag options", "1.3.6.1.4.1.4203.1.5.4", "RFC 3866"),
    (
        "Language range options",
        "1.3.6.1.4.1.4203.1.5.5",
        "RFC 3866",
    ),
    ("Modify-increment", "1.3.6.1.1.14", "RFC 4525"),
];
/// The three lists, in the order the root DSE attributes are named.
const KNOWN_DSE: [(&str, &[Known]); 3] = [
    ("Controls - supportedControl", &KNOWN_CONTROLS),
    (
        "Extended operations - supportedExtension",
        &KNOWN_EXTENSIONS,
    ),
    ("Features - supportedFeatures", &KNOWN_FEATURES),
];

const SCHEMA_FILE_EXAMPLE: &str = "dn: cn=nis,cn=schema,cn=config
objectClass: olcSchemaConfig
cn: nis
olcAttributeTypes: ( 1.3.6.1.1.1.1.0
  NAME 'uidNumber' ... )
olcObjectClasses: ( 1.3.6.1.1.1.2.0
  NAME 'posixAccount' ... )";

const SCHEMA_LOAD_EXAMPLE: &str = "sudo ldapadd -Y EXTERNAL \\
  -H ldapi:/// \\
  -f schema/nis.ldif";

/// A schema file's name that opens its own modal: what the file
/// defines, what it builds on, the RFC it comes from, and the file itself.
#[component]
fn SchemaLink(name: &'static str) -> Element {
    let (what, rfc, rfc_title) = match name {
        "core" => (
            "The base every OpenLDAP server loads first. It defines the X.500 building blocks the rest of the tree stands on: the classes top, person, organizationalPerson, organizationalUnit, organization, country, locality, groupOfNames and dcObject, and the attributes they use - cn, sn, ou, o, c, l, dc, member, description, telephoneNumber, userPassword. It needs nothing else loaded.",
            "https://www.rfc-editor.org/rfc/rfc4519",
            "RFC 4519: the standard user attributes and classes",
        ),
        "cosine" => (
            "The COSINE and Internet X.500 pilot schema, from the early-1990s European directory pilot. It adds what core lacks for people and hosts on a network: uid, mail, the domain class and its associatedDomain, host, roomNumber, homePhone, mobile, manager and secretary. It builds on core, so core must be loaded first.",
            "https://www.rfc-editor.org/rfc/rfc4524",
            "RFC 4524: the COSINE LDAP/X.500 schema",
        ),
        "inetorgperson" => (
            "One class, inetOrgPerson, the usual class for a person in an organisation's directory. It extends organizationalPerson (from core) with the attributes a staff directory needs - mail and uid (from cosine), givenName, displayName, employeeNumber, employeeType, departmentNumber, jpegPhoto, preferredLanguage, userCertificate. It needs core and cosine loaded first.",
            "https://www.rfc-editor.org/rfc/rfc2798",
            "RFC 2798: the inetOrgPerson object class",
        ),
        "nis" => (
            "The Network Information Service schema: Unix accounts, groups and hosts kept in the directory instead of /etc/passwd and /etc/group - posixAccount (uidNumber, gidNumber, homeDirectory, loginShell), shadowAccount, posixGroup, plus ipHost, ipService, nisNetgroup and the other NIS maps. Load it when machines should log users in from LDAP (via SSSD or nslcd). It needs core and cosine first.",
            "https://www.rfc-editor.org/rfc/rfc2307",
            "RFC 2307: using LDAP as a network information service",
        ),
        "dyngroup" => (
            "Netscape's dynamic groups: groupOfURLs, whose members are not listed but found by an LDAP URL search in memberURL - everyone with departmentNumber 42, say - so the group stays current by itself. Its members are expanded by the dynlist overlay. Marked experimental by OpenLDAP.",
            "https://www.openldap.org/software/man.cgi?query=slapo-dynlist",
            "OpenLDAP manual page: slapo-dynlist",
        ),
        "misc" => (
            "Assorted mail-routing items from two expired drafts: inetLocalMailRecipient (mailLocalAddress, mailHost, mailRoutingAddress), which lets a mail server such as Sendmail or Postfix look up where to deliver, and nisMailAlias for mail aliases kept in the directory.",
            "https://datatracker.ietf.org/doc/draft-lachman-laser-ldap-mail-routing/",
            "draft-lachman-laser-ldap-mail-routing",
        ),
        "namedobject" => (
            "The namedObject class: an entry that is nothing but a name, with cn and optionally a uniqueIdentifier - useful as a plain container or placeholder where no other structural class fits. It needs core and cosine first.",
            "",
            "",
        ),
        "openldap" => (
            "The OpenLDAP Project's own example classes - OpenLDAPperson, OpenLDAPorg, OpenLDAPou, OpenLDAPdisplayableObject - as used for its own directory. An example to learn from, rarely loaded elsewhere. It needs core, cosine and inetorgperson first.",
            "",
            "",
        ),
        "duaconf" => (
            "DUAConfigProfile: a client configuration profile stored in the directory, so LDAP clients such as Solaris or nss_ldap read their settings - servers, search bases, timeouts - from one central entry. From a draft that was never finished; OpenLDAP warns it is not recommended for production.",
            "https://datatracker.ietf.org/doc/draft-joslin-config-schema/",
            "draft-joslin-config-schema",
        ),
        "java" => (
            "How to store Java objects in a directory: serialized objects, marshalled objects and JNDI references (javaContainer, javaObject, javaSerializedObject, javaNamingReference). Used by Java applications that keep objects in LDAP through JNDI. It needs core first.",
            "https://www.rfc-editor.org/rfc/rfc2713",
            "RFC 2713: Java objects in LDAP",
        ),
        "corba" => (
            "How to store CORBA object references in a directory (corbaContainer, corbaObject, corbaObjectReference), so distributed CORBA applications can find each other. Rarely used today. It needs core first.",
            "https://www.rfc-editor.org/rfc/rfc2714",
            "RFC 2714: CORBA object references in LDAP",
        ),
        "pmi" => (
            "X.509 Privilege Management Infrastructure: attribute certificates that grant a user privileges or roles, and the authorities that issue them (pmiUser, pmiAA, pmiSOA, pmiDelegationPath, privilegePolicy). Its OIDs come from an expired draft.",
            "https://datatracker.ietf.org/doc/draft-ietf-pkix-ldap-schema/",
            "draft-ietf-pkix-ldap-schema",
        ),
        "msuser" => (
            "Active Directory's user, group and computer classes with some 960 of its attribute types - sAMAccountName, objectGUID, memberOf and the like - gathered from Windows Server. OpenLDAP ships it for information, for working with data copied from or written for Active Directory.",
            "",
            "",
        ),
        _ => ("", "", ""),
    };
    rsx! {
        InfoButton { title: "{name} schema", label: name.to_string(), wide: true,
            div { class: "max-w-3xl",
            p { class: "text-sm leading-relaxed text-base-content/80", "{what}" }
            if !rfc.is_empty() {
                p { class: INFO_PARA_CLASS,
                    a {
                        class: "link link-primary",
                        href: "{rfc}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "{rfc_title}"
                    }
                }
            }
            p { class: if rfc.is_empty() { INFO_PARA_CLASS } else { "mt-1 text-sm" },
                a {
                    class: "link link-primary",
                    href: "https://git.openldap.org/openldap/openldap/-/blob/master/servers/slapd/schema/{name}.ldif",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "{name}.ldif: the file as OpenLDAP ships it"
                }
            }
            }
            WhereToFind { topic: "schema" }
        }
    }
}

/// A root DSE term that opens its own modal saying what it is.
#[component]
fn DseLink(name: &'static str) -> Element {
    let (what, more, href, link) = match name {
        "root DSE" => (
            "The root DSA-specific entry: an entry with an empty dn, \"\", that sits above every tree the server holds and describes the server itself rather than any data. A client reads it first, with a base search on the empty dn, to find out what it is talking to - which trees the server holds (namingContexts), which LDAP versions, SASL mechanisms, controls, extended operations and features it supports, and where its schema is (subschemaSubentry).",
            "Its attributes are operational, so a search returns them only when asked for by name or with +. Most servers let anyone read it, before logging in; this one does too - the app's status light reads it anonymously:",
            "https://www.rfc-editor.org/rfc/rfc4512#section-5.1",
            "RFC 4512 §5.1: the root DSE and its attributes",
        ),
        "supportedControl" => (
            "The root DSE attribute listing the OID of every control the server understands. A control is attached to an ordinary request - a search, a modify - and changes how that request runs: page the results (paged results), sort them on the server, act on behalf of another user (proxied authorization), or keep a replica in step (sync).",
            "A client that sends a control the server does not list either has it ignored or, if the control is marked critical, gets the request refused with unavailableCriticalExtension - so clients check this list first.",
            "https://www.rfc-editor.org/rfc/rfc4511#section-4.1.11",
            "RFC 4511 §4.1.11: controls",
        ),
        "supportedExtension" => (
            "The root DSE attribute listing the OID of every extended operation the server supports. An extended operation is not a change to an existing request but a whole new kind of request, named by its OID: Who am I, Password modify, StartTLS, transactions, Cancel.",
            "A request for an OID not on the list is answered with protocolError. ldapwhoami and ldappasswd are clients for two of them; StartTLS appears only once the server has a TLS certificate.",
            "https://www.rfc-editor.org/rfc/rfc4511#section-4.12",
            "RFC 4511 §4.12: extended operations",
        ),
        "supportedFeatures" => (
            "The root DSE attribute listing the OID of every optional protocol feature the server implements - smaller than a control or an operation: details of how existing requests behave. Examples: all operational attributes with + (RFC 3673), object classes in an attribute list with @inetOrgPerson (RFC 4529), absolute true and false filters (&) and (|) (RFC 4526), and the modify-increment operation (RFC 4525).",
            "A client checks it before relying on one of those, since a server without the feature reads such a request differently or refuses it.",
            "https://www.rfc-editor.org/rfc/rfc4512#section-5.1",
            "RFC 4512 §5.1: the root DSE and its attributes",
        ),
        _ => ("", "", "", ""),
    };
    rsx! {
        InfoButton { title: "{name}", label: name.to_string(), wide: true,
            div { class: "max-w-3xl",
                p { class: "text-sm leading-relaxed text-base-content/80", "{what}" }
                p { class: INFO_PARA_CLASS, "{more}" }
                if name == "root DSE" {
                    pre { class: PRE_CLASS, "{ROOT_DSE_READ}" }
                }
                p { class: INFO_PARA_CLASS,
                    a {
                        class: "link link-primary",
                        href: "{href}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "{link}"
                    }
                }
            }
            WhereToFind { topic: "dse" }
        }
    }
}

const ROOT_DSE_READ: &str = "ldapsearch -x -H ldap://127.0.0.1 -s base -b \"\" +";

/// What a control or extended operation is, by OID: a description and a
/// reference (RFC, draft or manual page). Empty for anything else.
fn oid_info(oid: &str) -> (&'static str, &'static str, &'static str) {
    match oid {
        "1.2.840.113556.1.4.319" => ("Returns a search's results in pages of a size the client chooses, with a cookie for asking the next page. A client can walk a result of any size this way without the server's size limit cutting it off. ldapsearch -E pr=100 uses it.", "https://www.rfc-editor.org/rfc/rfc2696", "RFC 2696"),
        "1.2.840.113556.1.4.473" => ("Asks the server to sort a search's results on one or more attributes before returning them, using each attribute's ORDERING matching rule. In OpenLDAP it comes with the sssvlv overlay. ldapsearch -E sss=sn uses it.", "https://www.openldap.org/software/man.cgi?query=slapo-sssvlv", "OpenLDAP manual page: slapo-sssvlv"),
        "2.16.840.1.113730.3.4.9" => ("Returns one window of a sorted result - entries 200 to 220, or those around Smith - so an address book can scroll a huge list without fetching it all. It needs server-side sort in the same request, and in OpenLDAP the sssvlv overlay.", "https://datatracker.ietf.org/doc/draft-ietf-ldapext-ldapv3-vlv/", "draft-ietf-ldapext-ldapv3-vlv"),
        "2.16.840.1.113730.3.4.18" => ("Runs one request as another identity. An application binds once as itself and acts for each user with that user's access rights; the server first checks that the application may do so (authzTo and authzFrom).", "https://www.rfc-editor.org/rfc/rfc4370", "RFC 4370"),
        "2.16.840.1.113730.3.4.16" => ("Sent with a bind, asks the server to return in the bind response the identity the client is now authorized as - the answer Who am I gives, without a second request.", "https://www.rfc-editor.org/rfc/rfc3829", "RFC 3829"),
        "1.3.6.1.4.1.4203.1.9.1.1" => ("LDAP Content Synchronization: a search that returns what changed since a cookie and can then stay open, streaming every later change. It is the basis of OpenLDAP replication (syncrepl); the server side is the syncprov overlay.", "https://www.rfc-editor.org/rfc/rfc4533", "RFC 4533"),
        "1.3.6.1.4.1.42.2.27.8.5.1" => ("Attached to a bind or a password change, it returns the account's password policy state: expired, expiring in so many seconds, grace logins left, locked, or why a new password was refused (too short, in history). The ppolicy overlay enforces the policy.", "https://datatracker.ietf.org/doc/draft-behera-ldap-password-policy/", "draft-behera-ldap-password-policy"),
        "2.16.840.1.113730.3.4.4" => ("The older Netscape-style response saying the password has expired and must be changed now. The ppolicy overlay can send it for clients that know only this one.", "https://datatracker.ietf.org/doc/draft-vchu-ldap-pwd-policy/", "draft-vchu-ldap-pwd-policy"),
        "2.16.840.1.113730.3.4.5" => ("The older Netscape-style response giving the number of seconds left before the password expires.", "https://datatracker.ietf.org/doc/draft-vchu-ldap-pwd-policy/", "draft-vchu-ldap-pwd-policy"),
        "1.3.6.1.4.1.42.2.27.9.5.8" => ("Sun's Account Usability control: in a search, asks whether each returned account could bind right now and, if not, why - locked, expired, grace logins left - without trying a password. OpenLDAP's ppolicy overlay supports it.", "https://www.openldap.org/software/man.cgi?query=slapo-ppolicy", "OpenLDAP manual page: slapo-ppolicy"),
        "2.16.840.1.113730.3.4.2" => ("Makes the server treat referral entries as ordinary entries instead of sending the client elsewhere, so a referral itself can be read, changed or deleted. ldapsearch -M uses it.", "https://www.rfc-editor.org/rfc/rfc3296", "RFC 3296"),
        "1.3.6.1.4.1.4203.1.10.1" => ("Makes a search return subentries - administrative entries, such as those defining collective attributes or an access control area, that a normal search does not show.", "https://www.rfc-editor.org/rfc/rfc3672", "RFC 3672"),
        "1.3.6.1.1.12" => ("Attaches a filter to a request: the server carries it out only if the target entry matches the filter, and otherwise answers assertionFailed. It lets a client say change this only if it is still what I read - optimistic locking.", "https://www.rfc-editor.org/rfc/rfc4528", "RFC 4528"),
        "1.3.6.1.1.13.1" => ("Returns chosen attributes of the entry as they were just before a modify, rename or delete, in the same response as the change.", "https://www.rfc-editor.org/rfc/rfc4527", "RFC 4527"),
        "1.3.6.1.1.13.2" => ("Returns chosen attributes of the entry as they are just after an add, modify or rename - such as the entryUUID and timestamps the server set - in the same response.", "https://www.rfc-editor.org/rfc/rfc4527", "RFC 4527"),
        "1.2.826.0.1.3344810.2.3" => ("Returns only the values of an attribute that match a filter - only the mail values ending in @example.com, say - instead of every value of the attribute.", "https://www.rfc-editor.org/rfc/rfc3876", "RFC 3876"),
        "1.3.6.1.1.22" => ("Asks that the request be answered from the original data, not from a replica or cached copy that may be out of date.", "https://www.rfc-editor.org/rfc/rfc6171", "RFC 6171"),
        "1.3.6.1.4.1.4203.666.5.12" => ("Lets an administrator break some schema and system rules in one update - set operational attributes such as createTimestamp, or change an entry's structural class - for example to restore an exact copy. Its OID is still on OpenLDAP's experimental arc.", "https://datatracker.ietf.org/doc/draft-zeilenga-ldap-relax/", "draft-zeilenga-ldap-relax"),
        "1.3.6.1.4.1.4203.666.5.2" => ("Runs an update through every check - access rights, schema - without applying it: a dry run. Its OID is still on OpenLDAP's experimental arc.", "https://datatracker.ietf.org/doc/draft-zeilenga-ldap-noop/", "draft-zeilenga-ldap-noop"),
        "1.3.6.1.4.1.4203.666.5.16" => ("In a search, follows dn-valued attributes such as member or manager and returns chosen attributes of the entries they point at, saving one search per reference. In OpenLDAP it comes with the deref overlay.", "https://www.openldap.org/software/man.cgi?query=slapo-deref", "OpenLDAP manual page: slapo-deref"),
        "2.16.840.1.113730.3.4.3" => ("A search that does not end: after the results, the server keeps sending entries as they change. It comes from Netscape and lives on in 389 Directory Server and others; OpenLDAP does the same with Sync in refresh-and-persist mode.", "https://datatracker.ietf.org/doc/draft-ietf-ldapext-psearch/", "draft-ietf-ldapext-psearch"),
        "1.2.840.113556.1.4.805" => ("Deletes an entry together with everything below it in one request, instead of leaf by leaf. Active Directory and some others have it; with OpenLDAP, ldapdelete -r does the same from the client side.", "https://datatracker.ietf.org/doc/draft-armijo-ldap-treedelete/", "draft-armijo-ldap-treedelete"),
        "1.3.6.1.4.1.4203.1.11.1" => ("Changes a password and lets the server hash it its own way - ARGON2 on this server - and apply its password policy; it can also have the server generate a new password. ldappasswd uses it.", "https://www.rfc-editor.org/rfc/rfc3062", "RFC 3062"),
        "1.3.6.1.4.1.4203.1.11.3" => ("Asks the server which identity the connection is authorized as: dn: followed by the identity, or nothing for anonymous. ldapwhoami uses it, and so does the app's status light.", "https://www.rfc-editor.org/rfc/rfc4532", "RFC 4532"),
        "1.3.6.1.1.8" => ("Cancels a request still in progress, like abandon, but with a reply saying whether it was cancelled.", "https://www.rfc-editor.org/rfc/rfc3909", "RFC 3909"),
        "1.3.6.1.1.21.1" => ("Opens a transaction: updates sent with its identifier are held, then applied together - all or none - when it ends.", "https://www.rfc-editor.org/rfc/rfc5805", "RFC 5805"),
        "1.3.6.1.1.21.3" => ("Ends a transaction, committing all its held updates together or aborting them all.", "https://www.rfc-editor.org/rfc/rfc5805", "RFC 5805"),
        "1.3.6.1.4.1.1466.20037" => ("Turns a plain ldap:// connection into an encrypted one on the same port, 389. It appears only once the server has a TLS certificate; until then everything, passwords included, crosses unencrypted - on this server only over 127.0.0.1 and the local socket.", "https://www.rfc-editor.org/rfc/rfc4513", "RFC 4513"),
        "1.3.6.1.4.1.1466.101.119.1" => ("Keeps a dynamic entry - one with a time to live, entryTtl - alive for another period; an entry nobody refreshes is deleted by the server when it runs out. In OpenLDAP it comes with the dds overlay.", "https://www.rfc-editor.org/rfc/rfc2589", "RFC 2589"),
        "1.3.6.1.4.1.4203.666.6.5" => ("Checks a user's credentials as a bind would, without changing the identity of the connection, so an application can verify a password over its own connection. In OpenLDAP it comes from the vc module in contrib.", "https://git.openldap.org/openldap/openldap/-/tree/master/contrib/slapd-modules/vc", "OpenLDAP contrib: the vc module"),
        "1.3.6.1.1.19" => ("Reverses the roles on a connection, so the server can send requests to the client - for setups where two servers update each other. OpenLDAP does not have it.", "https://www.rfc-editor.org/rfc/rfc4531", "RFC 4531"),
        _ => ("", "", ""),
    }
}

/// A control or extended operation that opens its own modal saying what it is.
#[component]
fn OidLink(name: &'static str, oid: &'static str) -> Element {
    let (what, href, link) = oid_info(oid);
    rsx! {
        InfoButton { title: "{name}", label: name.to_string(),
            p { class: "text-sm leading-relaxed text-base-content/80", "{what}" }
            p { class: "mt-2 break-all font-mono text-xs text-base-content/70", "OID {oid}" }
            p { class: INFO_PARA_CLASS,
                a {
                    class: "link link-primary",
                    href: "{href}",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "{link}"
                }
            }
        }
    }
}

/// The OID tile: the numbers every schema element is really named by.
#[component]
fn OidTile() -> Element {
    // Both read live, so a schema file loaded or an overlay added on the
    // server shows here as soon as it happens.
    let classes = use_resource(api::object_classes);
    let root = use_resource(api::root_dse);
    let loaded: Result<std::collections::HashSet<String>, String> = match &*classes.read() {
        None => Err(String::new()),
        Some(Err(e)) => Err(e.clone()),
        Some(Ok(d)) if d.ldap.as_deref() != Some("ok") => Err(d.error.clone().unwrap_or_default()),
        Some(Ok(d)) => Ok(d
            .classes
            .iter()
            .flat_map(|c| c.name.iter().chain(c.aliases.iter()))
            .map(|n| n.to_lowercase())
            .collect()),
    };
    // Controls, extensions, features: each list checked only against its own
    // root DSE attribute.
    let offered: Result<[Vec<String>; 3], String> = match &*root.read() {
        None => Err(String::new()),
        Some(Err(e)) => Err(e.clone()),
        Some(Ok(r)) => match &r.root_dse {
            Some(d) => Ok([d.controls.clone(), d.extensions.clone(), d.features.clone()]),
            None => Err(r.error.clone().unwrap_or_default()),
        },
    };
    // What the server lists that the dictionary does not know, per list:
    // shown as bare OIDs, never hidden behind a count.
    let unknown: [Vec<String>; 3] = match &offered {
        Ok(o) => std::array::from_fn(|i| {
            o[i].iter()
                .filter(|x| !KNOWN_DSE[i].1.iter().any(|(_, k, _)| k == x))
                .cloned()
                .collect()
        }),
        Err(_) => Default::default(),
    };
    // "…" while loading; the reason once, under the table, when it failed.
    let state = |r: &Result<bool, String>| match r {
        Ok(true) => ("text-success", "loaded"),
        Ok(false) => ("text-base-content/60", "not loaded"),
        Err(_) => ("text-base-content/60", "…"),
    };
    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    Link { class: "card-title link link-primary", to: Route::TextFormatTopic { topic: "oid".into() }, "OID" }
                    InfoButton { title: "Object identifier (OID)", wide: true,
                        // Newspaper columns: content flows down one column and on into the next,
                        // so short sections leave no empty space under them. Tables, examples
                        // and headings are kept whole.
                        div { class: "gap-x-8 lg:columns-6 [&>div+div]:mt-6 [&_h4]:break-after-avoid [&_h5]:break-after-avoid [&_pre]:break-inside-avoid [&_tr]:break-inside-avoid",
                            div {
                                h4 { class: "text-sm font-semibold", "What it is" }
                                p { class: INFO_PARA_CLASS,
                                    "An object identifier is a dotted string of numbers, such as 2.5.4.3, that names one thing worldwide. Each number is a branch in one global tree run by ISO and ITU-T; whoever owns a branch hands out the numbers under it, so no two owners can ever pick the same OID."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "In LDAP every schema element has one: each attribute type, object class, syntax and matching rule, and also each control and extended operation a server supports. The OID is the element's real identity; a name such as cn is a readable alias for it."
                                }
                                table { class: "table table-sm mt-2 text-sm",
                                    tbody {
                                        for (name , oid) in OID_ARCS {
                                            tr { key: "{oid}",
                                                td { class: "align-top font-medium", "{name}" }
                                                td { class: "align-top break-all font-mono text-xs", "{oid}" }
                                            }
                                        }
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Reading one" }
                                p { class: INFO_PARA_CLASS,
                                    "The prefix says who defined it. 2.5 is X.500, the standard LDAP grew out of: 2.5.4 holds its attribute types, 2.5.6 its object classes. 0.9.2342.19200300.100 is the COSINE pilot (uid, mail). 1.3.6.1.4.1 holds the private enterprise numbers IANA gives to organisations: 1.3.6.1.4.1.4203 is OpenLDAP, 1.3.6.1.4.1.1466 the arc LDAP's own RFCs used."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Wherever a name is allowed, the OID is too, and means the same - in a dn, a filter or an LDIF attribute line:"
                                }
                                pre { class: PRE_CLASS, "{OID_USE}" }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Why numbers" }
                                p { class: INFO_PARA_CLASS,
                                    "Names can clash: two vendors may both call an attribute badge. OIDs cannot, so schemas from different sources load side by side, and the server rejects a second definition of an OID it already has."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "To define your own attribute types or object classes you need your own branch. An organisation gets a private enterprise number from IANA free of charge and numbers everything under 1.3.6.1.4.1.<its number>; for a test setup any unused number works, but it must never leave the lab."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4512#section-1.4",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4512 §1.4: how LDAP writes an OID (numericoid)"
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.iana.org/assignments/enterprise-numbers/",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "IANA private enterprise numbers: the register of 1.3.6.1.4.1 branches"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Schema files" }
                                p { class: INFO_PARA_CLASS,
                                    "Each schema file is a set of OIDs the server can load at any time. These are the files OpenLDAP ships, and whether this server has each one loaded right now:"
                                }
                                table { class: "table table-xs mt-2 text-sm",
                                    tbody {
                                        for (file , what , class) in SHIPPED_SCHEMAS {
                                            {
                                                let r = loaded.as_ref().map(|l| l.contains(&class.to_lowercase())).map_err(Clone::clone);
                                                let (cls, word) = state(&r);
                                                rsx! {
                                                    tr { key: "{file}",
                                                        td { class: "align-top",
                                                            SchemaLink { name: file }
                                                            span { class: "text-xs text-base-content/70", " - {what}" }
                                                        }
                                                        td { class: "align-top whitespace-nowrap text-xs {cls}", "{word}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if let Err(e) = &loaded {
                                    if !e.is_empty() { p { class: "mt-1 text-xs text-error", "Could not read the schema: {e}" } }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Schemas from elsewhere, such as Samba's under 1.3.6.1.4.1.7165, load the same way. Until its file is loaded, an entry cannot use its classes. A schema file may also name an arc once and build on it - dyngroup writes NetscapeLDAPobjectClass:33 for 2.16.840.1.113730.3.2.33 - which is what olcObjectIdentifier is for."
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Loading them" }
                                p { class: INFO_PARA_CLASS,
                                    "Each file comes as name.schema, for the old slapd.conf, and name.ldif, for cn=config. The .ldif is one LDIF entry under cn=schema,cn=config holding the definitions:"
                                }
                                pre { class: PRE_CLASS, "{SCHEMA_FILE_EXAMPLE}" }
                                p { class: INFO_PARA_CLASS,
                                    "Loading a file is adding that entry, as the administrator:"
                                }
                                pre { class: PRE_CLASS, "{SCHEMA_LOAD_EXAMPLE}" }
                                p { class: INFO_PARA_CLASS,
                                    "On NixOS, as here, the file is listed in "
                                    span { class: "break-all font-mono text-xs", "services.openldap.settings.children.\"cn=schema\".includes" }
                                    " and the system rebuilt. slapd.d is regenerated at every start, so a schema added by hand with ldapadd is lost on restart."
                                }
                                h4 { class: "mt-4 text-sm font-semibold", "Why some and not others" }
                                p { class: INFO_PARA_CLASS,
                                    "None is loaded by default; each is there because someone listed it. Here that is "
                                    SchemaLink { name: "core" }
                                    ", "
                                    SchemaLink { name: "cosine" }
                                    " and "
                                    SchemaLink { name: "inetorgperson" }
                                    ": the chain a directory of people needs, each built on the one before."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The rest wait until the data needs them - nis for Unix logins, dyngroup for groups defined by a search. A schema is hard to take out once entries use it, so load what the data needs, not everything shipped."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Not every class comes from a file: slapd's own (cn=Subschema, the operational attributes, the olc classes) and those an overlay brings, such as the access log's audit classes, are built in."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.openldap.org/doc/admin26/schema.html",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "OpenLDAP admin guide: schema specification"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Controls and extensions" }
                                p { class: INFO_PARA_CLASS,
                                    "OIDs also name what a server can do beyond plain search and modify. A control is an OID attached to a request that changes how it runs; an extended operation is a whole new request named by its OID. The "
                                    DseLink { name: "root DSE" }
                                    " lists them in "
                                    DseLink { name: "supportedControl" }
                                    " and "
                                    DseLink { name: "supportedExtension" }
                                    ", and its features in "
                                    DseLink { name: "supportedFeatures" }
                                    ". Read from this server right now:"
                                }
                                for (i , (heading , known)) in KNOWN_DSE.iter().enumerate() {
                                    h5 { key: "{heading}", class: "mt-2 text-xs font-semibold text-base-content/80", "{heading}" }
                                    // Tight rows: three tables share one column of a modal that must fit.
                                    table { class: "table table-xs mt-1 text-sm [&_td]:py-0.5",
                                        tbody {
                                            for (name , oid , note) in known.iter() {
                                                {
                                                    let (cls, word) = match &offered {
                                                        Ok(o) if o[i].iter().any(|x| x == oid) => ("text-success", "here"),
                                                        Ok(_) => ("text-base-content/60", "possible"),
                                                        Err(_) => ("text-base-content/60", "…"),
                                                    };
                                                    rsx! {
                                                        tr { key: "{oid}",
                                                            td { class: "align-top",
                                                                if oid_info(oid).0.is_empty() {
                                                                    div { class: "font-medium", "{name}" }
                                                                } else {
                                                                    OidLink { name: *name, oid: *oid }
                                                                }
                                                                if !note.is_empty() {
                                                                    div { class: "text-xs text-base-content/60", "{note}" }
                                                                }
                                                                div { class: "break-all font-mono text-xs leading-tight text-base-content/70", "{oid}" }
                                                            }
                                                            td { class: "align-top whitespace-nowrap text-xs {cls}", "{word}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    for oid in unknown[i].iter() {
                                        p { key: "{oid}", class: "break-all font-mono text-xs text-success", "{oid} - here, not in this list" }
                                    }
                                }
                                if let Err(e) = &offered {
                                    if !e.is_empty() { p { class: "mt-1 text-xs text-error", "Could not read the root DSE: {e}" } }
                                }
                            }
                        }
                    }
                }
                p { class: "text-sm text-base-content/80",
                    "The dotted number, such as 2.5.4.3 for cn, that every attribute type, object class and syntax is really named by."
                }
            }
        }
    }
}

/// The RDN tile: the name an entry has among its siblings.
#[component]
fn RdnTile() -> Element {
    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    Link { class: "card-title link link-primary", to: Route::TextFormatTopic { topic: "rdn".into() }, "Relative distinguished name (RDN)" }
                    InfoButton { title: "Relative distinguished name (RDN)", wide: true,
                        // Three columns, so the modal fits the window unscrolled.
                        div { class: "grid gap-x-8 lg:grid-cols-4",
                            div {
                                h4 { class: "text-sm font-semibold", "What it is" }
                                p { class: INFO_PARA_CLASS,
                                    "An entry's "
                                    span { class: "font-medium text-red-orange", "rdn" }
                                    " is its name among its siblings: the first, leftmost part of its "
                                    span { class: "font-medium text-red-orange", "dn" }
                                    ". In uid=jdoe,ou=people,dc=example,dc=com the rdn is uid=jdoe; the rest, ou=people,dc=example,dc=com, is the dn of its parent. So a dn is the entry's rdn followed by its parent's rdn, and its parent's, up to the top of the tree - like a file name followed by the folders it sits in."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "It must be unique among the entries under the same parent, just as two files in one folder cannot share a name. Two people both called uid=jdoe can exist, but only under different parents, such as ou=people and ou=contractors."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The rdn is not a separate label stuck on the entry: it is one of the entry's own attribute values. An entry named uid=jdoe must have uid: jdoe among its attributes; OpenLDAP refuses an add without it as a naming violation. These are its distinguished values; the server will not let a modify delete them while they name the entry."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Comparison follows the attribute's matching rule, so for uid and cn UID=JDoe and uid=jdoe are the same rdn."
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "How it is written" }
                                p { class: INFO_PARA_CLASS,
                                    "attribute=value. Usually one pair; a multi-valued rdn joins several with +, for when no one attribute is unique on its own."
                                }
                                pre { class: PRE_CLASS, "{RDN_EXAMPLES}" }
                                p { class: INFO_PARA_CLASS,
                                    "That is how + solves two people with the same name in one ou. Both would be cn=John Doe,ou=people, and the second add is refused because the name is taken. Joining each name with an attribute the person has of their own, such as their uid or employee number, gives two different rdns, while cn stays part of the name:"
                                }
                                pre { class: PRE_CLASS, "{SAME_NAME_EXAMPLE}" }
                                p { class: INFO_PARA_CLASS,
                                    "The escape character is the backslash \\, not the slash /. A backslash is needed only where a character would otherwise be read as part of the dn's own syntax: , + \" \\ < > ; anywhere in a value, a # or a space at the start of a value, and a space at its end. Everything else, / - . @ ' ( ) and = included, is written as is. A character can also be written as \\ and two hex digits, and a whole value as # followed by hex, its raw encoded form:"
                                }
                                pre { class: PRE_CLASS, "{ESCAPE_EXAMPLES}"
                                }
                                h4 { class: "mt-4 text-sm font-semibold", "Common rdn attributes" }
                                ul { class: "mt-1 list-inside list-disc text-sm leading-relaxed text-base-content/80",
                                    li { "uid - a user id, for people and accounts" }
                                    li { "cn - common name, for groups, roles and devices" }
                                    li { "ou - organisational unit, for the branches of the tree" }
                                    li { "dc, o, c - domain component, organisation and country, at the top" }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Renaming and moving" }
                                p { class: INFO_PARA_CLASS,
                                    "Changing an rdn renames the entry; LDIF does it with a modrdn change record. newrdn is the new name, deleteoldrdn: 1 removes the old value from the entry (0 keeps it as an ordinary attribute value), and the optional newsuperior moves the entry under another parent in the same step."
                                }
                                pre { class: PRE_CLASS, "{RDN_RENAME}" }
                                p { class: INFO_PARA_CLASS,
                                    "A rename changes the dn of the entry and of everything below it, and any group or reference that stores the old dn now points at nothing, unless the server's referential integrity overlay updates them."
                                }
                                h4 { class: "mt-4 text-sm font-semibold", "Choosing one" }
                                p { class: INFO_PARA_CLASS,
                                    "Name entries after something that does not change. cn=John Doe has to be renamed when the person's name changes, and collides with the next John Doe; uid=jdoe or an employee number stays put."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4512#section-2.3",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4512 §2.3: names of entries, and what an rdn is"
                                    }
                                }
                                p { class: "mt-1 text-sm",
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4514",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4514: how a dn and its rdns are written as text"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "Normalization" }
                                p { class: INFO_PARA_CLASS,
                                    "The server does not compare names as they are typed. Before it checks whether an rdn is taken, or whether two dns name the same entry, it brings both to one normalized form:"
                                }
                                ul { class: "mt-1 list-inside list-disc text-sm leading-relaxed text-base-content/80",
                                    li { "attribute names are case-insensitive, and an alias or OID is the same attribute: CN, cn, commonName and 2.5.4.3 are one;" }
                                    li { "values follow the attribute's equality matching rule: for cn, ou, uid and dc case is ignored, leading and trailing spaces are dropped and runs of spaces count as one;" }
                                    li { "escapes are resolved, so \\, and \\2C are the same comma;" }
                                    li { "the parts of a multi-valued rdn are put in a fixed order, so cn=John Doe+uid=jdoe and uid=jdoe+cn=John Doe are one rdn." }
                                }
                                pre { class: PRE_CLASS, "{NORMALIZE_EXAMPLE}" }
                                p { class: INFO_PARA_CLASS,
                                    "So cn=John Doe and cn=JOHN DOE cannot both exist under one parent: they are the same rdn. An attribute whose matching rule is case-exact is the exception; there case does count."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Normalizing is only for comparing. The entry keeps the dn the way it was written when it was added, and that is the form a search shows."
                                }
                                h4 { class: "mt-4 text-sm font-semibold", "Compared with a relational database" }
                                p { class: INFO_PARA_CLASS,
                                    "An rdn behaves like the second half of a compound unique index on (parent, name): UNIQUE (parent_id, uid) lets two rows share uid jdoe as long as their parent differs, exactly as two entries can both be uid=jdoe under different parents. The dn is then that key followed by every ancestor's key - a full path, not a single id."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "A multi-valued rdn such as cn=John Doe+uid=jdoe is the compound index taken one step further: no one column is unique on its own, so the name is the combination, like UNIQUE (parent_id, cn, uid)."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The difference: in a database the key is usually a surrogate id that never changes, and other rows point at it. In LDAP the name itself is the key, and references store the whole dn, so a rename is like updating a primary key that foreign keys point at - the referential integrity overlay plays the part of ON UPDATE CASCADE."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Normalization is the case-insensitive collation of that index: in MySQL terms, the unique index compares with utf8mb4_general_ci, not a binary collation."
                                }
                            }
                        }
                    }
                }
                p { class: "text-sm text-base-content/80",
                    "The leftmost part of a dn: an entry's own name among its siblings, such as uid=jdoe."
                }
            }
        }
    }
}

/// What each linked name is, said in its own modal. One table, so the same
/// name says the same thing wherever it appears.
fn describe(label: &str) -> &'static str {
    match label {
        "ldapadd" => "A command-line tool that adds new entries to a running LDAP server, reading them from LDIF content records. It is ldapmodify with every record treated as an add.",
        "ldapmodify" => "A command-line tool that applies LDIF change records - add, delete, modify, rename - to entries on a running LDAP server.",
        "slapcat" => "A server-side tool that dumps a whole directory database to LDIF by reading the database files directly, not over LDAP. Used for backups; slapadd loads the result back.",
        "dn" => "The distinguished name: the entry's full, unique name in the directory, read from the entry itself up to the top of the tree, e.g. uid=jdoe,ou=people,dc=example,dc=com. In LDIF it is the first line of every record.",
        "ldapsearch" => "A command-line tool that searches a running LDAP server and prints the entries it finds. With -LLL the output is plain LDIF, ready to edit or load elsewhere.",
        "changetype" =>"The line in an LDIF change record that names the operation: add, delete, modify, or modrdn/moddn. It comes right after the dn: line.",
        _ => "",
    }
}

/// A name that opens its own modal saying what it is, with a link to its
/// OpenLDAP manual page. `label` is the text shown when it differs from the
/// page - a keyword documented on another page, such as changetype on ldif(5).
#[component]
fn ManLink(name: &'static str, #[props(default)] label: Option<&'static str>) -> Element {
    let label = label.unwrap_or(name);
    rsx! {
        InfoButton {
            title: "{label}",
            label: label.to_string(),
            wide: true,
            div { class: "max-w-3xl",
            // The description is a child, not `body`, so it renders through
            // the same path as the links below it.
            p { class: "text-sm leading-relaxed text-base-content/80", "{describe(label)}" }
            // Here and not in describe(): the sentence carries a link, and
            // describe() returns plain text.
            if name == "slapcat" {
                p { class: INFO_PARA_CLASS,
                    "The slap in its name comes from Stand-alone LDAP: "
                    a {
                        class: "link link-primary",
                        href: "https://www.openldap.org/software/man.cgi?query=slapd",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "slapd is the Stand-alone LDAP daemon, the OpenLDAP server itself"
                    }
                    "."
                }
            }
            p { class: INFO_PARA_CLASS,
                a {
                    class: "link link-primary",
                    href: "https://www.openldap.org/software/man.cgi?query={name}",
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "OpenLDAP manual page: {name}"
                }
            }
            }
            WhereToFind {
                topic: match name {
                    "slapcat" => "slapcat",
                    "ldif" => "ldif",
                    _ => "ldap-tools",
                },
            }
        }
    }
}
