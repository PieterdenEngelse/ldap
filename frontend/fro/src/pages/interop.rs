//! InterOP: how LDAP clients and data work across servers (OpenLDAP,
//! 389 DS, OpenDJ, Active Directory). One tile per part, each linking to
//! its own page. Taken from docs/ldap-interoperability.md; keep the two
//! saying the same thing.
use super::tile::{Tile, PRE};
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;
use dioxus_router::Link;

struct Part {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    /// Paragraphs before the list.
    paras: &'static [&'static str],
    /// Bold lead, rest of the item.
    items: &'static [(&'static str, &'static str)],
    /// Header row, then rows.
    table: &'static [&'static [&'static str]],
    code: &'static str,
    /// After everything else.
    after: &'static str,
}

const PARTS: [Part; 7] = [
    Part {
        slug: "what-it-means",
        title: "What interoperability means",
        summary: "The protocol, filters and LDIF are standard; schema, configuration, access rules, password storage and replication are not.",
        paras: &[
            "Any LDAPv3 client can talk to any LDAPv3 server: the wire protocol, search filters and LDIF are standard. What does not carry over is everything around the protocol: schema, server configuration, access rules, password storage and replication.",
            "So a client that searches and binds works against OpenLDAP, 389 DS, OpenDJ and Active Directory alike, once told which attribute and object class names to use. Moving a whole directory is the hard part: the data moves as LDIF, the configuration is rewritten by hand.",
        ],
        items: &[],
        table: &[
            &["Layer", "Portable?", "Defined by"],
            &["Protocol: bind, search, add, modify, delete", "Yes", "RFC 4511"],
            &["Names (DNs) and search filters", "Yes", "RFC 4514, RFC 4515"],
            &["Data exchange (LDIF)", "Yes, for entries", "RFC 2849"],
            &["Core schema: person, inetOrgPerson, groupOfNames", "Mostly", "RFC 4519, RFC 2798"],
            &["POSIX accounts (posixAccount, posixGroup)", "Mostly; AD differs", "RFC 2307, and rfc2307bis"],
            &["Server configuration", "No", "each server"],
            &["Access control", "No", "each server"],
            &["Password hashes", "Partly", "each server"],
            &["Replication", "No", "each server"],
        ],
        code: "",
        after: "",
    },
    Part {
        slug: "works-everywhere",
        title: "What works everywhere",
        summary: "Simple bind, StartTLS, search, the write operations, the root DSE, paged results and LDIF behave the same on every server.",
        paras: &["A client built on these alone needs no changes per server."],
        items: &[
            ("Simple bind", " with a DN and password, over TLS. Active Directory also takes user@domain (the userPrincipalName); the others need a full DN."),
            ("StartTLS", " on port 389 (RFC 4513) and LDAPS on 636: both encrypt the same protocol."),
            ("Search", " with base, scope (base, one, sub) and filters such as (&(objectClass=person)(uid=jdoe))."),
            ("Add, modify, delete, modrdn", " with the same result codes: 0 success, 32 noSuchObject, 49 invalidCredentials, 50 insufficientAccessRights, 68 entryAlreadyExists."),
            ("The root DSE", ": a base search on the empty DN returns namingContexts, supportedControl, supportedExtension and supportedSASLMechanisms, so a client can read what a server offers."),
            ("Paged results", " (control 1.2.840.113556.1.4.319) works everywhere, despite its Microsoft OID. Server-side sort is common but not universal."),
            ("LDIF", " for entries: ldapsearch output from one server loads into another once schema and DNs match."),
            ("SASL EXTERNAL and GSSAPI", " are standard mechanisms; which ones a server enables varies."),
        ],
        table: &[],
        code: "ldapsearch -x -H ldap://server -b \"\" -s base '(objectClass=*)' '+'",
        after: "The command above reads the root DSE: what this server supports.",
    },
    Part {
        slug: "where-servers-differ",
        title: "Where servers differ",
        summary: "Schema, groups, memberOf, unique IDs, password hashes and policy, access control, configuration, replication and limits.",
        paras: &["Each of these breaks a migration, or a client that assumes one server's habits."],
        items: &[
            ("Schema.", " All ship the core schema; extra classes differ. OpenLDAP loads schema files on demand, 389 DS ships most loaded, Active Directory has its own (user, group). A custom schema is rewritten per server; AD's extensions can never be removed."),
            ("Groups.", " groupOfNames lists members by DN, posixGroup by uid (memberUid), AD's group by DN in member. rfc2307bis makes posixGroup DN-based."),
            ("memberOf.", " AD keeps it always; 389 DS needs the MemberOf plugin, OpenLDAP the memberof overlay (or dynlist since 2.5). Without it, a user's groups are a search of the groups."),
            ("Unique IDs.", " entryUUID (OpenLDAP, OpenDJ), nsUniqueId (389 DS, with entryUUID since 2.0), objectGUID (AD, binary)."),
            ("Password hashes.", " OpenLDAP and 389 DS read each other's {SSHA}, {SSHA512} and {CRYPT}. 389 DS defaults to {PBKDF2-SHA512}, which OpenLDAP reads only with a module. AD hashes cannot be read or exported."),
            ("Password policy.", " OpenLDAP's ppolicy and 389 DS's global policy follow the behera draft; AD uses domain and fine-grained policies, set outside LDAP."),
            ("Access control.", " olcAccess (OpenLDAP), aci (389 DS), aci in its own syntax (OpenDJ), security descriptors (AD). Nothing converts one into another."),
            ("Configuration.", " cn=config on OpenLDAP, 389 DS (dsconf) and OpenDJ (dsconfig); the domain and Group Policy on AD."),
            ("Replication.", " syncrepl, replication agreements, OpenDJ's own, AD's multi-master: they never replicate with each other."),
            ("Size limits.", " OpenLDAP 500 entries, AD 1000 per page by default; a portable client pages every search."),
        ],
        table: &[],
        code: "",
        after: "",
    },
    Part {
        slug: "servers-compared",
        title: "Servers compared",
        summary: "The same feature under a different name, attribute or tool on OpenLDAP, 389 DS, OpenDJ and Active Directory.",
        paras: &[],
        items: &[],
        table: &[
            &["", "OpenLDAP", "389 DS", "OpenDJ", "Active Directory"],
            &["User object class", "inetOrgPerson + posixAccount", "inetOrgPerson + posixAccount", "inetOrgPerson + posixAccount", "user"],
            &["Login name", "uid", "uid", "uid", "sAMAccountName, userPrincipalName"],
            &["Unique ID", "entryUUID", "nsUniqueId, entryUUID", "entryUUID", "objectGUID (binary)"],
            &["Group membership", "memberof overlay", "MemberOf plugin", "isMemberOf, built in", "memberOf, built in"],
            &["Default password hash", "{SSHA}", "{PBKDF2-SHA512}", "{SSHA512}", "not readable"],
            &["Access control", "olcAccess", "aci", "aci (own syntax)", "security descriptors"],
            &["Configuration", "cn=config, ldapmodify", "cn=config, dsconf", "cn=config, dsconfig", "Group Policy, ADSI Edit"],
            &["Replication", "syncrepl", "replication agreements", "own replication", "multi-master"],
            &["Logs in Windows", "no", "no", "no", "yes"],
            &["Runs on", "Linux, BSD", "Linux", "Linux, Windows (Java)", "Windows Server"],
        ],
        code: "",
        after: "A Samba AD domain controller behaves like Active Directory for clients, including the AD schema and objectGUID.",
    },
    Part {
        slug: "clients",
        title: "Clients across servers",
        summary: "A client stays portable when every server-specific name is a setting: search then bind, read groups both ways, page every search.",
        paras: &[],
        items: &[
            ("Make the names settings:", " base DN, user filter, login attribute, group filter, member attribute, unique ID attribute. GLPI, Grafana, Nextcloud and Keycloak expose these, with presets for OpenLDAP and AD."),
            ("Search, then bind:", " bind as a service account, search for the user's DN, bind as that DN with the password. Building the DN from the name does not carry over."),
            ("Read groups both ways:", " memberOf where the server has it, else a search for groups whose member is the user's DN."),
            ("Page every search", " with the paged results control."),
            ("Ask the root DSE", " for naming contexts and controls instead of hard-coding them."),
            ("Treat unique IDs as opaque bytes:", " objectGUID is binary, entryUUID a string."),
        ],
        table: &[],
        code: "[domain/example]\nid_provider = ldap\nldap_uri = ldaps://ldap.example.org\nldap_search_base = dc=example,dc=org\nldap_schema = rfc2307bis\nldap_user_name = uid          # sAMAccountName against AD\nldap_user_uuid = entryUUID    # objectGUID against AD\nldap_group_member = member",
        after: "SSSD shows the pattern: ldap_schema set to rfc2307, rfc2307bis or ad, and attribute maps where names differ. Against Active Directory itself, id_provider = ad is simpler.",
    },
    Part {
        slug: "moving-data",
        title: "Moving data between servers",
        summary: "Entries move as LDIF; schema, access rules and configuration are rebuilt on the new server, and AD passwords do not move at all.",
        paras: &[],
        items: &[
            ("1. Export the entries only,", " without operational attributes: slapcat includes entryUUID, createTimestamp and entryCSN, so strip them or use ldapsearch -LLL '*'. On 389 DS dsconf ... backend export, on AD ldifde -f out.ldf."),
            ("2. Load the schema first:", " every class and attribute in the export must exist on the target."),
            ("3. Transform the LDIF:", " rename the base DN, map classes and attributes (uid to sAMAccountName, memberUid to member DNs), drop what the target computes (memberOf, nsUniqueId, objectGUID)."),
            ("4. Import in tree order:", " parents before children, groups after their users; ldapadd -c continues past errors."),
            ("5. Carry the passwords:", " a hash moves between OpenLDAP, 389 DS and OpenDJ when the target knows its scheme; test one bind first. Out of AD nothing moves."),
            ("6. Rewrite access rules and indexes", " by hand in the target's syntax."),
            ("7. Point clients at the new server", " one at a time, each checked with a search and a bind."),
        ],
        table: &[],
        code: "",
        after: "For a lasting sync, LSC (LDAP Synchronization Connector) or Microsoft Identity Manager keeps two servers in step. Keycloak's user federation reads several directories but copies nothing between them.",
    },
    Part {
        slug: "checklist",
        title: "Checklist",
        summary: "Nine checks before a client or a migration goes live against a second server type.",
        paras: &[],
        items: &[
            ("Root DSE read:", " naming context, TLS, paged results and SASL mechanisms confirmed."),
            ("Names set:", " login attribute, user filter and group filter for this server."),
            ("Groups:", " read the way this server offers them, memberOf or a group search."),
            ("Unique ID:", " attribute set (entryUUID, nsUniqueId or objectGUID)."),
            ("Schema:", " loaded for every object class in use."),
            ("Passwords:", " one migrated account binds with its old password, or a reset plan exists."),
            ("Access rules:", " rewritten and tested with the service account."),
            ("Indexes:", " created for the attributes clients search on."),
            ("Searches:", " paged, none relying on the server's size limit."),
        ],
        table: &[],
        code: "",
        after: "",
    },
];

