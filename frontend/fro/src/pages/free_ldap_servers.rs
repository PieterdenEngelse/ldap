//! "free LDAP servers": the link in the 389 DS page's opening line, and
//! the modal it opens - the four general-purpose free LDAP servers side by
//! side. Releases and package names checked 2026-12-17.
use super::tile::H4;
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

/// Name, who makes it, written in, licence, what sets it apart.
const SERVERS: [(&str, &str, &str, &str, &str); 4] = [
    (
        "OpenLDAP",
        "the OpenLDAP Project; Symas does most of the work",
        "C",
        "OpenLDAP Public License",
        "slapd, the server this app is built around. Small and fast, configured as entries under cn=config, extended with overlays. The default LDAP server of most Linux distributions.",
    ),
    (
        "389 Directory Server",
        "the Fedora project, paid for by Red Hat",
        "C, newer parts in Rust",
        "GPL 3 or later",
        "This page. Multi-supplier replication, plugins and a web console in Cockpit; the base of Red Hat Directory Server and of FreeIPA's directory.",
    ),
    (
        "ApacheDS",
        "the Apache Software Foundation (Apache Directory project)",
        "Java",
        "Apache License 2.0",
        "Embeddable in a Java program, with Kerberos built in. Still in milestone releases - 2.0.0.AM27 - with no final 2.0; little development. Its sibling Apache Directory Studio is far more used.",
    ),
    (
        "OpenDJ",
        "the Open Identity Platform community",
        "Java",
        "CDDL 1.0",
        "Sun's OpenDS, continued by ForgeRock as OpenDJ; when ForgeRock closed its source in 2016 the community kept the free version going (5.2.1, December 2026). Replication between any servers, a REST interface beside LDAP.",
    ),
];

const SYSTEMS: [&str; 4] = ["NixOS", "Debian / Ubuntu", "Fedora", "Windows"];

/// Per server: NixOS, Debian/Ubuntu, Fedora, Windows.
const INSTALL: [(&str, [&str; 4]); 4] = [
    (
        "OpenLDAP",
        [
            "services.openldap (pkgs.openldap)",
            "slapd",
            "openldap-servers (not in RHEL 8 or later)",
            "no official build",
        ],
    ),
    (
        "389 Directory Server",
        [
            "pkgs._389-ds-base, no NixOS module; or a container",
            "389-ds-base",
            "389-ds-base",
            "-",
        ],
    ),
    (
        "ApacheDS",
        [
            "not packaged",
            "not packaged",
            "not packaged",
            "installer from directory.apache.org/apacheds",
        ],
    ),
    (
        "OpenDJ",
        [
            "not packaged",
            "not packaged: .deb from its GitHub releases",
            "not packaged: .rpm from its GitHub releases",
            ".msi or zip from its GitHub releases; needs Java",
        ],
    ),
];

/// The link and its modal.
#[component]
pub fn FreeLdapServers() -> Element {
    rsx! {
        InfoButton { title: "The free LDAP servers", label: "free LDAP servers", wide: true,
            p { class: INFO_PARA_CLASS,
                "Four general-purpose LDAP servers are free software. All speak standard LDAP v3, so any client - ldapsearch, Apache Directory Studio, GLPI, SSSD - works with each; they differ in how they are configured, replicated and extended."
            }
            table { class: "table table-xs mt-3 text-xs",
                thead {
                    tr {
                        th { "Server" }
                        th { "From" }
                        th { "Written in" }
                        th { "Licence" }
                        th { "What sets it apart" }
                    }
                }
                tbody {
                    for (name , from , lang , licence , notes) in SERVERS {
                        tr { key: "{name}",
                            td { class: "align-top font-medium whitespace-nowrap", "{name}" }
                            td { class: "align-top text-base-content/80", "{from}" }
                            td { class: "align-top text-base-content/80 whitespace-nowrap", "{lang}" }
                            td { class: "align-top text-base-content/80", "{licence}" }
                            td { class: "align-top text-base-content/80", "{notes}" }
                        }
                    }
                }
            }
            h4 { class: "{H4} mt-4", "Where to find it" }
            table { class: "table table-xs mt-1 text-xs",
                thead {
                    tr {
                        th { "" }
                        for s in SYSTEMS {
                            th { key: "{s}", "{s}" }
                        }
                    }
                }
                tbody {
                    for (name , places) in INSTALL {
                        tr { key: "{name}",
                            td { class: "align-top font-medium whitespace-nowrap", "{name}" }
                            for (i , p) in places.iter().enumerate() {
                                td { key: "{i}", class: "align-top font-mono break-words text-base-content/80", "{p}" }
                            }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "Not in the list: Active Directory, Microsoft's and not free; Samba's AD domain controller, which serves LDAP but only as part of an Active Directory domain; and FreeIPA, which uses 389 DS inside. Package names as of 2026-12-17: NixOS from nixpkgs; Debian, Ubuntu and Fedora from their package search sites."
            }
        }
    }
}
