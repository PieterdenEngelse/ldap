//! Config: how this OpenLDAP server is configured - cn=config, the NixOS
//! module that writes it, and what it holds. Describes /etc/nixos/openldap.nix
//! as it is; change the two together. The one live value is the server's own
//! configContext, from the status checks.
use super::tile::{Tile, H4, PRE};
use crate::api;
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;

/// cn=config as openldap.nix builds it.
const CONFIG_TREE: &str = "cn=config                          global: log level, TLS
├─ cn=module{0}                    modules to load: argon2
├─ cn=schema                       the schema itself
│  ├─ cn={0}core
│  ├─ cn={1}cosine
│  └─ cn={2}inetorgperson
├─ olcDatabase={-1}frontend        defaults for every database
├─ olcDatabase={0}config           this tree: root only
└─ olcDatabase={1}mdb              the data: dc=example,dc=local
   ├─ olcOverlay={0}memberof
   └─ olcOverlay={1}refint";

const CONFIG_CHANGE: &str = "$ sudo ldapmodify -Y EXTERNAL -H ldapi:/// <<'EOF'
dn: cn=config
changetype: modify
replace: olcLogLevel
olcLogLevel: stats acl
EOF";

const NIX_SHAPE: &str = "services.openldap = {
  urlList  = [ ... ];             # where slapd listens
  settings = {
    attrs    = { olcLogLevel = ...; };      # cn=config itself
    children = {
      \"olcDatabase={1}mdb\" = {
        attrs    = { olcSuffix = ...; };
        children.\"olcOverlay={0}memberof\" = ...;
      };
    };
  };
};";

/// Databases this server has: name, what it holds, what openldap.nix sets.
const DATABASES: [(&str, &str, &str); 3] = [
    (
        "{-1}frontend",
        "not a database of its own: defaults every other database inherits",
        "olcPasswordHash {ARGON2}: how a password set through LDAP is stored",
    ),
    (
        "{0}config",
        "cn=config itself, the configuration as entries",
        "one access rule: root over the socket manages it, nobody else sees it",
    ),
    (
        "{1}mdb",
        "the directory's data, under dc=example,dc=local",
        "LMDB files in /var/lib/openldap/data; olcRootDN root over the socket; six indexes; two overlays",
    ),
];

/// Overlays built into this slapd: name, what it does, configured here.
const OVERLAYS: [(&str, &str, bool); 8] = [
    (
        "memberof",
        "keeps memberOf on each user in step with the groups' member lists",
        true,
    ),
    (
        "refint",
        "referential integrity: a deleted or renamed user leaves every group's member list",
        true,
    ),
    (
        "ppolicy",
        "password policy: lockout, expiry, history, minimum length",
        false,
    ),
    (
        "syncprov",
        "replication provider: lets other servers copy this one",
        false,
    ),
    (
        "accesslog",
        "writes every change as an entry in a log database",
        false,
    ),
    ("auditlog", "writes every change as LDIF to a file", false),
    (
        "unique",
        "refuses a value another entry already has, such as a second uid",
        false,
    ),
    (
        "dynlist",
        "groups whose members are a search, worked out when read",
        false,
    ),
];

/// Index types: name, what it speeds up.
const INDEX_TYPES: [(&str, &str); 4] = [
    ("eq", "equality: (uid=jdoe)"),
    ("pres", "presence: (mail=*)"),
    (
        "sub",
        "substrings: (cn=*doe*), also subinitial and subfinal",
    ),
    ("approx", "sounds-like: (cn~=jon)"),
];

/// The indexes openldap.nix sets on the data, and who searches on them.
const INDEXES: [(&str, &str); 6] = [
    (
        "objectClass eq",
        "nearly every search filters on it; slapd warns without it",
    ),
    ("uid eq", "finding a user at login, GLPI's (uid=...)"),
    ("cn eq", "groups and people by name"),
    (
        "member eq",
        "which groups hold this dn - memberof and refint ask",
    ),
    (
        "memberOf eq",
        "GLPI's login filter (memberOf=cn=glpi-users,...)",
    ),
    ("entryUUID eq", "finding an entry by its permanent id"),
];