/// A part's modal content.
fn body(part: &'static Part) -> Element {
    rsx! {
        div { class: if part.table.first().is_some_and(|h| h.len() > 3) { "max-w-6xl" } else { "max-w-3xl" },
            for (i, t) in part.paras.iter().enumerate() {
                p { key: "{i}", class: if i == 0 { "text-sm leading-relaxed text-base-content/80" } else { INFO_PARA_CLASS }, "{t}" }
            }
            if !part.items.is_empty() {
                ul { class: "mt-2 list-disc space-y-1 pl-5 text-sm leading-relaxed text-base-content/80",
                    for (lead, rest) in part.items.iter() {
                        li { key: "{lead}",
                            span { class: "font-medium text-base-content", "{lead}" }
                            "{rest}"
                        }
                    }
                }
            }
            if let Some((head, rows)) = part.table.split_first() {
                table { class: "table table-sm mt-2 text-sm",
                    thead { tr { for h in head.iter() { th { key: "{h}", "{h}" } } } }
                    tbody {
                        for row in rows.iter() {
                            tr { key: "{row[0]}",
                                for (j, c) in row.iter().enumerate() {
                                    td { key: "{j}", class: if j == 0 { "font-medium" } else { "" }, "{c}" }
                                }
                            }
                        }
                    }
                }
            }
            if !part.code.is_empty() {
                pre { class: PRE, "{part.code}" }
            }
            if !part.after.is_empty() {
                p { class: INFO_PARA_CLASS, "{part.after}" }
            }
        }
    }
}

