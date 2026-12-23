//! The diagrams of the 389 DS page's two tool tiles: how Apache Directory
//! Studio talks to a 389 DS instance, and how the web console reaches it
//! through Cockpit. Every linked word opens its own modal. They describe
//! the programs in general, not a machine read live.
use crate::components::{InfoButton, InfoModal, INFO_PARA_CLASS};
use dioxus::prelude::*;

/// What a link in a diagram opens: a title and a short body.
#[derive(PartialEq)]
pub struct Term {
    title: &'static str,
    body: &'static str,
}

/// A line of text inside a box; a link when it has a term.
#[derive(PartialEq)]
struct Line(&'static str, Option<&'static Term>);

/// A box with a heading (a link when it has a term) and lines under it.
#[derive(PartialEq)]
struct Node {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    title: &'static str,
    term: Option<&'static Term>,
    lines: &'static [Line],
}

/// A connector through points, with an arrowhead at the end.
#[derive(PartialEq)]
struct Arrow {
    points: &'static [(f64, f64)],
    dir: char,
}

/// A label beside a connector; a link when it has a term.
#[derive(PartialEq)]
struct Label {
    x: f64,
    y: f64,
    text: &'static str,
    term: Option<&'static Term>,
    middle: bool,
}

/// A dashed frame with a caption: a machine or a container.
#[derive(PartialEq)]
struct Frame {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    caption: &'static str,
}

#[derive(PartialEq)]
struct Drawing {
    w: f64,
    h: f64,
    aria: &'static str,
    frames: &'static [Frame],
    nodes: &'static [Node],
    arrows: &'static [Arrow],
    labels: &'static [Label],
}

const LINK: &str = "fill-primary cursor-pointer";

fn head(x: f64, y: f64, dir: char) -> String {
    let (a, b) = match dir {
        'r' => ((x - 9.0, y - 4.5), (x - 9.0, y + 4.5)),
        'l' => ((x + 9.0, y - 4.5), (x + 9.0, y + 4.5)),
        'u' => ((x - 4.5, y + 9.0), (x + 4.5, y + 9.0)),
        _ => ((x - 4.5, y - 9.0), (x + 4.5, y - 9.0)),
    };
    format!("{x},{y} {},{} {},{}", a.0, a.1, b.0, b.1)
}

