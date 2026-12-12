//! OpenLDAP: the software this directory runs on - the project, its parts,
//! backends and overlays, and this installation. Lists come from the
//! 2.6.13 manual pages on this machine (2026-12-12); "This installation"
//! describes openldap.nix - change them together.
use super::openldap_parts::PartsHere;
use super::tile::{Tile, H4, PRE};
use crate::app::Route;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;

const COLS: &str = "gap-x-8 lg:columns-3 [&_h4]:break-after-avoid [&_pre]:break-inside-avoid [&_p]:break-inside-avoid [&_table]:break-inside-avoid";

const CLIENT_TOOLS: [(&str, &str); 11] = [
    ("ldapsearch", "search"),
    ("ldapadd", "add entries from LDIF"),
    ("ldapmodify", "change entries from LDIF"),
    ("ldapdelete", "delete entries"),
    ("ldapmodrdn", "rename or move an entry"),
    ("ldapcompare", "ask whether an entry holds a value"),
    ("ldappasswd", "change a password (Password Modify)"),
    ("ldapwhoami", "bind and ask who you are"),
    ("ldapexop", "send any extended operation"),
    ("ldapurl", "build or take apart an LDAP URL"),
    ("ldapvc", "verify credentials without binding"),
];

const SLAP_TOOLS: [(&str, &str); 11] = [
    ("slapcat", "export a database as LDIF"),
    ("slapadd", "load LDIF straight into a database"),
    ("slapmodify", "apply LDIF changes to a database"),
    ("slapindex", "rebuild indexes"),
    ("slaptest", "check the configuration"),
    ("slapacl", "ask the access rules a question"),
    ("slapauth", "test identity mapping"),
    ("slapdn", "check that a DN is valid"),
    ("slapschema", "check entries against the schema"),
    ("slappasswd", "make a password hash"),
    ("slapd", "the server itself"),
];

const BACKENDS: [(&str, &str); 10] = [
    (
        "mdb",
        "the one to use for data: LMDB, memory-mapped, crash-proof, no tuning",
    ),
    (
        "ldif",
        "one LDIF file per entry; what keeps cn=config on disk",
    ),
    ("config", "cn=config itself: the configuration as entries"),
    ("monitor", "cn=Monitor: live counters, read-only"),
    ("ldap", "a proxy: passes requests on to another LDAP server"),
    (
        "meta, asyncmeta",
        "proxies joining several servers into one tree",
    ),
    ("relay", "the same database seen under a second name"),
    ("null", "accepts everything, stores nothing - for testing"),
    (
        "passwd, perl, sock, sql, dnssrv",
        "special purposes: /etc/passwd, scripts, a socket, SQL tables, DNS SRV records",
    ),
    ("wt", "WiredTiger storage, experimental"),
];

const OVERLAYS: [(&str, &str); 8] = [
    ("integrity", "refint, unique, constraint"),
    ("groups", "memberof, dynlist, nestgroup, dyngroup"),
    ("replication", "syncprov, accesslog"),
    (
        "passwords and login",
        "ppolicy, otp, totp, remoteauth, pbind",
    ),
    ("logging", "auditlog, accesslog"),
    ("proxying and rewriting", "chain, rwm, translucent, pcache"),
    ("search results", "sssvlv, valsort, deref, collect, dds"),
    ("other", "homedir, autoca, retcode, sock"),
];

const THIS_ONE: &str = "OpenLDAP 2.6.13, from nixpkgs
service    openldap.service
listens    ldap://127.0.0.1/ ldaps://127.0.0.1/ ldapi:///
databases  {-1}frontend, {0}config, {1}mdb dc=example,dc=local
overlays   memberof, refint (on {1}mdb)
modules    argon2";