/// /interop
#[component]
pub fn Interop() -> Element {
    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Interoperability" }
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80",
            "How LDAP clients and data work across servers - OpenLDAP, 389 DS, OpenDJ and Active Directory: what is standard, what differs, and how to move from one to another."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            for part in PARTS.iter() {
                Tile {
                    key: "{part.slug}",
                    title: part.title,
                    to: Route::InteropTopic { topic: part.slug.into() },
                    summary: part.summary.to_string(),
                    wide: true,
                    {body(part)}
                }
            }
        }
    }
}

/// One tile on a part's page: a list item, or a table row.
struct Entry {
    title: &'static str,
    slug: String,
    /// The item as one sentence, or the row's cells joined.
    text: String,
    /// A table row's cells under their column names.
    cells: Vec<(&'static str, &'static str)>,
}

/// "1. Export the entries only," -> "Export the entries only".
fn clean(lead: &'static str) -> &'static str {
    lead.trim_start_matches(|c: char| c.is_ascii_digit())
        .trim_start_matches('.')
        .trim()
        .trim_end_matches([',', ':', '.'])
}

fn slug(title: &str) -> String {
    let s: String = title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    s.split('-')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// A part's tiles: its list items, or else its table's rows.
fn entries(part: &'static Part) -> Vec<Entry> {
    if !part.items.is_empty() {
        return part
            .items
            .iter()
            .map(|(lead, rest)| {
                let title = clean(lead);
                Entry {
                    title,
                    slug: slug(title),
                    text: format!("{title}{rest}"),
                    cells: vec![],
                }
            })
            .collect();
    }
    let Some((head, rows)) = part.table.split_first() else {
        return vec![];
    };
    rows.iter()
        .map(|row| {
            let cells: Vec<_> = head
                .iter()
                .copied()
                .zip(row.iter().copied())
                .skip(1)
                .collect();
            let text = cells
                .iter()
                .map(|(h, c)| format!("{h}: {c}"))
                .collect::<Vec<_>>()
                .join(" · ");
            Entry {
                title: row[0],
                slug: slug(row[0]),
                text,
                cells,
            }
        })
        .collect()
}

/// /interop/:topic - one part's own page: a tile per item.
#[component]
pub fn InteropTopic(topic: String) -> Element {
    let Some(part) = PARTS.iter().find(|x| x.slug == topic) else {
        return rsx! { p { "No such page: {topic}" } };
    };
    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::Interop {}, "InterOP" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{part.title}" }
        }
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80", "{part.summary}" }
        div { class: "flex flex-wrap items-stretch gap-4",
            for e in entries(part) {
                Tile {
                    key: "{e.slug}",
                    title: e.title,
                    to: Route::InteropItem { topic: topic.clone(), item: e.slug.clone() },
                    summary: e.text.clone(),
                    if e.cells.is_empty() {
                        p { class: "max-w-2xl text-sm leading-relaxed text-base-content/80", "{e.text}" }
                    } else {
                        table { class: "table table-sm text-sm",
                            tbody {
                                for (h, c) in e.cells.iter() {
                                    tr { key: "{h}",
                                        td { class: "font-medium", "{h}" }
                                        td { "{c}" }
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

/// /interop/:topic/:item - one item's own page, a place for tiles on it.
#[component]
pub fn InteropItem(topic: String, item: String) -> Element {
    let Some(part) = PARTS.iter().find(|x| x.slug == topic) else {
        return rsx! { p { "No such page: {topic}" } };
    };
    let Some(e) = entries(part).into_iter().find(|e| e.slug == item) else {
        return rsx! { p { "No such page: {topic}/{item}" } };
    };
    rsx! {
        div { class: "mb-2 flex flex-wrap items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::Interop {}, "InterOP" }
            span { class: "text-base-content/50", "/" }
            Link { class: "link link-primary text-sm", to: Route::InteropTopic { topic: topic.clone() }, "{part.title}" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{e.title}" }
        }
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80", "{e.text}" }
    }
}
