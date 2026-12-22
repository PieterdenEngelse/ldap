//! The Replication page's tiles: one per main part of replication - what it
//! is, how syncrepl works, topologies, setting it up, checking it, other
//! servers. Each title links to its own sub-page (subpage.rs, section
//! "replication"); the modal holds the explanation.
use super::tile::{Tile, H4, PRE};
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;

const COLS: &str = "gap-x-8 lg:columns-2 [&_h4]:break-after-avoid [&_pre]:break-inside-avoid [&_p]:break-inside-avoid [&_table]:break-inside-avoid";
const LEAD: &str = "text-sm leading-relaxed text-base-content/80";
const TERM: &str = "font-medium text-red-orange";
const TABLE: &str = "table table-sm mt-2 text-sm";

const LIMITS: &str = "dn: olcDatabase={1}mdb,cn=config
changetype: modify
add: olcLimits
olcLimits: dn.exact=\"cn=replicator,dc=example,dc=org\"
  size=unlimited time=unlimited";

const SYNCPROV: &str = "dn: olcOverlay=syncprov,olcDatabase={1}mdb,cn=config
objectClass: olcOverlayConfig
objectClass: olcSyncProvConfig
olcOverlay: syncprov
olcSpCheckpoint: 100 10
olcSpSessionLog: 100";

const INDEXES: &str = "dn: olcDatabase={1}mdb,cn=config
changetype: modify
add: olcDbIndex
olcDbIndex: entryCSN eq
olcDbIndex: entryUUID eq";

const SYNCREPL: &str = "dn: olcDatabase={1}mdb,cn=config
changetype: modify
add: olcSyncrepl
olcSyncrepl: rid=001 provider=ldaps://a.example.org
  bindmethod=simple binddn=\"cn=replicator,dc=example,dc=org\"
  credentials=<password> searchbase=\"dc=example,dc=org\"
  type=refreshAndPersist retry=\"5 5 60 +\" tls_reqcert=demand
-
add: olcUpdateRef
olcUpdateRef: ldaps://a.example.org";

const CONTEXT_CSN: &str =
    "ldapsearch -x -H ldaps://a.example.org -s base -b dc=example,dc=org contextCSN";

fn sub(s: &str) -> Route {
    Route::ReplicationSub { sub: s.into() }
}

