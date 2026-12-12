//! The Concept page's LDAP performance tile: what makes a directory fast or
//! slow, how to measure it, and what to tune. Mentions openldap.nix's
//! indexes and log level; change them together.
use super::tile::{Tile, H4, PRE};
use crate::app::Route;
use crate::components::{WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;

const COLS: &str = "gap-x-8 lg:columns-3 [&_h4]:break-after-avoid [&_pre]:break-inside-avoid [&_p]:break-inside-avoid";

/// Real lines from this server's log (olcLogLevel stats), 2026-12-12.
const LOG_EXAMPLE: &str = "conn=1372 op=4 SEARCH RESULT tag=101 err=0
    qtime=0.000085 etime=0.002552 nentries=1";

const INDEXES: &str = "olcDbIndex: objectClass eq
olcDbIndex: uid eq
olcDbIndex: cn eq
olcDbIndex: member eq
olcDbIndex: memberOf eq
olcDbIndex: entryUUID eq";

const DEFAULTS: &str = "olcThreads      16        worker threads
olcSizeLimit    500       entries per search
olcTimeLimit    3600      seconds per search
olcDbMaxSize    10485760  bytes the mdb file may grow to
olcIdleTimeout  0         idle connections kept for ever";

#[component]
pub(super) fn PerformanceTile() -> Element {
    rsx! {
        Tile {
            title: "LDAP performance", to: Route::ConceptPerformance {},
            summary: "Directories are built to answer reads fast. What keeps them fast: indexes, enough memory, cheap binds, and searches that ask for little.".to_string(),
            wide: true,
            div { class: COLS,
                h4 { class: H4, "What a directory is built for" }
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "LDAP is made for many small reads and few writes: look up a user, check a password, list a group. A well-set-up OpenLDAP answers such a search in well under a millisecond and tens of thousands per second on one machine. When it is slow, it is nearly always one of the causes below, not the server."
                }
                h4 { class: H4, "Indexes" }
                p { class: INFO_PARA_CLASS,
                    "The largest single factor. A filter on an indexed attribute goes straight to the matching entries; on an unindexed one slapd reads every entry in the database and tests each. Index the attributes clients filter on - uid, mail, member - with the kind of match they use: eq for =, pres for =*, sub for substrings, approx for ~=."
                }
                p { class: INFO_PARA_CLASS,
                    "slapd logs a search on an unindexed attribute, as \"<= mdb_equality_candidates: (mail) not indexed\" - the cue to add one. This server's, in openldap.nix:"
                }
                pre { class: PRE, "{INDEXES}" }
                p { class: INFO_PARA_CLASS,
                    "Each index costs disk and slows writes a little. After adding one to a database that has data, slapindex builds it (slapd stopped), or OpenLDAP builds it in the background."
                }
                h4 { class: H4, "Memory" }
                p { class: INFO_PARA_CLASS,
                    "back-mdb maps its database file into memory and lets the operating system cache it: there is no cache size to tune. Give the machine enough free RAM to hold data.mdb and it is read from memory; less, and every miss is a disk read. olcDbMaxSize is only the most the file may grow to - set it well above the data, since a full database refuses writes."
                }
                h4 { class: H4, "Binds and connections" }
                p { class: INFO_PARA_CLASS,
                    "A bind with a slow password hash such as Argon2 costs tens of milliseconds by design. A client that opens a connection and binds for every request pays that, plus TCP and TLS setup, each time; one that keeps its connection pays once. Connection reuse is often worth more than any server setting."
                }
                h4 { class: H4, "The searches themselves" }
                p { class: INFO_PARA_CLASS,
                    "Ask for the attributes needed, not all of them; use the narrowest base and scope; avoid substring filters that start with a wildcard (cn=*son), which sub indexes cannot help with; page large results (paged results control) instead of raising the size limit. Every overlay and access rule adds a little work per entry, the memberof and refint overlays to every write."
                }
                h4 { class: H4, "Measuring" }
                p { class: INFO_PARA_CLASS,
                    "With olcLogLevel stats, the level this server uses, every result line gives qtime - time waiting for a thread - and etime - total time - in seconds, plus the entries returned:"
                }
                pre { class: PRE, "{LOG_EXAMPLE}" }
                p { class: INFO_PARA_CLASS,
                    "A slow etime with a large nentries is a search asking for too much; a large qtime means all threads are busy. The cn=Monitor database counts operations, connections and threads live. Avoid loud log levels such as acl or trace in normal running: logging itself costs."
                }
                h4 { class: H4, "Defaults worth knowing" }
                pre { class: PRE, "{DEFAULTS}" }
                p { class: INFO_PARA_CLASS,
                    "More threads help only while the machine has idle cores and qtime is high. When one server is not enough, replicas spread the reads - see Distributed directories."
                }
                p { class: INFO_PARA_CLASS,
                    a { class: "link link-primary", href: "https://www.openldap.org/doc/admin26/tuning.html", target: "_blank", rel: "noopener noreferrer",
                        "OpenLDAP Admin Guide: tuning - indexes, memory and threads"
                    }
                }
            }
            WhereToFind { topic: "performance" }
        }
    }
}
