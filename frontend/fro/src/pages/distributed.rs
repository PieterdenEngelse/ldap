//! Concept: distributed directories - one directory tree spread over several
//! servers (partitioning, referrals, chaining) and the same tree copied to
//! several servers (replication). The last tile reads this server live.
use super::tile::{Tile, H4, PRE};
use crate::api;
use crate::app::Route;
use crate::components::{WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;

const COLS: &str = "gap-x-8 lg:columns-3 [&_h4]:break-after-avoid [&_pre]:break-inside-avoid [&_p]:break-inside-avoid";

const PARTITION_EXAMPLE: &str = "dc=example,dc=org          server A (holds the top)
├─ ou=people               server A
└─ ou=sales                server B (its own naming context)
   └─ uid=jdoe             server B";

const REFERRAL_ENTRY: &str = "dn: ou=sales,dc=example,dc=org
objectClass: referral
objectClass: extensibleObject
ou: sales
ref: ldap://b.example.org/ou=sales,dc=example,dc=org";

const REFERRAL_ANSWER: &str = "$ ldapsearch -x -H ldap://a.example.org \\
    -b ou=sales,dc=example,dc=org uid=jdoe
# search result
result: 10 Referral
ref: ldap://b.example.org/ou=sales,dc=example,dc=org

$ ldapsearch -x -C ...     # -C: follow it";

const SYNCREPL_EXAMPLE: &str = "dn: olcDatabase={1}mdb,cn=config
changetype: modify
add: olcSyncrepl
olcSyncrepl: rid=001 provider=ldaps://a.example.org
  type=refreshAndPersist retry=\"60 +\"
  searchbase=\"dc=example,dc=org\"
  bindmethod=simple binddn=\"cn=replicator,dc=example,dc=org\"
  credentials=secret
-
add: olcUpdateRef
olcUpdateRef: ldaps://a.example.org";

#[component]
pub fn DistributedDirectories() -> Element {
    let health = use_resource(api::health);
    let contexts: Option<Vec<String>> = match &*health.read() {
        Some(Ok(h)) => Some(h.naming_contexts.clone()),
        _ => None,
    };
    let here = match &contexts {
        Some(c) if c.len() == 1 => format!(
            "One server holding one naming context, {}: nothing is split off and nothing is copied.",
            c[0]
        ),
        Some(c) if c.is_empty() => "The server reports no naming contexts.".to_string(),
        Some(c) => format!(
            "One server holding {} naming contexts: {}.",
            c.len(),
            c.join(", ")
        ),
        None => "How the directory on this machine is laid out.".to_string(),
    };

    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Distributed directories" }
        p { class: "mb-4 text-sm text-base-content/80",
            "A directory need not live on one server. Its tree can be split over several servers, each holding a part, or copied to several servers, each holding all of it - or both. To a client it is still one tree."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            Tile {
                title: "Partitioning", to: Route::DistributedTopic { topic: "partitioning".into() },
                summary: "One tree split over several servers, each holding a subtree - a naming context - of its own.".to_string(),
                wide: true,
                div { class: COLS,
                    h4 { class: H4, "One tree, several servers" }
                    p { class: "text-sm leading-relaxed text-base-content/80",
                        "The tree is cut into subtrees, and each is held by one server: a naming context. A large organisation can give each country or department its own server, run by its own people, close to its users - and the tree still reads as one, because the parts are joined by references."
                    }
                    pre { class: PRE, "{PARTITION_EXAMPLE}" }
                    p { class: INFO_PARA_CLASS,
                        "Each server lists what it holds in namingContexts in its root DSE. In OpenLDAP every naming context is a database of its own, with its own olcSuffix."
                    }
                    h4 { class: H4, "How the parts know each other" }
                    p { class: INFO_PARA_CLASS,
                        span { class: "font-medium text-red-orange", "Downwards: " }
                        "the server holding the top keeps a referral entry where the subtree hangs off - objectClass referral, with a ref attribute naming the server that holds it (RFC 3296)."
                    }
                    p { class: INFO_PARA_CLASS,
                        span { class: "font-medium text-red-orange", "Upwards and sideways: " }
                        "a server's default referral (olcReferral on cn=config) is where it sends requests for names it holds nothing of, usually the server at the top."
                    }
                    pre { class: PRE, "{REFERRAL_ENTRY}" }
                    p { class: INFO_PARA_CLASS,
                        "To see or change the referral entry itself instead of being sent on, a client adds the ManageDsaIT control (ldapsearch -M)."
                    }
                    p { class: INFO_PARA_CLASS,
                        a { class: "link link-primary", href: "https://www.rfc-editor.org/rfc/rfc3296", target: "_blank", rel: "noopener noreferrer",
                            "RFC 3296: named subordinate references - referral entries in the tree"
                        }
                    }
                }
                WhereToFind { topic: "referral" }
            }
            Tile {
                title: "Referrals and chaining", to: Route::DistributedTopic { topic: "referrals-chaining".into() },
                summary: "When a server does not hold a name: tell the client where to go, or go there itself.".to_string(),
                wide: true,
                div { class: COLS,
                    h4 { class: H4, "A referral: the client goes" }
                    p { class: "text-sm leading-relaxed text-base-content/80",
                        "The server answers with result code 10, referral, and one or more LDAP URLs. The client connects there and asks again. A search that runs into a referral entry part-way returns what it found plus search continuation references for the rest."
                    }
                    pre { class: PRE, "{REFERRAL_ANSWER}" }
                    p { class: INFO_PARA_CLASS,
                        "Whether the client follows is up to the client: ldapsearch only with -C, many libraries by default. A followed referral is a new connection, so the client must bind again there - with the same password, which goes to another server."
                    }
                    h4 { class: H4, "Chaining: the server goes" }
                    p { class: INFO_PARA_CLASS,
                        "With chaining the server follows the referral itself, on the client's behalf, and returns the answer as if it held the data. The client sees one server and one tree. In OpenLDAP it is the chain overlay (slapo-chain), built on back-ldap; the server forwards the client's identity with proxied authorisation, so the far server's access rules still apply to the client, not to the server."
                    }
                    p { class: INFO_PARA_CLASS,
                        "Referrals keep each server simple and the load spread; chaining keeps clients simple and works through firewalls, at the cost of every request crossing two servers."
                    }
                    p { class: INFO_PARA_CLASS,
                        a { class: "link link-primary", href: "https://www.rfc-editor.org/rfc/rfc4511#section-4.1.10", target: "_blank", rel: "noopener noreferrer",
                            "RFC 4511 §4.1.10: referrals in LDAP results"
                        }
                    }
                    p { class: "mt-1 text-sm",
                        a { class: "link link-primary", href: "https://www.openldap.org/software/man.cgi?query=slapo-chain", target: "_blank", rel: "noopener noreferrer",
                            "slapo-chain(5): the overlay that chains referrals"
                        }
                    }
                }
                WhereToFind { topic: "referral" }
            }
            Tile {
                title: "Replication", to: Route::DistributedTopic { topic: "replication".into() },
                summary: "The same tree copied to several servers, kept in step: for reads close to users, and for a server that can fail.".to_string(),
                wide: true,
                div { class: COLS,
                    h4 { class: H4, "Why copies" }
                    p { class: "text-sm leading-relaxed text-base-content/80",
                        "A copy of the directory on a second server keeps logins working when the first fails, spreads the reading over several machines, and puts a copy close to users in another building or country. Directories suit this well: they are read far more than they are written."
                    }
                    h4 { class: H4, "syncrepl: provider and consumer" }
                    p { class: INFO_PARA_CLASS,
                        "OpenLDAP replicates with syncrepl, built on LDAP Content Synchronization (RFC 4533). The provider, the server with the data, runs the syncprov overlay. The consumer, the copy, has an olcSyncrepl line on its database and pulls: it searches the provider with the sync control and a cookie, and gets every change since that cookie."
                    }
                    p { class: INFO_PARA_CLASS,
                        span { class: "font-medium text-red-orange", "refreshOnly" }
                        " polls at an interval; "
                        span { class: "font-medium text-red-orange", "refreshAndPersist" }
                        " keeps the search open and receives each change as it happens. delta-syncrepl sends only the changed attributes, from the provider's accesslog, instead of whole entries."
                    }
                    pre { class: PRE, "{SYNCREPL_EXAMPLE}" }
                    p { class: INFO_PARA_CLASS,
                        "olcUpdateRef makes the read-only consumer answer a write with a referral to the provider."
                    }
                    h4 { class: H4, "One writer, or several" }
                    p { class: INFO_PARA_CLASS,
                        "With one provider every write goes to one server; the consumers only read. With multi-provider (olcMultiProvider TRUE) two or more servers each take writes and replicate to each other. Each change carries a change sequence number (CSN) with its time and server, so conflicting changes are settled the same way everywhere: the later one wins. Clocks must therefore agree."
                    }
                    p { class: INFO_PARA_CLASS,
                        "contextCSN on each database's top entry is the newest change it has: equal on provider and consumer means in step."
                    }
                    p { class: INFO_PARA_CLASS,
                        a { class: "link link-primary", href: "https://www.openldap.org/doc/admin26/replication.html", target: "_blank", rel: "noopener noreferrer",
                            "OpenLDAP Admin Guide: replication with syncrepl"
                        }
                    }
                }
                WhereToFind { topic: "replication" }
            }
            Tile {
                title: "This server", to: Route::DistributedTopic { topic: "this-server".into() },
                summary: here.clone(),
                div { class: "max-w-3xl",
                    p { class: "text-sm leading-relaxed text-base-content/80",
                        "{here}"
                    }
                    p { class: INFO_PARA_CLASS,
                        "The naming contexts above are read live from the root DSE. As openldap.nix sets it up, the server has no referral entries and no default referral, runs only the memberof and refint overlays - no syncprov, so it serves no copies - and has no olcSyncrepl, so it is no copy of anything."
                    }
                    p { class: INFO_PARA_CLASS,
                        "Its supportedControl does list the sync control (1.3.6.1.4.1.4203.1.9.1.1): slapd understands it, but answers it only on a database with syncprov. Adding a second server would mean syncprov here and olcSyncrepl there - in openldap.nix on NixOS, with ldapmodify elsewhere."
                    }
                }
            }
        }
    }
}