#[component]
fn ToolTable(rows: &'static [(&'static str, &'static str)]) -> Element {
    rsx! {
        table { class: "table table-xs mt-1 text-sm",
            tbody {
                for (name , what) in rows {
                    tr { key: "{name}",
                        td { class: "align-top font-mono text-xs whitespace-nowrap", "{name}" }
                        td { class: "align-top text-base-content/80", "{what}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn OpenLdap() -> Element {
    rsx! {
            h1 { class: "mb-2 text-2xl font-semibold", "OpenLDAP" }
            p { class: "mb-4 text-sm text-base-content/80",
                "The directory server software this app looks at: what the project is, what it is made of, and how it is installed here. "
                DiffWithLdap {}
            }
            div { class: "flex flex-wrap items-stretch gap-4",
                Tile {
                    title: "The project",
                    to: Route::OpenLdapTopic { topic: "project".into() },
                    summary: "A free, open-source implementation of LDAP: server, client tools and libraries, since 1998.".to_string(),
                    div { class: "max-w-3xl",
                        p { class: "text-sm leading-relaxed text-base-content/80",
                            "OpenLDAP is the reference open-source LDAP implementation. It grew in 1998 out of the University of Michigan's LDAP server and tools, where LDAP itself was developed, and is published by the OpenLDAP Foundation under the OpenLDAP Public License, a BSD-style licence that allows use in closed products."
                        }
                        p { class: INFO_PARA_CLASS,
                            "Most of the development is done by Symas, which also sells support and packages. It runs on Linux and the BSDs and is the server most Linux distributions mean by an LDAP server; LMDB, the database written for it, is used far beyond it."
                        }
                        p { class: INFO_PARA_CLASS,
                            "Releases are numbered 2.x.y: a new x brings features and drops old ones (2.5 removed the bdb and hdb backends), a new y fixes bugs. This machine runs 2.6.13."
                        }
                        p { class: INFO_PARA_CLASS,
                            a { class: "link link-primary", href: "https://www.openldap.org/", target: "_blank", rel: "noopener noreferrer",
                                "openldap.org: the project's site, releases and documentation"
                            }
                        }
                    }
                    WhereToFind { topic: "openldap" }
                }
                Tile {
                    title: "The parts",
                    to: Route::OpenLdapTopic { topic: "parts".into() },
                    summary: "slapd, the server; ldap* tools that talk to it over LDAP; slap* tools that work on its files directly.".to_string(),
                    wide: true,
                    div { class: COLS,
                        h4 { class: H4, "Server" }
                        p { class: "text-sm leading-relaxed text-base-content/80",
                            "slapd, the stand-alone LDAP daemon, is the server: it listens, checks binds and access rules, and answers from its databases. lloadd, new in 2.6, is a load balancer that spreads LDAP requests over several slapd servers."
                        }
                        div { class: "mt-4 break-inside-avoid first:mt-0",
    h4 { class: H4, "Client tools: over LDAP" }
                        p { class: INFO_PARA_CLASS, "They connect like any client - from anywhere, as any identity, subject to the access rules:" }
                        ToolTable { rows: &CLIENT_TOOLS }
    }
                        div { class: "mt-4 break-inside-avoid first:mt-0",
    h4 { class: H4, "slap* tools: on the files" }
                        p { class: INFO_PARA_CLASS,
                            "They read slapd's configuration and open its database files directly, as root on the server, bypassing LDAP and the access rules. The ones that write must run with slapd stopped:"
                        }
                        ToolTable { rows: &SLAP_TOOLS }
    }
                        h4 { class: H4, "Libraries" }
                        p { class: INFO_PARA_CLASS,
                            "libldap and liblber are the client library and its "
                            InfoButton { title: "BER encoding", label: "BER encoding".to_string(),
                                body: "BER, the Basic Encoding Rules, is how LDAP messages are turned into bytes on the wire. LDAP's messages are defined in ASN.1, a notation for data structures; BER writes each value as tag, length, contents: a tag byte saying what kind of value follows (an integer, a string, a sequence, or one of LDAP's own numbered types), then its length, then the value itself, nested for structures. A search request is a SEQUENCE holding the message ID, then the request with its base, scope, filter and attributes, each encoded the same way.\n\nThe result is compact binary, not text: an anonymous bind is 14 bytes. LDAP uses a restricted form of BER (RFC 4511 section 5.1) - definite lengths only, no constructed strings - so every message has exactly one encoding. liblber is OpenLDAP's library for reading and writing it; the B in liblber is BER.",
                                p { class: INFO_PARA_CLASS,
                                    a { class: "link link-primary", href: "https://www.rfc-editor.org/rfc/rfc4511#section-5.1", target: "_blank", rel: "noopener noreferrer",
                                        "RFC 4511 §5.1: how LDAP uses BER"
                                    }
                                }
                            }
                            "; most programs on Linux that speak LDAP - SSSD, Postfix, PHP for GLPI - use them. LMDB (liblmdb) is the Lightning Memory-Mapped Database behind back-mdb."
                        }
                    }
                    PartsHere {}
                    WhereToFind { topic: "openldap-parts" }
                }
                Tile {
                    title: "Backends and overlays",
                    to: Route::OpenLdapTopic { topic: "backends-overlays".into() },
                    summary: "Backends store or fetch the data; overlays sit in front of a backend and change what it does.".to_string(),
                    wide: true,
                    div { class: COLS,
                        div { class: "mt-4 break-inside-avoid first:mt-0",
    h4 { class: H4, "Backends" }
                        p { class: "text-sm leading-relaxed text-base-content/80",
                            "Each database in slapd has one backend, which decides where its entries come from. In cn=config a database is olcDatabase={{n}}<backend>."
                        }
                        ToolTable { rows: &BACKENDS }
    }
                        div { class: "mt-4 break-inside-avoid first:mt-0",
    h4 { class: H4, "Overlays" }
                        p { class: INFO_PARA_CLASS,
                            "An overlay is attached to a database (olcOverlay={{n}}<name> under it) and runs on every operation before and after the backend: it can check, change, refuse or add to what happens. Several stack, in their {{n}} order. By what they are for:"
                        }
                        ToolTable { rows: &OVERLAYS }
    }
                        p { class: INFO_PARA_CLASS,
                            "Each has its manual page, slapo-<name>. Depending on how slapd was built, an overlay or backend is built in or a module loaded with olcModuleLoad - on NixOS they are built in; Debian and Fedora ship most as modules."
                        }
                        p { class: INFO_PARA_CLASS,
                            a { class: "link link-primary", href: "https://www.openldap.org/doc/admin26/overlays.html", target: "_blank", rel: "noopener noreferrer",
                                "OpenLDAP Admin Guide: the overlays and what each does"
                            }
                        }
                    }
                    WhereToFind { topic: "openldap-parts" }
                }
                Tile {
                    title: "Installation",
                    to: Route::OpenLdapTopic { topic: "installation".into() },
                    summary: "What an OpenLDAP installation is made of - packages, service, configuration, data, addresses - and where each lives on NixOS, Debian/Ubuntu, Fedora/RHEL and its Windows counterpart.".to_string(),
                    wide: true,
                    div { class: COLS,
                        h4 { class: H4, "The pieces of an installation" }
                        p { class: "text-sm leading-relaxed text-base-content/80",
                            "Every OpenLDAP server, whatever the system, has the same pieces: the slapd program and the tools, a service that starts slapd at boot, its configuration (cn=config, kept as LDIF files in a slapd.d directory), a database directory per database with data.mdb in it, the addresses it listens on, and usually a local socket. Clients have their own settings file, ldap.conf, with the default server and CA certificate."
                        }
                        p { class: INFO_PARA_CLASS,
                            "What differs between systems is where these live and how the first setup is done; the table below gives both. A fresh install has no tree yet: the first steps are always a suffix and a root identity on a database, the schema files the data needs, and access rules."
                        }
                        h4 { class: H4, "Setting it up the first time" }
                        p { class: INFO_PARA_CLASS,
                            span { class: "font-medium text-red-orange", "Debian, Ubuntu: " }
                            "installing slapd asks for the domain and an admin password and creates the database with cn=admin; dpkg-reconfigure slapd starts over."
                        }
                        p { class: INFO_PARA_CLASS,
                            span { class: "font-medium text-red-orange", "Fedora: " }
                            "the package configures a placeholder suffix (dc=my-domain,dc=com); after systemctl enable --now slapd it is changed with ldapmodify over ldapi:///. RHEL 8 and later have no OpenLDAP server package; Symas's packages install under /opt/symas."
                        }
                        p { class: INFO_PARA_CLASS,
                            span { class: "font-medium text-red-orange", "NixOS: " }
                            "everything is declared in configuration.nix (services.openldap) and applied with nixos-rebuild switch; cn=config is rebuilt from it at every start, so it is changed there, not with ldapmodify."
                        }
                        p { class: INFO_PARA_CLASS,
                            span { class: "font-medium text-red-orange", "Windows: " }
                            "OpenLDAP has no official build. A Windows network's directory is Active Directory: the AD DS role added in Server Manager, then the server promoted to a domain controller."
                        }
                        h4 { class: H4, "This machine (NixOS)" }
                        p { class: INFO_PARA_CLASS, "As /etc/nixos/openldap.nix sets it up:" }
                        pre { class: PRE, "{THIS_ONE}" }
                        p { class: INFO_PARA_CLASS,
                            "One thing to update there: memberof is configured with the object class olcMemberOf, which slapo-memberof(5) lists as deprecated since 2.5 and to be removed - the current name is olcMemberOfConfig. It works today. The same page notes that the dynlist overlay can provide memberOf too."
                        }
                    }
                    WhereToFind { topic: "installation" }
                }
            }
        }
}

/// What is LDAP's, shared by every directory server, and what is OpenLDAP's
/// own: the standard on the left, this implementation on the right.
const STANDARD_VS_OWN: [(&str, &str); 8] = [
    (
        "the protocol: bind, search, modify, add, delete, extended operations",
        "how slapd carries them out",
    ),
    (
        "DNs and the tree",
        "databases, one per naming context, with olcSuffix",
    ),
    (
        "schema format: attribute types, object classes, OIDs",
        "the schema files it ships, loaded under cn=schema",
    ),
    (
        "LDIF, the text format",
        "slapcat, slapadd and the other slap* tools",
    ),
    (
        "the root DSE and its attributes",
        "cn=Monitor and its counters",
    ),
    (
        "controls and extended operations, named by OID",
        "which ones it supports, often through overlays",
    ),
    (
        "StartTLS, SASL, simple bind",
        "TLS settings, olcAuthzRegexp, password hash modules such as argon2",
    ),
    (
        "nothing about access control or configuration",
        "olcAccess rules, cn=config and its olc* attributes, slapd.conf, backends, overlays",
    ),
];

/// The difference between LDAP, the standard, and OpenLDAP, one program
/// that implements it.
#[component]
fn DiffWithLdap() -> Element {
    rsx! {
        InfoButton { title: "LDAP and OpenLDAP", label: "Diff with LDAP".to_string(), wide: true,
            div { class: COLS,
                h4 { class: H4, "A standard and a program" }
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "LDAP, the Lightweight Directory Access Protocol, is a standard: a set of RFCs (4510 to 4519) saying how a client and a directory server talk, what an entry and a DN are, and how a schema is written. It is no software at all."
                }
                p { class: INFO_PARA_CLASS,
                    "OpenLDAP is one program that implements it: a server, slapd, plus client tools and libraries. The difference is that of SQL and MariaDB, or HTTP and nginx."
                }
                p { class: INFO_PARA_CLASS,
                    "Other servers implement the same standard: 389 Directory Server (and FreeIPA, built on it), Active Directory, Samba's AD, Apache Directory Server, OpenDJ and Oracle's directories. Any LDAP client - ldapsearch, GLPI, Apache Directory Studio - works with all of them."
                }
                h4 { class: H4, "Where the line runs" }
                p { class: INFO_PARA_CLASS,
                    "What the standard fixes is the same on every server; the rest each server does its own way. Access control and configuration in particular are not in the standard at all:"
                }
                table { class: "table table-xs mt-1 text-sm",
                    thead {
                        tr {
                            th { "LDAP, on every server" }
                            th { "OpenLDAP's own" }
                        }
                    }
                    tbody {
                        for (std , own) in STANDARD_VS_OWN {
                            tr { key: "{std}",
                                td { class: "align-top", "{std}" }
                                td { class: "align-top text-base-content/80", "{own}" }
                            }
                        }
                    }
                }
                h4 { class: H4, "In this app" }
                p { class: INFO_PARA_CLASS,
                    "Concept and Schema are about LDAP and hold for any server. Security, Config, Monitor and this page are about OpenLDAP: on 389 DS or Active Directory the same ideas exist under other names - aci attributes instead of olcAccess, cn=config with other attributes, or Group Policy."
                }
                p { class: INFO_PARA_CLASS,
                    a { class: "link link-primary", href: "https://www.rfc-editor.org/rfc/rfc4510", target: "_blank", rel: "noopener noreferrer",
                        "RFC 4510: the road map to the LDAP standard"
                    }
                }
            }
        }
    }
}