#[component]
pub fn ReplicationTiles() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-stretch gap-4",
            Tile {
                title: "What replication is", to: sub("what-it-is"),
                summary: "The same tree on several servers, so one can fail, reads spread out and copies sit close to users. Not a backup.".to_string(),
                div { class: "max-w-2xl",
                    p { class: LEAD,
                        "Replication keeps the same directory tree on two or more servers. A change on one is copied to the others, usually within a second."
                    }
                    h4 { class: "{H4} mt-4", "What it solves" }
                    p { class: INFO_PARA_CLASS,
                        span { class: TERM, "Availability: " }
                        "clients list several servers and move to the next when one is down."
                    }
                    p { class: INFO_PARA_CLASS,
                        span { class: TERM, "Load: " }
                        "reads are spread over many servers; most directory traffic is reads."
                    }
                    p { class: INFO_PARA_CLASS,
                        span { class: TERM, "Distance: " }
                        "a branch office reads from a server on its own network."
                    }
                    h4 { class: "{H4} mt-4", "What it does not" }
                    p { class: INFO_PARA_CLASS,
                        "It is no backup: a deleted entry is deleted on every server within a second. Keep slapcat exports, or the server's own backups, as well."
                    }
                }
            }
            Tile {
                title: "How syncrepl works", to: sub("syncrepl"),
                summary: "The consumer asks the provider for every change since its cookie; entryCSN and contextCSN say which changes those are.".to_string(),
                wide: true,
                div { class: COLS,
                    p { class: LEAD,
                        "OpenLDAP replicates with syncrepl, the LDAP Content Synchronization operation of RFC 4533. The consumer does the work: it connects to the provider, binds as a replication user and asks for every change since the last one it has."
                    }
                    h4 { class: H4, "Two stamps" }
                    p { class: INFO_PARA_CLASS,
                        span { class: TERM, "entryCSN" }
                        " on every entry: the time and server of its last change, such as 20261222101500.123456Z#000000#001#000000."
                    }
                    p { class: INFO_PARA_CLASS,
                        span { class: TERM, "contextCSN" }
                        " on the tree's top entry: the newest change the server holds, one value per server ID."
                    }
                    p { class: INFO_PARA_CLASS,
                        "The consumer keeps its own contextCSN in a cookie. On connect it hands the cookie over and gets only what changed after it. A new consumer has no cookie and gets the whole tree."
                    }
                    h4 { class: H4, "Two modes" }
                    table { class: TABLE,
                        thead { tr { th { "Mode" } th { "How changes arrive" } th { "Use it for" } } }
                        tbody {
                            tr { td { "refreshAndPersist" } td { "The search stays open; the provider sends each change at once" } td { "Almost always: changes arrive within a second" } }
                            tr { td { "refreshOnly" } td { "The consumer reconnects every interval and pulls" } td { "Links up only part of the time, or where a delay is fine" } }
                        }
                    }
                    p { class: INFO_PARA_CLASS,
                        "On the provider the syncprov overlay answers these requests. Its session log keeps recent deletions, so a consumer that was away briefly is caught up without a full compare."
                    }
                    p { class: INFO_PARA_CLASS,
                        a { class: "link link-primary", href: "https://www.rfc-editor.org/rfc/rfc4533", target: "_blank", rel: "noopener noreferrer",
                            "RFC 4533: the LDAP Content Synchronization operation"
                        }
                    }
                }
            }
            Tile {
                title: "Topologies", to: sub("topologies"),
                summary: "One provider and consumers; delta-syncrepl for less traffic; multi-provider when writes must survive a lost server.".to_string(),
                wide: true,
                div { class: "max-w-5xl",
                    p { class: LEAD,
                        "Providers take writes; consumers are read-only copies. Start with one provider and consumers; add delta-syncrepl when traffic matters, multi-provider when writes must survive a lost server."
                    }
                    table { class: TABLE,
                        thead { tr { th { "Topology" } th { "How it works" } th { "Extra setup" } } }
                        tbody {
                            tr {
                                td { class: "font-medium", "Provider and consumers" }
                                td { "Each consumer has one olcSyncrepl line pointing at the provider. A consumer can be the provider for further consumers (cascading)." }
                                td { "None beyond the basic setup" }
                            }
                            tr {
                                td { class: "font-medium", "Delta-syncrepl" }
                                td { "The provider's accesslog overlay writes every change to a separate cn=accesslog database. Consumers read that log and get only the changed attributes, not whole entries." }
                                td { "accesslog overlay and database on the provider; syncdata=accesslog logbase=\"cn=accesslog\" on the consumer" }
                            }
                            tr {
                                td { class: "font-medium", "Multi-provider" }
                                td { "Every provider runs syncrepl against every other. Conflicts are settled by the newest entryCSN, so clocks must agree. Mirror mode is the two-server form where clients write to one at a time." }
                                td { "A unique olcServerID per server; olcMultiProvider: TRUE (OpenLDAP 2.5 and later; olcMirrorMode in 2.4)" }
                            }
                        }
                    }
                }
            }
            Tile {
                title: "Setting it up", to: sub("setup"),
                summary: "Four changes in cn=config: a replication user, the syncprov overlay, two indexes, and the consumer's olcSyncrepl line.".to_string(),
                wide: true,
                div { class: COLS,
                    p { class: LEAD,
                        "Each change is applied with ldapmodify -Y EXTERNAL -H ldapi:/// as root. The examples use suffix dc=example,dc=org in olcDatabase={1}mdb; olcSuffix under cn=config shows yours."
                    }
                    h4 { class: H4, "1. A replication user, on the provider" }
                    p { class: INFO_PARA_CLASS,
                        "It may read every attribute, userPassword too, with no size limit. Its ACL needs by dn.exact=\"cn=replicator,dc=example,dc=org\" read before any rule that hides attributes."
                    }
                    pre { class: PRE, "{LIMITS}" }
                    h4 { class: H4, "2. The syncprov overlay, on the provider" }
                    p { class: INFO_PARA_CLASS, "Load the syncprov module first if this build has it as a module." }
                    pre { class: PRE, "{SYNCPROV}" }
                    h4 { class: H4, "3. Indexes, on both" }
                    p { class: INFO_PARA_CLASS, "So a catch-up does not scan the whole database." }
                    pre { class: PRE, "{INDEXES}" }
                    h4 { class: H4, "4. The syncrepl line, on the consumer" }
                    pre { class: PRE, "{SYNCREPL}" }
                    p { class: INFO_PARA_CLASS,
                        "olcUpdateRef sends clients that try to write on the consumer to the provider. Use ldaps:// or starttls=critical: the replication user's password and every password hash cross the wire."
                    }
                    p { class: INFO_PARA_CLASS,
                        "For a large tree, seed the consumer first: slapcat on the provider, then slapadd -w on the stopped consumer. Syncrepl then copies only what changed since."
                    }
                }
            }
            Tile {
                title: "Checking it works", to: sub("checking"),
                summary: "Equal contextCSN on every server means in step; the usual faults are binds, ACLs, size limits, TLS and clocks.".to_string(),
                wide: true,
                div { class: "max-w-5xl",
                    p { class: LEAD,
                        "Two servers are in step when their contextCSN values match. Run this against each and compare:"
                    }
                    pre { class: PRE, "{CONTEXT_CSN}" }
                    p { class: INFO_PARA_CLASS,
                        "Then change a test entry on the provider and read it on the consumer a second later. For detail, set olcLogLevel: stats sync on the consumer and watch its log."
                    }
                    table { class: TABLE,
                        thead { tr { th { "Symptom" } th { "Usual cause" } th { "Fix" } } }
                        tbody {
                            tr { td { "Consumer stays empty" } td { "The replication user cannot bind or read" } td { "Test its bind with ldapsearch -D; check ACLs and the password" } }
                            tr { td { "Only 500 entries arrive" } td { "The default size limit" } td { "olcLimits ... size=unlimited for the replication user" } }
                            tr { td { "Entries arrive without passwords" } td { "An ACL hides userPassword" } td { "Give the replication user read on userPassword" } }
                            tr { td { "Connection refused, TLS errors" } td { "The consumer does not trust the certificate" } td { "Point tls_cacert at the CA; check the name matches" } }
                            tr { td { "Multi-provider servers overwrite each other" } td { "A duplicate or missing serverID, or clocks apart" } td { "A unique olcServerID per server; run NTP" } }
                            tr { td { "Catch-up is very slow" } td { "No entryCSN or entryUUID index" } td { "Add both indexes on every server" } }
                        }
                    }
                    p { class: INFO_PARA_CLASS,
                        "A consumer that drifted too far can be reset: stop it, empty its database and start it. It reloads the whole tree from the provider."
                    }
                }
            }
            Tile {
                title: "Other servers", to: sub("other-servers"),
                summary: "389 DS and Active Directory replicate too, with other words and tools: suppliers and agreements, domain controllers and sites.".to_string(),
                wide: true,
                div { class: "max-w-5xl",
                    p { class: LEAD, "The ideas carry over; the words and tools differ." }
                    table { class: TABLE,
                        thead { tr { th {} th { "OpenLDAP" } th { "389 DS / Red Hat Directory Server" } th { "Active Directory" } } }
                        tbody {
                            tr { td { class: "font-medium", "Writable server" } td { "Provider" } td { "Supplier" } td { "Every domain controller" } }
                            tr { td { class: "font-medium", "Read-only copy" } td { "Consumer" } td { "Consumer (a hub passes changes on)" } td { "Read-only DC (RODC)" } }
                            tr { td { class: "font-medium", "Who starts the copy" } td { "The consumer pulls" } td { "The supplier pushes, per replication agreement" } td { "Pull, after a change notification" } }
                            tr { td { class: "font-medium", "Change tracking" } td { "entryCSN, contextCSN" } td { "Changelog and CSNs" } td { "USNs and the up-to-dateness vector" } }
                            tr { td { class: "font-medium", "Set up with" } td { "cn=config LDIF" } td { "dsconf ... replication enable, repl-agmt create, or Cockpit" } td { "Automatic: the KCC builds the links; sites and site links steer them" } }
                            tr { td { class: "font-medium", "Check with" } td { "contextCSN, the sync log level" } td { "dsconf ... repl-agmt status, Cockpit" } td { "repadmin /replsummary, repadmin /showrepl" } }
                        }
                    }
                    p { class: INFO_PARA_CLASS,
                        "In Active Directory, replication inside a site follows within seconds of a change. Between sites it runs on the site link's schedule, by default every 180 minutes."
                    }
                }
            }
        }
    }
}
