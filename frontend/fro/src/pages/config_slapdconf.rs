//! Config's slapd.conf tile: the old static configuration file - what it
//! is, how its directives map to cn=config, converting it, and this server
//! written out as one. The example follows /etc/nixos/openldap.nix as of
//! 2026-12-12; change them together.
use super::tile::{Tile, H4, PRE};
use crate::app::Route;
use crate::components::{WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;

const COLS: &str = "gap-x-8 lg:columns-3 [&_h4]:break-after-avoid [&_p]:break-inside-avoid [&_table]:break-inside-avoid";

/// slapd.conf directive, cn=config attribute or entry.
const MAP: [(&str, &str); 16] = [
    ("include <file>.schema", "an entry under cn=schema"),
    ("moduleload argon2", "olcModuleLoad on cn=module{0}"),
    ("loglevel stats", "olcLogLevel"),
    ("threads 16", "olcThreads"),
    ("TLSCertificateFile", "olcTLSCertificateFile"),
    ("password-hash {ARGON2}", "olcPasswordHash on the frontend"),
    ("database mdb", "olcDatabase={1}mdb"),
    ("suffix", "olcSuffix"),
    ("rootdn / rootpw", "olcRootDN / olcRootPW"),
    ("directory", "olcDbDirectory"),
    ("maxsize", "olcDbMaxSize"),
    ("index uid eq", "olcDbIndex"),
    ("access to ... by ...", "olcAccess, numbered {0}, {1}, ..."),
    (
        "overlay memberof",
        "olcOverlay={0}memberof under the database",
    ),
    ("memberof-group-oc", "olcMemberOfGroupOC"),
    ("refint_attributes", "olcRefintAttribute"),
];

const CONVERT: &str = "$ sudo slaptest -f /etc/openldap/slapd.conf \\
      -F /etc/openldap/slapd.d
config file testing succeeded
$ sudo chown -R ldap:ldap /etc/openldap/slapd.d
# then start slapd with -F, not -f";

/// This server as slapd.conf: the same settings openldap.nix puts in
/// cn=config. <store> stands for the openldap package's Nix store path.
const THIS_AS_CONF: &str = "include    <store>/etc/schema/core.schema
include    <store>/etc/schema/cosine.schema
include    <store>/etc/schema/inetorgperson.schema
modulepath <store>/lib/modules
moduleload argon2

loglevel               stats
TLSCACertificateFile   /var/lib/local-ca/ca.pem
TLSCertificateFile     /var/lib/openldap-tls/cert.pem
TLSCertificateKeyFile  /var/lib/openldap-tls/key.pem
TLSProtocolMin         3.3
password-hash          {ARGON2}

database   config
access to * by dn.exact=\"gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth\" manage
    by dn.exact=\"gidNumber=100+uidNumber=1000,cn=peercred,cn=external,cn=auth\" read
    by * none

database   mdb
suffix     \"dc=example,dc=local\"
rootdn     \"gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth\"
directory  /var/lib/openldap/data
index      objectClass,uid,cn,member,memberOf,entryUUID eq
access to * by dn.exact=\"gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth\" manage
    by dn.exact=\"cn=admin,ou=services,dc=example,dc=local\" write
    by * break
access to attrs=userPassword by self write by anonymous auth by * none
access to * by dn.exact=\"cn=svc-glpi,ou=services,dc=example,dc=local\" read
    by self read by * none
overlay    memberof
memberof-group-oc     groupOfNames
memberof-member-ad    member
memberof-memberof-ad  memberOf
memberof-refint       TRUE
overlay    refint
refint_attributes     member
refint_nothing        \"cn=nobody,dc=example,dc=local\"

database   monitor
access to * by dn.exact=\"gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth\" read
    by dn.exact=\"gidNumber=100+uidNumber=1000,cn=peercred,cn=external,cn=auth\" read
    by * none";

#[component]
pub(super) fn SlapdConfTile() -> Element {
    rsx! {
        Tile {
            title: "slapd.conf",
            to: Route::ConfigTopic { topic: "slapd-conf".into() },
            summary: "The old way to configure slapd: one text file, read at start. Replaced by cn=config, still understood by 2.6 - and how this server would look in it.".to_string(),
            wide: true,
            div { class: COLS,
                h4 { class: H4, "One file, read once" }
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "Until OpenLDAP 2.3 slapd was configured with slapd.conf: a plain text file of directives, one per line, read when slapd starts. Global settings come first; each database line starts a section that runs to the next. A line starting with white space continues the one before. Changing anything means editing the file and restarting slapd."
                }
                p { class: INFO_PARA_CLASS,
                    "cn=config replaced it: the same settings as entries in a tree slapd serves itself, changed with ldapmodify while it runs, with no restart. slapd.conf is deprecated but 2.6 still reads it (slapd -f); many guides and older installations still use it. Which a server uses shows in how slapd is started: -f <file> for slapd.conf, -F <directory> for cn=config."
                }
                h4 { class: H4, "Directive to attribute" }
                p { class: INFO_PARA_CLASS,
                    "Nearly every directive has a cn=config attribute of the same name with olc in front; sections become entries:"
                }
                table { class: "table table-xs mt-1 text-xs",
                    thead { tr { th { "slapd.conf" } th { "cn=config" } } }
                    tbody {
                        for (d , a) in MAP {
                            tr { key: "{d}",
                                td { class: "align-top font-mono", "{d}" }
                                td { class: "align-top font-mono text-base-content/80", "{a}" }
                            }
                        }
                    }
                }
                p { class: INFO_PARA_CLASS,
                    "Two differences beyond names: schema is included as .schema files in slapd.conf but loaded as .ldif entries into cn=config, and access rules are kept in file order there but numbered with {{n}} here, so one can be inserted at a given place."
                }
                h4 { class: H4, "Converting" }
                p { class: INFO_PARA_CLASS,
                    "slaptest reads a slapd.conf and writes the equivalent cn=config directory, which slapd then starts from:"
                }
                pre { class: "{PRE} break-inside-avoid", "{CONVERT}" }
                p { class: INFO_PARA_CLASS,
                    "The directory must belong to the user slapd runs as - ldap on Fedora, openldap on Debian and NixOS. Going back is not supported: there is no tool that writes a slapd.conf from cn=config."
                }
                h4 { class: H4, "This server, as slapd.conf" }
                p { class: INFO_PARA_CLASS,
                    "This server uses cn=config, written by NixOS from /etc/nixos/openldap.nix. The same settings as slapd.conf - for comparing with a guide written for the file, not to use here:"
                }
                // One block per section, so they flow between columns: a scrolling
                // block cannot be split across a column break.
                for (i , part) in THIS_AS_CONF.split("\n\n").enumerate() {
                    pre { key: "{i}", class: "{PRE} break-inside-avoid", "{part}" }
                }
                p { class: INFO_PARA_CLASS,
                    "<store> is the openldap package's path in the Nix store. The NixOS module once took slapd.conf text (extraConfig); it now only writes cn=config, from services.openldap.settings."
                }
                p { class: INFO_PARA_CLASS,
                    a { class: "link link-primary", href: "https://www.openldap.org/software/man.cgi?query=slapd.conf", target: "_blank", rel: "noopener noreferrer",
                        "slapd.conf(5): every directive of the file"
                    }
                }
            }
            WhereToFind { topic: "slapd-conf" }
        }
    }
}
