//! Config's core.schema tile: OpenLDAP's base schema file - what it
//! defines, what it leaves to slapd, the .schema and .ldif forms. Figures
//! from the 2.6.13 file on this machine (2026-12-12); whether core is
//! loaded is read live from the object classes.
use super::tile::{Tile, H4, PRE};
use crate::api;
use crate::app::Route;
use crate::components::{WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

const COLS: &str = "gap-x-8 lg:columns-3 [&_h4]:break-after-avoid [&_pre]:break-inside-avoid [&_p]:break-inside-avoid [&_table]:break-inside-avoid";

/// Its 27 object classes, by what they are for.
const CLASSES: [(&str, &str); 7] = [
    ("people", "person, organizationalPerson, residentialPerson"),
    ("organisations", "organization, organizationalUnit, organizationalRole"),
    ("places", "country, locality"),
    ("groups", "groupOfNames, groupOfUniqueNames"),
    ("naming helpers", "dcObject, uidObject, labeledURIObject, simpleSecurityObject"),
    ("certificates", "strongAuthenticationUser, certificationAuthority, pkiUser, pkiCA, userSecurityInformation, cRLDistributionPoint, deltaCRL"),
    ("systems", "applicationProcess, applicationEntity, device, dSA, dmd"),
];

const SN_EXAMPLE: &str = "attributetype ( 2.5.4.4 NAME ( 'sn' 'surname' )
    DESC 'RFC2256: last (family) name(s) for which
          the entity is known by'
    SUP name )";

const SYSTEM: &str = "#attributetype ( 2.5.4.3 NAME ( 'cn' 'commonName' )
#   DESC 'RFC2256: common name(s) for which the entity is known by'
#   SUP name )";

#[component]
pub(super) fn CoreSchemaTile() -> Element {
    let classes = use_resource(api::object_classes);
    let loaded: Option<bool> = match &*classes.read() {
        Some(Ok(d)) if d.ldap.as_deref() == Some("ok") => Some(
            ["person", "organizationalUnit", "groupOfNames", "dcObject"]
                .iter()
                .all(|n| d.classes.iter().any(|c| c.name.as_deref() == Some(*n))),
        ),
        _ => None,
    };
    let summary = match loaded {
        Some(true) => "OpenLDAP's base schema: person, organizationalUnit, groupOfNames and 76 more definitions. Loaded on this server, as cn={0}core.",
        Some(false) => "OpenLDAP's base schema: person, organizationalUnit, groupOfNames and 76 more definitions. Its classes are missing from this server.",
        None => "OpenLDAP's base schema: person, organizationalUnit, groupOfNames and 76 more definitions, the first schema every server loads.",
    };

    rsx! {
        Tile { title: "core.schema", to: Route::ConfigTopic { topic: "core-schema".into() }, summary: summary.to_string(), wide: true,
            div { class: COLS,
                h4 { class: H4, "The base everything stands on" }
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "core.schema is the first schema file an OpenLDAP server loads, and the only one that needs no other. It holds the standard X.500 attribute types and object classes from RFC 2256 (now RFC 4519) - names, places, organisations, groups, certificates - plus a few chosen from other RFCs: dc and dcObject (RFC 2247), mail (RFC 1274), labeledURI (RFC 2079), PKI classes (RFC 2587), uidObject (RFC 2377)."
                }
                p { class: INFO_PARA_CLASS,
                    "cosine, inetorgperson, nis and the rest all build on it: inetOrgPerson extends organizationalPerson, which extends person - all three from here."
                }
                h4 { class: H4, "In numbers" }
                p { class: INFO_PARA_CLASS,
                    "610 lines: 52 attribute types and 27 object classes, plus 13 definitions present only as comments."
                }
                table { class: "table table-xs mt-1 text-sm",
                    tbody {
                        for (kind , names) in CLASSES {
                            tr { key: "{kind}",
                                td { class: "align-top whitespace-nowrap font-medium", "{kind}" }
                                td { class: "align-top text-base-content/80", "{names}" }
                            }
                        }
                    }
                }
                h4 { class: H4, "What a definition says" }
                pre { class: PRE, "{SN_EXAMPLE}" }
                p { class: INFO_PARA_CLASS,
                    "2.5.4.4 is the OID, the real name; sn and surname are names for people. DESC is a note. SUP name means sn inherits from the attribute type name its matching rules and syntax, so sn compares case-insensitively like every other name. Object classes are written the same way, with MUST and MAY lists of attributes."
                }
                h4 { class: H4, "What it leaves to slapd" }
                p { class: INFO_PARA_CLASS,
                    "Eleven definitions are commented out and marked system schema: objectClass, aliasedObjectName, cn, description, seeAlso, userPassword, name, distinguishedName, labeledURI, and the classes top and alias. slapd defines these itself, because it needs them to run at all; loading them again would be a duplicate."
                }
                pre { class: PRE, "{SYSTEM}" }
                p { class: INFO_PARA_CLASS,
                    "Two more are comments for other reasons: c in its old RFC 2256 form, kept above the RFC 4519 one in use; and uid, commented out here and in cosine.schema alike - slapd defines it too, since this server has uid without loading it from any file."
                }
                h4 { class: H4, ".schema and .ldif" }
                p { class: INFO_PARA_CLASS,
                    "Every schema file ships twice: core.schema, in the attributetype/objectclass form a slapd.conf include reads, and core.ldif, the same definitions as an LDIF entry (olcAttributeTypes, olcObjectClasses on cn=core,cn=schema,cn=config) for loading into cn=config. Once loaded it is the entry cn={{0}}core: the {{0}} is its place in the load order, first."
                }
                p { class: INFO_PARA_CLASS,
                    "On this server openldap.nix loads core.ldif, then cosine.ldif and inetorgperson.ldif. A core.schema edited by hand is not loaded by a cn=config server at all; extra definitions belong in a schema file of their own."
                }
                p { class: INFO_PARA_CLASS,
                    "Its 27 classes, loaded, are boxes in the graph on the Schema page, among cosine's, inetorgperson's and slapd's own: clicking one shows which file it comes from. "
                    Link { class: "link link-primary", to: Route::SchemaDiagram {}, "The schema diagram: every loaded class and what it builds on" }
                }
                p { class: INFO_PARA_CLASS,
                    a { class: "link link-primary", href: "https://www.rfc-editor.org/rfc/rfc4519", target: "_blank", rel: "noopener noreferrer",
                        "RFC 4519: the standard attribute types and object classes core.schema holds"
                    }
                }
            }
            WhereToFind { topic: "schema" }
        }
    }
}
