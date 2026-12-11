//! Concept: representing directory data in text format.
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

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

const RULES: [&str; 6] = [
    "version: 1 may open the file.",
    "A line starting with # is a comment.",
    "A line starting with one space continues the line before it.",
    "attr:: value means the value is base64 - needed for binary, non-ASCII or leading-space values.",
    "attr:< file:///path takes the value from a file or URL.",
    "control: lines before changetype: attach LDAP controls to a change.",
];

#[component]
pub fn TextFormat() -> Element {
    rsx! {
        h1 { class: "mb-4 text-2xl font-semibold", "Representing directory data in text format" }
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    h2 { class: "card-title", "LDAP Data Interchange Format (LDIF)" }
                    InfoButton {
                        title: "LDAP Data Interchange Format (LDIF)",
                        wide: true,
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
                            span { class: "font-medium text-red-orange", "dn" }
                            " is the distinguished name: the entry's full, unique name in the directory, read from the entry itself up to the top of the tree, e.g. uid=jdoe,ou=people,dc=example,dc=com."
                        }
                        p { class: INFO_PARA_CLASS,
                            span { class: "font-medium text-red-orange", "dc" }
                            " is a domain component: one label of a DNS domain name. dc=example,dc=com is example.com, and is typically the top of the tree that every other entry sits under."
                        }

                        h4 { class: "mt-4 text-sm font-semibold", "What a file can hold" }
                        p { class: INFO_PARA_CLASS,
                            "One of two kinds of record, never both in the same file:"
                        }
                        div { class: "mt-2 grid gap-4 lg:grid-cols-2",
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
                        p { class: INFO_PARA_CLASS,
                            span { class: "font-medium text-red-orange", "objectClass" }
                            " says what kind of entry this is, and so which attributes it must have and which it may have. An entry can list several; inetOrgPerson builds on person, which is why it needs cn and sn."
                        }
                        p { class: INFO_PARA_CLASS,
                            span { class: "font-medium text-red-orange", "sn" }
                            " is the surname, the family name. The person object class, and so inetOrgPerson, requires it together with cn, the common name."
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

                        h4 { class: "mt-4 text-sm font-semibold", "In either kind" }
                        ul { class: "mt-1 list-inside list-disc text-sm leading-relaxed text-base-content/80",
                            for rule in RULES {
                                li { key: "{rule}", "{rule}" }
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
    }
}