/// Draws a Drawing; a click on a linked word opens its term's modal over
/// the diagram's own.
#[component]
fn Draw(d: &'static Drawing) -> Element {
    let mut open = use_signal(|| None::<&'static Term>);
    rsx! {
        div { class: "mx-auto w-full", style: "max-width: calc((100vh - 13rem) * {d.w} / {d.h})",
            svg {
                view_box: "0 0 {d.w} {d.h}",
                class: "block h-auto w-full",
                role: "img",
                "aria-label": d.aria,
                for (i , f) in d.frames.iter().enumerate() {
                    g { key: "f{i}",
                        rect {
                            x: "{f.x}", y: "{f.y}", width: "{f.w}", height: "{f.h}", rx: "10",
                            class: "fill-base-200/40 stroke-base-content/30",
                            stroke_width: "1.2", stroke_dasharray: "6 4",
                        }
                        text { x: "{f.x + 14.0}", y: "{f.y + 24.0}", font_size: "14", font_weight: "600", class: "fill-base-content",
                            "{f.caption}"
                        }
                    }
                }
                for (i , a) in d.arrows.iter().enumerate() {
                    {
                        let path = a.points.iter().map(|(x, y)| format!("{x},{y}")).collect::<Vec<_>>().join(" ");
                        let (tx, ty) = *a.points.last().unwrap_or(&(0.0, 0.0));
                        rsx! {
                            g { key: "a{i}",
                                polyline { points: "{path}", fill: "none", class: "stroke-base-content/60", stroke_width: "1.5" }
                                polygon { points: head(tx, ty, a.dir), class: "fill-base-content/60" }
                            }
                        }
                    }
                }
                for (i , n) in d.nodes.iter().enumerate() {
                    g { key: "n{i}",
                        rect {
                            x: "{n.x}", y: "{n.y}", width: "{n.w}", height: "{n.h}", rx: "8",
                            class: "fill-base-100 stroke-base-content/30",
                            stroke_width: "1",
                        }
                        match n.term {
                            Some(t) => rsx! {
                                g { onclick: move |_| open.set(Some(t)),
                                    rect { x: "{n.x + 4.0}", y: "{n.y + 5.0}", width: "{n.w - 8.0}", height: "24", fill: "transparent", class: "cursor-pointer" }
                                    text { x: "{n.x + 10.0}", y: "{n.y + 22.0}", font_size: "13", font_weight: "600", class: LINK, text_decoration: "underline",
                                        "{n.title}"
                                    }
                                }
                            },
                            None => rsx! {
                                text { x: "{n.x + 10.0}", y: "{n.y + 22.0}", font_size: "13", font_weight: "600", class: "text-red-orange", fill: "currentColor",
                                    "{n.title}"
                                }
                            },
                        }
                        for (j , Line(s , t)) in n.lines.iter().enumerate() {
                            {
                                let y = n.y + 44.0 + j as f64 * 19.0;
                                match t {
                                    Some(t) => rsx! {
                                        g { key: "l{j}", onclick: move |_| open.set(Some(*t)),
                                            rect { x: "{n.x + 4.0}", y: "{y - 14.0}", width: "{n.w - 8.0}", height: "19", fill: "transparent", class: "cursor-pointer" }
                                            text { x: "{n.x + 10.0}", y: "{y}", font_size: "12", class: LINK, text_decoration: "underline", "{s}" }
                                        }
                                    },
                                    None => rsx! {
                                        text { key: "l{j}", x: "{n.x + 10.0}", y: "{y}", font_size: "12", class: "fill-base-content/80", "{s}" }
                                    },
                                }
                            }
                        }
                    }
                }
                for (i , l) in d.labels.iter().enumerate() {
                    {
                        let width = l.text.chars().count() as f64 * 6.2;
                        let left = if l.middle { l.x - width / 2.0 } else { l.x };
                        let anchor = if l.middle { "middle" } else { "start" };
                        match l.term {
                            Some(t) => rsx! {
                                g { key: "t{i}", onclick: move |_| open.set(Some(t)),
                                    rect { x: "{left - 3.0}", y: "{l.y - 13.0}", width: "{width + 6.0}", height: "18", fill: "transparent", class: "cursor-pointer" }
                                    text { x: "{l.x}", y: "{l.y}", font_size: "11.5", text_anchor: anchor, class: LINK, text_decoration: "underline", "{l.text}" }
                                }
                            },
                            None => rsx! {
                                text { key: "t{i}", x: "{l.x}", y: "{l.y}", font_size: "11.5", text_anchor: anchor, class: "fill-base-content/70", "{l.text}" }
                            },
                        }
                    }
                }
            }
        }
        if let Some(t) = open() {
            InfoModal { title: t.title.to_string(), body: t.body.to_string(), onclose: move |_| open.set(None) }
        }
    }
}

// ---- Terms shared by both diagrams ----

static DM: Term = Term {
    title: "cn=Directory Manager",
    body: "389 DS's root account, set when the instance is created. It is not an entry in the tree and no aci applies to it: it may read and change everything, cn=config included. Use it to administer; give applications their own accounts.",
};
static DSE_LDIF: Term = Term {
    title: "dse.ldif",
    body: "The file that holds cn=config, in /etc/dirsrv/slapd-NAME. The server reads it at start and writes it back after every change made over LDAP. Edit it by hand only while the instance is stopped.",
};
static DSCTL: Term = Term {
    title: "dsctl",
    body: "The command that runs an instance from its own machine, as root: start, stop, restart, status, backups (db2bak, bak2db), and LDIF import and export while the instance is stopped. Part of lib389, like dsconf.",
};
static LDAPI: Term = Term {
    title: "The ldapi socket",
    body: "An LDAP socket file, /run/slapd-NAME.socket, reachable only on the machine itself. 389 DS's autobind maps root's connection onto cn=Directory Manager, so the console's commands need no password: being root is the login.",
};

// ---- Apache Directory Studio ----

static CONNECTIONS: Term = Term {
    title: "Connections view",
    body: "Studio's list of saved servers, bottom left. Each connection holds a host, a port, an encryption method and a bind DN; New Connection... starts the wizard. Double-click one to connect, and its tree opens in the LDAP Browser.",
};
static BROWSER: Term = Term {
    title: "LDAP Browser",
    body: "The tree of the connected server, top left: the Root DSE, then each suffix with its entries below. Selecting an entry opens it in the Entry editor; right-click offers new entry, delete, export and a search from there.",
};
static ENTRY_EDITOR: Term = Term {
    title: "Entry editor",
    body: "Shows one entry as attribute and value rows. Values are edited in place, with a dialog suited to the attribute's syntax - a hashing dialog for userPassword, a DN picker for member. Each change is sent at once as an LDAP modify.",
};
static SCHEMA_BROWSER: Term = Term {
    title: "Schema browser",
    body: "Reads the server's schema from cn=schema and lists its object classes, attribute types, syntaxes and matching rules, with what each requires and allows. Studio uses the same schema to offer only valid attributes while you edit.",
};
static LDIF: Term = Term {
    title: "LDIF import and export",
    body: "LDIF is the text format for entries and changes. Studio exports a subtree or a search result to an .ldif file, imports one, and has an editor that checks the syntax and can run the file against the connection.",
};
static SEARCH: Term = Term {
    title: "Search",
    body: "A search is a base DN, a scope - one entry, one level, or the whole subtree - and a filter such as (uid=jdoe). Studio keeps saved searches under the connection; results open as a list of entries.",
};
static WORKSPACE: Term = Term {
    title: "The workspace",
    body: "Studio keeps its settings and connections in a workspace folder, ~/.ApacheDirectoryStudio by default, the connections in connections.xml. With Save password on, the password is kept there as plain text.",
};
static PORT: Term = Term {
    title: "389 DS's LDAP port",
    body: "389 DS listens for LDAP on 389 by default. When OpenLDAP already has 389 on the same machine, 389 DS moves, commonly to 3389 and to 3636 for LDAPS. The instance's nsslapd-port and nsslapd-secureport hold them.",
};
static TLS: Term = Term {
    title: "StartTLS and LDAPS",
    body: "StartTLS upgrades a connection on the LDAP port to TLS; LDAPS speaks TLS from the first byte, on its own port (636, or 3636). 389 DS's certificate is in the instance's NSS database. Studio 2.0.0-M17 cannot use TLS 1.3: see the GUI page's first-start steps.",
};
static OPERATIONS: Term = Term {
    title: "LDAP operations",
    body: "Everything Studio does is ordinary LDAP: search to read, add for a new entry, modify for changed values, delete, and modrdn to rename or move. The server runs each through access control and its plugins before the data changes.",
};
static RESULT_CODES: Term = Term {
    title: "Result codes",
    body: "Every reply carries a result code: 0 success, 32 noSuchObject, 49 invalidCredentials, 50 insufficientAccessRights, 65 objectClassViolation. Studio shows the code and the server's message in its error dialog.",
};
static TRUST: Term = Term {
    title: "Java's trust store",
    body: "Studio runs on Java and trusts the certificate authorities in Java's own store, not the system's. A certificate from an unknown CA brings the Certificate Trust dialog; Always trust this certificate keeps it in Studio's workspace.",
};
static ROOT_DSE: Term = Term {
    title: "Root DSE",
    body: "The entry with the empty DN: the server's description of itself. namingContexts lists the suffixes; supportedControl, supportedSASLMechanisms and vendorVersion say what it can do. Studio reads it first, to find the trees to show.",
};
static SUFFIX: Term = Term {
    title: "Suffix",
    body: "The DN at the top of one tree of entries, such as dc=example,dc=com. Each suffix has its own database - userRoot for the first one - and an instance can hold several.",
};
static ACI: Term = Term {
    title: "aci attributes",
    body: "389 DS keeps its access rules in aci attributes on the entries they protect, inherited by everything below. Studio shows them like any attribute and has an ACI editor for them. Deny beats allow; Directory Manager bypasses them.",
};
static SCHEMA: Term = Term {
    title: "cn=schema",
    body: "Publishes the object classes and attribute types the server knows. 389 DS loads them from the files in the instance's schema folder; ones added over LDAP are written to 99user.ldif.",
};
static CN_CONFIG: Term = Term {
    title: "cn=config",
    body: "389 DS's configuration as entries: the server's settings, with plugins, databases, replication and TLS below it. Attributes start with nsslapd-. Only Directory Manager, or an account given rights, may read it.",
};
static MONITOR: Term = Term {
    title: "cn=monitor",
    body: "Live counters as entries: connections, operations, threads, and for each database its cache hits. Read-only; the web console's Monitoring tab shows the same numbers.",
};

static STUDIO: Drawing = Drawing {
    w: 1200.0,
    h: 470.0,
    aria: "Apache Directory Studio on the desktop connects over LDAP to the 389 DS instance, binds, sends searches and changes, and reads entries, schema, configuration and counters",
    frames: &[],
    nodes: &[
        Node {
            x: 10.0,
            y: 40.0,
            w: 300.0,
            h: 300.0,
            title: "Apache Directory Studio",
            term: None,
            lines: &[
                Line("a Java program on your desktop", None),
                Line("", None),
                Line("Connections view: saved servers", Some(&CONNECTIONS)),
                Line("LDAP Browser: the tree", Some(&BROWSER)),
                Line("Entry editor: one entry", Some(&ENTRY_EDITOR)),
                Line("Schema browser", Some(&SCHEMA_BROWSER)),
                Line("LDIF import and export", Some(&LDIF)),
                Line("Search: base, scope, filter", Some(&SEARCH)),
                Line("", None),
                Line("workspace: connections.xml", Some(&WORKSPACE)),
            ],
        },
        Node {
            x: 760.0,
            y: 40.0,
            w: 430.0,
            h: 300.0,
            title: "ns-slapd: one 389 DS instance",
            term: None,
            lines: &[
                Line("Root DSE: namingContexts, what it supports", Some(&ROOT_DSE)),
                Line("suffix dc=…: your entries", Some(&SUFFIX)),
                Line("aci attributes: who may do what", Some(&ACI)),
                Line("cn=schema: object classes, attributes", Some(&SCHEMA)),
                Line("cn=config: the nsslapd- settings", Some(&CN_CONFIG)),
                Line("its file: dse.ldif", Some(&DSE_LDIF)),
                Line("cn=monitor: live counters", Some(&MONITOR)),
                Line("", None),
                Line("cn=Directory Manager: the root account", Some(&DM)),
            ],
        },
        Node {
            x: 10.0,
            y: 370.0,
            w: 300.0,
            h: 80.0,
            title: "Java's trust store",
            term: Some(&TRUST),
            lines: &[Line("the Certificate Trust dialog for", None), Line("a CA Java does not know", None)],
        },
        Node {
            x: 760.0,
            y: 370.0,
            w: 430.0,
            h: 80.0,
            title: "Not over LDAP: on the server's machine",
            term: None,
            lines: &[
                Line("start, stop, back up: dsctl", Some(&DSCTL)),
                Line("new instances, replication set-up: the web console", None),
            ],
        },
    ],
    arrows: &[
        Arrow { points: &[(310.0, 100.0), (758.0, 100.0)], dir: 'r' },
        Arrow { points: &[(310.0, 150.0), (758.0, 150.0)], dir: 'r' },
        Arrow { points: &[(310.0, 200.0), (758.0, 200.0)], dir: 'r' },
        Arrow { points: &[(310.0, 250.0), (758.0, 250.0)], dir: 'r' },
        Arrow { points: &[(760.0, 300.0), (312.0, 300.0)], dir: 'l' },
        Arrow { points: &[(160.0, 340.0), (160.0, 368.0)], dir: 'd' },
    ],
    labels: &[
        Label { x: 535.0, y: 92.0, text: "1 · connect: TCP to port 389, or 3389", term: Some(&PORT), middle: true },
        Label { x: 535.0, y: 142.0, text: "2 · StartTLS, or LDAPS on 636 / 3636", term: Some(&TLS), middle: true },
        Label { x: 535.0, y: 192.0, text: "3 · bind: cn=Directory Manager and its password", term: Some(&DM), middle: true },
        Label { x: 535.0, y: 242.0, text: "4 · search, add, modify, delete, modrdn", term: Some(&OPERATIONS), middle: true },
        Label { x: 535.0, y: 292.0, text: "entries back, and a result code", term: Some(&RESULT_CODES), middle: true },
        Label {
            x: 168.0,
            y: 359.0, text: "checks the server's certificate", term: None, middle: false },
    ],
};

#[component]
pub fn StudioDiagram() -> Element {
    rsx! {
        InfoButton { title: "How Apache Directory Studio works with 389 DS", label: "diagram", wide: true,
            p { class: "mb-3 text-sm text-base-content/80",
                "Studio is an LDAP client: everything it shows comes from the instance over one LDAP connection, and every edit goes back as an LDAP operation. Blue items open what they are."
            }
            Draw { d: &STUDIO }
            p { class: INFO_PARA_CLASS,
                "The steps are numbered in the order they happen on a connect. Studio never touches the server's files or service: what needs the machine itself is dsctl or the web console."
            }
        }
    }
}

// ---- The 389 DS web console ----

static PLUGIN: Term = Term {
    title: "cockpit-389-ds",
    body: "The 389 DS plugin for Cockpit: pages written in JavaScript that appear in Cockpit's menu as 389 Directory Server. They run in your browser and act by asking the bridge on the server to run dsconf, dsctl, dscreate and dsidm - always as root.",
};
static PORT_9090: Term = Term {
    title: "HTTPS on port 9090",
    body: "Cockpit's only port. The login, the pages, and the messages to the bridge over a WebSocket all go through it. Its certificate decides whether the browser shows the page as secure.",
};
static COCKPIT_TLS: Term = Term {
    title: "cockpit-tls",
    body: "Cockpit's TLS front end. It holds the certificate - the last .cert file in /etc/cockpit/ws-certs.d, with its .key - decrypts the connection and hands it to cockpit-ws. With no certificate there, Cockpit makes a self-signed one.",
};
static COCKPIT_WS: Term = Term {
    title: "cockpit-ws",
    body: "Cockpit's web server. It serves the pages, has cockpit-session log you in, and then passes messages between your browser and the bridge. It runs as an unprivileged system user.",
};
static PAM: Term = Term {
    title: "PAM",
    body: "Pluggable Authentication Modules, the system's login check. cockpit-session hands your user name and password to PAM's cockpit service - the same kind of check a console login does - so an account that cannot log in to the machine cannot log in to Cockpit.",
};
static BRIDGE: Term = Term {
    title: "cockpit-bridge",
    body: "The process that does the work, running as the logged-in user: it reads files, starts commands and talks to systemd and D-Bus for the pages. With administrative access a second bridge runs as root.",
};
static DBUS: Term = Term {
    title: "D-Bus: the system's message bus",
    body: "How programs on one machine call each other's services: a service registers a name on the system bus, such as org.freedesktop.systemd1, and others send it method calls; a policy says who may call what. systemd is driven over it - starting, stopping and reading the state of units - and so are logind, hostnamed, timedated and NetworkManager. The bridge uses it for Cockpit's system pages, such as Services, where dirsrv@NAME shows as a unit. busctl list shows the names on the bus. Windows has no D-Bus: services there are reached through the Service Control Manager and WMI.",
};
static SUDO: Term = Term {
    title: "Administrative access",
    body: "Cockpit's switch for root: it starts a root bridge through sudo, with your password. The account must be allowed sudo - on Fedora, a member of wheel. The 389 DS plugin marks every command as needing it, so without it the plugin shows no instances.",
};
static LIB389: Term = Term {
    title: "lib389",
    body: "389 DS's Python administration library. dsconf, dsctl, dscreate and dsidm are built on it. The web console only runs these commands and shows their JSON output, so anything it does can be done the same way in a terminal.",
};
static DSCONF: Term = Term {
    title: "dsconf",
    body: "Changes a running instance's settings: suffixes, backends, plugins, replication, TLS, password policy, logging. It connects to the instance over LDAP; the console uses the ldapi socket, with -j for JSON output.",
};
static DSCREATE: Term = Term {
    title: "dscreate",
    body: "Creates a new instance, from a template file or interactively: its name, ports, Directory Manager password and first suffix. It makes /etc/dirsrv/slapd-NAME, the databases, and the systemd instance dirsrv@NAME.",
};
static DSIDM: Term = Term {
    title: "dsidm",
    body: "Manages the identities in a suffix: users, groups, organisational units, POSIX accounts and password resets. It works on entries, not on configuration.",
};
static DIRSRV_UNIT: Term = Term {
    title: "dirsrv@NAME.service",
    body: "The systemd unit of one instance, named after it - dirsrv@localhost for an instance called localhost. dsctl start and stop call systemctl on it; enabling it starts the instance at boot.",
};
static DB_DIR: Term = Term {
    title: "/var/lib/dirsrv",
    body: "The instance's databases - one per suffix, LMDB or Berkeley DB - and its changelog, in /var/lib/dirsrv/slapd-NAME. Back them up with dsctl db2bak, not by copying the files while the server runs.",
};
static LOGS: Term = Term {
    title: "/var/log/dirsrv",
    body: "access (every connection and operation), errors (start-up, warnings, plugin messages) and audit when it is on, in /var/log/dirsrv/slapd-NAME. The console shows them under Monitoring; their levels are set with dsconf.",
};

static CONSOLE: Drawing = Drawing {
    w: 1300.0,
    h: 520.0,
    aria: "The browser runs the 389 DS plugin and talks HTTPS to Cockpit on the server's machine; cockpit-session logs in through PAM, cockpit-bridge runs as root through sudo, and runs dsconf, dsctl, dscreate and dsidm, which reach ns-slapd over the ldapi socket and systemd",
    frames: &[Frame { x: 255.0, y: 10.0, w: 1035.0, h: 500.0, caption: "The server's machine - or its container" }],
    nodes: &[
        Node {
            x: 10.0,
            y: 60.0,
            w: 200.0,
            h: 150.0,
            title: "Your browser",
            term: None,
            lines: &[
                Line("Cockpit's pages and the", None),
                Line("389 DS plugin", Some(&PLUGIN)),
                Line("run here as JavaScript;", None),
                Line("each action is a message", None),
                Line("for the bridge", None),
            ],
        },
        Node {
            x: 290.0,
            y: 60.0,
            w: 230.0,
            h: 150.0,
            title: "Cockpit",
            term: None,
            lines: &[
                Line("cockpit-tls: the certificate", Some(&COCKPIT_TLS)),
                Line("cockpit-ws: the web server", Some(&COCKPIT_WS)),
                Line("serves the pages, passes", None),
                Line("the messages on", None),
            ],
        },
        Node {
            x: 570.0,
            y: 60.0,
            w: 220.0,
            h: 150.0,
            title: "cockpit-session",
            term: None,
            lines: &[
                Line("PAM checks your login", Some(&PAM)),
                Line("then starts the bridge", None),
                Line("as that user", None),
            ],
        },
        Node {
            x: 850.0,
            y: 60.0,
            w: 420.0,
            h: 150.0,
            title: "cockpit-bridge",
            term: Some(&BRIDGE),
            lines: &[
                Line("runs what the pages ask for: files,", None),
                Line("commands, systemd and", None),
                Line("D-Bus: the system's message bus", Some(&DBUS)),
                Line("administrative access: a second bridge,", Some(&SUDO)),
                Line("as root, through sudo", Some(&SUDO)),
            ],
        },
        Node {
            x: 290.0,
            y: 300.0,
            w: 200.0,
            h: 170.0,
            title: "systemd",
            term: None,
            lines: &[
                Line("dirsrv@NAME.service", Some(&DIRSRV_UNIT)),
                Line("starts and stops", None),
                Line("the instance", None),
            ],
        },
        Node {
            x: 570.0,
            y: 300.0,
            w: 300.0,
            h: 170.0,
            title: "ns-slapd: the instance",
            term: None,
            lines: &[
                Line("ldapi socket: root becomes", Some(&LDAPI)),
                Line("cn=Directory Manager", Some(&DM)),
                Line("dse.ldif: its configuration", Some(&DSE_LDIF)),
                Line("/var/lib/dirsrv: the databases", Some(&DB_DIR)),
                Line("/var/log/dirsrv: access, errors", Some(&LOGS)),
            ],
        },
        Node {
            x: 970.0,
            y: 300.0,
            w: 300.0,
            h: 170.0,
            title: "lib389 tools, run as root",
            term: Some(&LIB389),
            lines: &[
                Line("dsconf: change settings", Some(&DSCONF)),
                Line("dsctl: start, stop, back up", Some(&DSCTL)),
                Line("dscreate: new instances", Some(&DSCREATE)),
                Line("dsidm: users and groups", Some(&DSIDM)),
            ],
        },
    ],
    arrows: &[
        Arrow { points: &[(210.0, 135.0), (288.0, 135.0)], dir: 'r' },
        Arrow { points: &[(520.0, 135.0), (568.0, 135.0)], dir: 'r' },
        Arrow { points: &[(790.0, 135.0), (848.0, 135.0)], dir: 'r' },
        Arrow { points: &[(1120.0, 210.0), (1120.0, 298.0)], dir: 'd' },
        Arrow { points: &[(970.0, 360.0), (872.0, 360.0)], dir: 'l' },
        Arrow { points: &[(490.0, 385.0), (568.0, 385.0)], dir: 'r' },
        Arrow { points: &[(1120.0, 470.0), (1120.0, 495.0), (390.0, 495.0), (390.0, 472.0)], dir: 'u' },
    ],
    labels: &[
        Label { x: 232.0, y: 127.0, text: "HTTPS", term: Some(&PORT_9090), middle: true },
        Label { x: 232.0, y: 152.0, text: ":9090", term: Some(&PORT_9090), middle: true },
        Label { x: 820.0, y: 127.0, text: "login", term: None, middle: true },
        Label { x: 1128.0, y: 250.0, text: "runs the commands,", term: None, middle: false },
        Label { x: 1128.0, y: 265.0, text: "reads their JSON", term: None, middle: false },
        Label { x: 920.0, y: 352.0, text: "over ldapi", term: Some(&LDAPI), middle: true },
        Label { x: 529.0, y: 377.0, text: "starts", term: None, middle: true },
        Label { x: 755.0, y: 489.0, text: "dsctl start, stop: systemctl on the unit", term: Some(&DIRSRV_UNIT), middle: true },
    ],
};

#[component]
pub fn ConsoleDiagram() -> Element {
    rsx! {
        InfoButton { title: "How the 389 DS web console reaches the server", label: "diagram", wide: true,
            p { class: "mb-3 text-sm text-base-content/80",
                "The console is pages in your browser; the work happens on the server's machine, where Cockpit runs 389 DS's own command-line tools as root. Blue items open what they are."
            }
            Draw { d: &CONSOLE }
            p { class: INFO_PARA_CLASS,
                "This is why the console must run on the machine - or in the container - that holds the instance: its tools reach the instance through a local socket and the local systemd, never over the network."
            }
        }
    }
}