const LISTENERS: [(&str, &str); 3] = [
    (
        "ldap://127.0.0.1/",
        "port 389, plain, with StartTLS on request",
    ),
    ("ldaps://127.0.0.1/", "port 636, TLS from the first byte"),
    (
        "ldapi:///",
        "the local socket /run/openldap/ldapi, no network",
    ),
];

#[component]
pub fn Config() -> Element {
    let status = use_resource(api::status);
    let context = match &*status.read() {
        Some(Ok(s)) => s
            .checks
            .iter()
            .find(|c| c.name.as_deref() == Some("Configuration"))
            .and_then(|c| c.detail.clone()),
        _ => None,
    };
    let admin = use_resource(api::admin_config);
    let log_summary = match &*admin.read() {
        Some(Ok(t)) if !t.entries.is_empty() => {
            let g = t.entry("cn=config");
            let level = g.map(|e| e.values("olcLogLevel")).filter(|v| !v.is_empty());
            let file = g.and_then(|e| e.first("olcLogFile"));
            format!(
                "Log level {}; written to {}.",
                level.map_or("stats (default)".to_string(), |v| v.join(" ")),
                file.map_or(
                    "syslog - the journal on this machine".to_string(),
                    |f| format!("{f} and syslog")
                )
            )
        }
        _ => "What slapd logs, and where it writes it.".to_string(),
    };
    let sasl = match &*status.read() {
        Some(Ok(s)) => s
            .checks
            .iter()
            .find(|c| c.name.as_deref() == Some("SASL mechanisms"))
            .and_then(|c| c.detail.clone()),
        _ => None,
    };
    let sasl_summary = match &sasl {
        Some(d) if d != "none announced" => format!(
            "How SASL logins are set up: {} mechanisms offered; which are allowed, and how their names become identities.",
            d.split(", ").count()
        ),
        _ => "How SASL logins are set up: which mechanisms are allowed, and how their names become identities.".to_string(),
    };
    let cn_config = match context {
        Some(d) => format!("The configuration is {d}: a tree of entries, changed with LDAP while the server runs."),
        None => "The configuration is kept in the directory itself, under cn=config: a tree of entries, changed with LDAP while the server runs.".to_string(),
    };

    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Config" }
        p { class: "mb-4 text-sm text-base-content/80",
            "How this OpenLDAP server is set up: where its configuration lives, what writes it, and what it holds."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            Tile { title: "cn=config", to: Route::ConfigTopic { topic: "cn-config".into() }, summary: cn_config, wide: true,
                div { class: "grid gap-x-8 lg:grid-cols-3",
                    div {
                        h4 { class: H4, "Configuration as a directory" }
                        p { class: INFO_PARA_CLASS,
                            "OpenLDAP keeps its configuration in a directory tree of its own, cn=config - On-Line Configuration, OLC. Each setting is an attribute whose name starts with olc; each part of the server - a module list, the schema, a database, an overlay - is an entry."
                        }
                        p { class: INFO_PARA_CLASS,
                            "Because it is a directory, it is read and changed with LDAP: ldapsearch to look, ldapmodify to change. A change takes effect at once, without a restart, and slapd refuses one that would not work."
                        }
                        p { class: INFO_PARA_CLASS,
                            "The old way, one slapd.conf text file read at startup, still works but is deprecated. slapd stores cn=config on disk as LDIF files under /etc/openldap/slapd.d; they are slapd's own, with checksums, and are not edited by hand."
                        }
                    }
                    div {
                        h4 { class: H4, "This server's tree" }
                        pre { class: PRE, "{CONFIG_TREE}" }
                        p { class: INFO_PARA_CLASS,
                            "The numbers in braces fix the order, where order matters: databases, overlays, schema files, access rules. -1 is the frontend, 0 the config database itself."
                        }
                    }
                    div {
                        h4 { class: H4, "Reading and changing it" }
                        p { class: INFO_PARA_CLASS,
                            "Only root over the local socket may see cn=config here - the config database has one access rule, and it lets nobody else in. This app, anonymous, sees only that it exists: the root DSE names it in configContext."
                        }
                        pre { class: PRE, "{CONFIG_CHANGE}" }
                        p { class: INFO_PARA_CLASS,
                            "On this machine, though, cn=config is not changed this way: see the NixOS tile."
                        }
                        p { class: INFO_PARA_CLASS,
                            a {
                                class: "link link-primary",
                                href: "https://www.openldap.org/doc/admin26/slapdconf2.html",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "OpenLDAP Admin Guide: configuring slapd with cn=config"
                            }
                        }
                    }
                }
            }
            Tile { title: "NixOS", to: Route::ConfigTopic { topic: "nixos".into() },
                summary: "openldap.nix declares the whole configuration; NixOS writes cn=config from it afresh every time slapd starts.".to_string(),
                wide: true,
                div { class: "grid gap-x-8 lg:grid-cols-3",
                    div {
                        h4 { class: H4, "One file declares it" }
                        p { class: INFO_PARA_CLASS,
                            "/etc/nixos/openldap.nix sets services.openldap. Its settings mirror cn=config one to one: attrs are an entry's attributes, children its child entries, named by their dn."
                        }
                        pre { class: PRE, "{NIX_SHAPE}" }
                    }
                    div {
                        h4 { class: H4, "Written afresh at every start" }
                        p { class: INFO_PARA_CLASS,
                            "mutableConfig is off, the default: before slapd starts, NixOS empties /etc/openldap/slapd.d, builds it again from openldap.nix with slapadd, and makes it read-only. So the file is the truth. A change made with ldapmodify cannot be counted on: slapd cannot save it to the read-only files, and whatever does take effect is gone at the next restart."
                        }
                        p { class: INFO_PARA_CLASS,
                            "To change the server for good: edit openldap.nix, then sudo nixos-rebuild switch. NixOS restarts slapd only if its configuration changed."
                        }
                        p { class: INFO_PARA_CLASS,
                            "The data is another matter: the entries under dc=example,dc=local live in /var/lib/openldap/data and survive every rebuild."
                        }
                    }
                    div {
                        h4 { class: H4, "Around slapd" }
                        p { class: INFO_PARA_CLASS,
                            "The same file adds what slapd needs before it starts: an openldap-cert unit that issues slapd's TLS certificate from the local CA when it is missing, expiring or from another CA (local-ca.nix holds the CA itself), and the listeners in urlList."
                        }
                        p { class: INFO_PARA_CLASS,
                            "Secrets stay out of it: the Nix store is readable by everyone, so no password is written in openldap.nix. Root logs in through the socket with no password at all."
                        }
                        p { class: INFO_PARA_CLASS,
                            a {
                                class: "link link-primary",
                                href: "https://search.nixos.org/options?query=services.openldap",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "NixOS options: services.openldap"
                            }
                        }
                    }
                }
            }
            Tile { title: "Databases", to: Route::ConfigTopic { topic: "databases".into() },
                summary: "Three: the frontend's defaults, cn=config itself, and one LMDB database holding dc=example,dc=local.".to_string(),
                wide: true,
                div { class: "grid gap-x-8 lg:grid-cols-2",
                    div {
                        p { class: "text-sm leading-relaxed text-base-content/80",
                            "A database in OpenLDAP is one tree under one suffix, with a backend that stores it. One slapd can hold several; a request goes to the database whose suffix the entry's dn ends in."
                        }
                        table { class: "table table-sm mt-3 text-sm",
                            tbody {
                                for (name , what , here) in DATABASES {
                                    tr { key: "{name}",
                                        td { class: "align-top font-mono text-xs font-medium whitespace-nowrap", "{name}" }
                                        td { class: "align-top",
                                            div { "{what}" }
                                            div { class: "mt-0.5 text-base-content/70", "{here}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div {
                        h4 { class: H4, "LMDB, the backend" }
                        p { class: INFO_PARA_CLASS,
                            "The data database uses back-mdb: the Lightning Memory-Mapped Database. The whole database is one file, data.mdb, mapped into slapd's memory, so a read is a memory access. Writes are transactions that never overwrite live pages, so a crash cannot corrupt it and there is no recovery step after one."
                        }
                        p { class: INFO_PARA_CLASS,
                            "The map has a fixed ceiling, olcDbMaxSize - 10 MiB when unset, as here. That holds thousands of entries like these; when it fills, writes fail with no space left and the ceiling is raised in openldap.nix. The file grows as data is added, not to the ceiling at once."
                        }
                        p { class: INFO_PARA_CLASS,
                            a {
                                class: "link link-primary",
                                href: "https://www.openldap.org/software/man.cgi?query=slapd-mdb",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "slapd-mdb(5): the LMDB backend"
                            }
                        }
                    }
                }
            }
            Tile { title: "Modules and overlays", to: Route::ConfigTopic { topic: "modules".into() },
                summary: "One module loaded, argon2 for password hashes; two overlays on the data, memberof and refint.".to_string(),
                wide: true,
                div { class: "grid gap-x-8 lg:grid-cols-2",
                    div {
                        h4 { class: H4, "Modules" }
                        p { class: INFO_PARA_CLASS,
                            "A module is a piece of slapd in a separate file, loaded at startup by cn=module{{0}}: olcModulePath says where, olcModuleLoad what. This build of OpenLDAP ships four as files - argon2, pw-pbkdf2, pw-sha2 and pw-totp, all password schemes - and has everything else built in. Only argon2 is loaded."
                        }
                        h4 { class: H4, "Overlays" }
                        p { class: INFO_PARA_CLASS,
                            "An overlay sits between the request and the database and changes what happens: it can add attributes, refuse a change, or make further changes of its own. Overlays stack on one database in the order of their numbers."
                        }
                        p { class: INFO_PARA_CLASS,
                            "Here memberof writes memberOf onto a user whenever a group's member list names them, so GLPI can filter logins by group; refint removes a deleted or renamed user from every member list, which memberof alone does not. A group that loses its last member gets the placeholder cn=nobody, because groupOfNames must have one."
                        }
                    }
                    div {
                        h4 { class: H4, "Built into this slapd" }
                        table { class: "table table-sm mt-2 text-sm",
                            tbody {
                                for (name , what , on) in OVERLAYS {
                                    tr { key: "{name}",
                                        td { class: "align-top font-mono text-xs font-medium", "{name}" }
                                        td { class: "align-top text-base-content/80", "{what}" }
                                        td { class: "align-top whitespace-nowrap text-xs",
                                            if on { span { class: "font-medium text-success", "configured" } } else { span { class: "text-base-content/50", "available" } }
                                        }
                                    }
                                }
                            }
                        }
                        p { class: INFO_PARA_CLASS,
                            a {
                                class: "link link-primary",
                                href: "https://www.openldap.org/doc/admin26/overlays.html",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "OpenLDAP Admin Guide: overlays"
                            }
                        }
                    }
                }
            }
            Tile { title: "Indexes", to: Route::ConfigTopic { topic: "indexes".into() },
                summary: "Six equality indexes on the data - objectClass, uid, cn, member, memberOf, entryUUID - so lookups do not read every entry.".to_string(),
                wide: true,
                div { class: "grid gap-x-8 lg:grid-cols-2",
                    div {
                        p { class: "text-sm leading-relaxed text-base-content/80",
                            "An index lists, for each value of an attribute, the entries that have it - like a book's index. A filter on an indexed attribute goes straight to its entries; on an unindexed one slapd reads every entry in the search's scope and tests each."
                        }
                        p { class: INFO_PARA_CLASS,
                            "olcDbIndex names the attribute and the kind of filter the index serves:"
                        }
                        table { class: "table table-sm mt-1 text-sm",
                            tbody {
                                for (kind , serves) in INDEX_TYPES {
                                    tr { key: "{kind}",
                                        td { class: "align-top font-mono text-xs font-medium", "{kind}" }
                                        td { class: "align-top text-base-content/80", "{serves}" }
                                    }
                                }
                            }
                        }
                        p { class: INFO_PARA_CLASS,
                            "Each index costs a little on every write and some disk, so only attributes that searches filter on get one. A search on an unindexed attribute still works; slapd logs <= mdb_equality_candidates: (attr) not indexed, a hint that one is missing."
                        }
                    }
                    div {
                        h4 { class: H4, "This server's indexes" }
                        table { class: "table table-sm mt-2 text-sm",
                            tbody {
                                for (index , why) in INDEXES {
                                    tr { key: "{index}",
                                        td { class: "align-top font-mono text-xs font-medium whitespace-nowrap", "{index}" }
                                        td { class: "align-top text-base-content/80", "{why}" }
                                    }
                                }
                            }
                        }
                        p { class: INFO_PARA_CLASS,
                            "An index added through cn=config is built in the background while slapd keeps answering; offline, slapindex builds it."
                        }
                    }
                }
            }
            Tile { title: "Listeners", to: Route::ConfigTopic { topic: "listeners".into() },
                summary: "slapd listens on 127.0.0.1 only - plain with StartTLS on 389, TLS on 636 - and on the local socket.".to_string(),
                table { class: "table table-sm text-sm",
                    tbody {
                        for (url , what) in LISTENERS {
                            tr { key: "{url}",
                                td { class: "align-top font-mono text-xs font-medium whitespace-nowrap", "{url}" }
                                td { class: "align-top text-base-content/80", "{what}" }
                            }
                        }
                    }
                }
                p { class: INFO_PARA_CLASS,
                    "They come from urlList in openldap.nix, passed to slapd with -h. 127.0.0.1 is the loopback address: only programs on this machine can connect, so nothing reaches slapd from the network. Listening on the network means adding ldap:/// or the machine's own address - and first the tightening on the Security page."
                }
                p { class: INFO_PARA_CLASS,
                    "TLS on both ports: TLS 1.2 or later (olcTLSProtocolMin 3.3), with a certificate from the local CA."
                }
            }
            Tile { title: "Schema", to: Route::ConfigTopic { topic: "schema".into() },
                summary: "Three schema files: core, cosine and inetOrgPerson, loaded into cn=schema from the files OpenLDAP ships.".to_string(),
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "The schema defines which object classes and attributes entries may use. openldap.nix loads three of the schema files that come with OpenLDAP into cn=schema, in order, since each builds on the one before: core (the basics: person, organizationalUnit), cosine (uid, mail and other attributes from the COSINE pilot) and inetorgperson (inetOrgPerson, the usual class for people)."
                }
                p { class: INFO_PARA_CLASS,
                    "Once loaded, a schema lives in cn=config like everything else. The Concept pages explain the files and their contents; the Schema page counts what is loaded, read live from the server."
                }
            }
            Tile { title: "SASL", to: Route::ConfigTopic { topic: "sasl".into() }, summary: sasl_summary,
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "SASL logins are configured in two places. On cn=config: olcSaslSecProps decides which mechanisms are allowed, olcAuthzRegexp maps the names logins produce onto entries, olcAuthzPolicy whether one identity may act as another, olcSaslHost and olcSaslRealm what Kerberos and realm-based mechanisms need, olcSaslAuxprops where password mechanisms find their secrets."
                }
                p { class: INFO_PARA_CLASS,
                    "The rest belongs to the Cyrus SASL library slapd uses for every mechanism but EXTERNAL: its own slapd.conf (in /etc/sasl2 on most systems) and its password store, sasldb. EXTERNAL needs no setup at all - on the local socket the kernel names the caller."
                }
                p { class: INFO_PARA_CLASS,
                    "The title leads to the settings, each editable with its explanation; a change is prepared for you to apply. The Security page's Authentication page explains how a SASL login works."
                }
            }
            Tile { title: "Log", to: Route::ConfigTopic { topic: "log".into() }, summary: log_summary,
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "Five settings on cn=config decide slapd's log. olcLogLevel says what is written: stats, the default, gives one line per connection, operation and result. The other four are for a log file of slapd's own: olcLogFile names it (since 2.5 for every message, not only debug output), olcLogFileOnly stops the copy to syslog, olcLogFileRotate rotates it, olcLogFileFormat sets how lines start."
                }
                p { class: INFO_PARA_CLASS,
                    "Without a log file slapd logs to syslog, which on a systemd machine is the journal of slapd's unit - here openldap.service. The journal keeps and rotates it; journalctl reads it."
                }
                p { class: INFO_PARA_CLASS,
                    "The title leads to the five settings, each editable with an explanation; a change is prepared for you to apply. The Log page shows the logs themselves."
                }
            }
            super::config_dbsection::DatabaseSectionTile {}
            super::config_slapdconf::SlapdConfTile {}
            super::config_core_schema::CoreSchemaTile {}
            super::config_security::ConfigSecurityTile {}
            super::config_acl::ConfigAclTile {}
            super::config_slapd::SlapdTile {}
        }
    }
}
