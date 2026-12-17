//! GUI: graphical programs for browsing and editing an LDAP directory -
//! the windowed counterparts of the ldap* commands. NixOS package names
//! were checked against nixpkgs on this machine (2026-12-12), Debian/
//! Ubuntu and Fedora names against their package search sites the same
//! day; Apache Directory Studio's were not looked up there.
use super::tile::H4;
use crate::api::{self, GuiProgram};
use crate::components::{InfoButton, INFO_PARA_CLASS, NOTE_CLASS};
use dioxus::prelude::*;

#[derive(PartialEq)]
pub struct Program {
    /// The backend's id for it (backend: gui.rs).
    id: &'static str,
    name: &'static str,
    /// Its download or home page, linked when it cannot start here.
    site: &'static str,
    /// One line, beside the link.
    what: &'static str,
    about: &'static str,
    runs_on: &'static str,
    good_for: &'static str,
    /// NixOS, Debian/Ubuntu, Fedora, Windows.
    install: [&'static str; 4],
    /// What to do the first time it starts, step by step; empty for none.
    first_start: &'static [&'static str],
}

const DESKTOP: [Program; 5] = [
    Program {
        id: "directory-studio",
        name: "Apache Directory Studio",
        site: "https://directory.apache.org/studio/downloads.html",
        what: "the most complete LDAP desktop client: browse, edit, schema, LDIF",
        about: "An Eclipse-based client from the Apache Directory project. Browses the tree, edits entries with a form per attribute syntax, runs searches, imports and exports LDIF and DSML, and shows the server's schema. cn=config and cn=Monitor appear in its tree like any other when the login may read them. Works with any LDAP server, Active Directory included.",
        runs_on: "Linux, Windows, macOS; needs Java 11 or later. The latest release, 2.0.0-M17 (2021), cannot use TLS 1.3 - see First start",
        good_for: "day-to-day editing, reading the schema, LDIF import and export",
        install: [
            "pkgs.apache-directory-studio, wrapped to disable TLS 1.3 (First start, step 3)",
            "not packaged: the download from directory.apache.org/studio",
            "not packaged: the download from directory.apache.org/studio",
            "the ldap installer: tick Apache Directory Studio (with its own Java); or the download from directory.apache.org/studio",
        ],
        first_start: &[
            "On a new workspace a Welcome tab fills the window, and may be blank: close it with the x on its tab. Under it is the LDAP perspective - LDAP Browser view top left, Connections view bottom left, its tab so narrow it may read Conne. If something else shows: Window > Open Perspective > Other... > LDAP.",
            "Start the New Connection wizard: the New Connection... button, first in the Connections view's toolbar.",
            "Studio 2.0.0-M17 loses replies over TLS 1.3 (DIRSTUDIO-1287, fixed in no release yet): slapd answers, Studio waits 30 s and reports ERR_04169 response queue emptied - even when the password was right. Start it with TLS 1.3 disabled for Studio alone: JDK_JAVA_OPTIONS=-Djava.security.properties=FILE, where FILE sets jdk.tls.disabledAlgorithms to the JDK's default list with TLSv1.3 added. It then uses TLS 1.2. -Djdk.tls.client.protocols=TLSv1.2 does not help: Studio overrides it.",
            "Network Parameter page: a Connection name, the server's Hostname - the name its certificate carries, and one the server listens on - and an Encryption method: No encryption, Use SSL encryption (ldaps://) or Use StartTLS extension. Port stays 389 whatever you choose: set 636 for ldaps://. Read-Only blocks every change, a safe way to look around. Check Network Parameter, then Next.",
            "A Certificate Trust dialog appears when Java cannot validate the server's certificate, as with a self-signed one or a local CA ('the issuer certificate is unknown'). Don't trust this certificate is preselected: pick Always trust this certificate (View Certificate... first, to check it), then OK. The attempt the dialog interrupted fails with a TLS handshake error; the next one goes through.",
            "Authentication page: Simple Authentication is preselected. Bind DN or user and Bind password of an account allowed to write - the database's olcRootDN only if it has an olcRootPW. A root DN like gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth is root over the local socket and has no password: make a separate account for Studio. A wrong password shows LDAP result code 49 - invalidCredentials. No Authentication is anonymous and sees only what the access rules give anonymous.",
            "Save password is on and keeps the password as plain text in the workspace's connections.xml: turn it off to be asked at each connect. Check Authentication, then Finish - the Browser Options and Edit Options pages after it can stay as they are (Get base DNs from Root DSE on; Count Limit 1000 caps one view).",
            "The connection opens: the LDAP Browser view shows the DIT, the Root DSE and the server's trees under it; select an entry to edit it in the Entry editor. A DIT with only the Root DSE means the login may read nothing else.",
            "Studio's methods are No Authentication, Simple, DIGEST-MD5, CRAM-MD5 and GSSAPI - no SASL EXTERNAL and no ldapi://. What only root over the local socket may do, such as changing cn=config, stays with sudo ldapmodify -Y EXTERNAL -H ldapi:///.",
        ],
    },
    Program {
        id: "jxplorer",
        name: "JXplorer",
        site: "https://jxplorer.org/",
        what: "a lighter Java browser and editor",
        about: "A plain Java LDAP browser: tree on the left, entry on the right, as a table or an HTML form. Searches, LDIF import and export, SSL and SASL binds. Smaller and quicker to start than Directory Studio, with fewer tools around the schema.",
        runs_on: "Linux, Windows, macOS; needs Java",
        good_for: "a quick look at a tree and simple edits",
        install: [
            "pkgs.jxplorer",
            "jxplorer",
            "not packaged: the download from jxplorer.org",
            "the ldap installer: tick JXplorer and LDAP Admin (with Java); or the installer from jxplorer.org",
        ],
        first_start: &[],
    },
    Program {
        id: "ldap-admin",
        name: "LDAP Admin",
        site: "http://www.ldapadmin.org/download/ldapadmin.html",
        what: "a small Windows client, free and open source",
        about: "A Windows program for browsing and editing LDAP directories, with helpers for Unix accounts and groups, Samba accounts and mail attributes, a schema viewer and LDIF export. Runs under Wine on Linux.",
        runs_on: "Windows",
        good_for: "managing POSIX and Samba users from a Windows desk",
        install: [
            "-",
            "-",
            "-",
            "the ldap installer: tick JXplorer and LDAP Admin; or the download from ldapadmin.org",
        ],
        first_start: &[],
    },
    Program {
        id: "ldp",
        name: "Ldp",
        site: "https://learn.microsoft.com/en-us/troubleshoot/windows-server/system-management-components/remote-server-administration-tools",
        what: "Windows' own LDAP tool, low level",
        about: "ldp.exe ships with Windows Server and with the Remote Server Administration Tools. Connect, bind and run any LDAP operation by hand, with controls and extended operations; the results come back as text. Talks to any LDAP server, not only Active Directory.",
        runs_on: "Windows",
        good_for: "testing a bind or a control exactly as a program would send it",
        install: [
            "-",
            "-",
            "-",
            "ldp.exe: on Windows Server, or in RSAT: Settings > Optional features > RSAT: Active Directory Domain Services",
        ],
        first_start: &[],
    },
    Program {
        id: "adsiedit",
        name: "ADSI Edit",
        site: "https://learn.microsoft.com/en-us/troubleshoot/windows-server/system-management-components/remote-server-administration-tools",
        what: "Active Directory's raw attribute editor",
        about: "adsiedit.msc shows Active Directory's naming contexts - domain, configuration, schema - as a tree and edits any attribute of any object, past what Active Directory Users and Computers shows. The Windows counterpart of editing cn=config and the data tree directly.",
        runs_on: "Windows, against Active Directory",
        good_for: "attributes the usual Active Directory consoles hide",
        install: [
            "-",
            "-",
            "-",
            "adsiedit.msc: on a domain controller, or in RSAT",
        ],
        first_start: &[],
    },
];

const WEB: [Program; 4] = [
    Program {
        id: "phpldapadmin",
        name: "phpLDAPadmin",
        site: "https://github.com/leenooks/phpLDAPadmin",
        what: "the classic web interface: tree, entries, templates",
        about: "A PHP application served by a web server: browse the tree, create entries from templates (users, groups, organisational units), edit attributes, search, import and export LDIF. Everyone who uses it logs in to the directory as themselves, so the server's access rules apply.",
        runs_on: "any web server with PHP and its ldap extension",
        good_for: "giving several people a browser view of the directory",
        install: [
            "not in nixpkgs",
            "phpldapadmin",
            "phpldapadmin",
            "the ldap installer: tick phpLDAPadmin (with PHP; served on http://127.0.0.1:8090/)",
        ],
        first_start: &[],
    },
    Program {
        id: "lam",
        name: "LDAP Account Manager",
        site: "https://www.ldap-account-manager.org/",
        what: "a web interface for users and groups rather than raw entries",
        about: "LAM is a PHP application organised around accounts instead of the tree: Unix users and groups, Samba, mail, Kerberos, with password policies and self-service in its paid edition. It writes the attributes; you never edit LDIF.",
        runs_on: "any web server with PHP and its ldap extension",
        good_for: "running user accounts without knowing LDAP",
        install: [
            "not in nixpkgs",
            "ldap-account-manager",
            "not packaged: the RPM from ldap-account-manager.org",
            "-",
        ],
        first_start: &[],
    },
    Program {
        id: "ds389-console",
        name: "389 DS web console",
        site: "https://www.port389.org/",
        what: "389 Directory Server's own GUI, inside Cockpit",
        about: "The graphical tool of 389 Directory Server: a plugin for Cockpit, the browser-based admin tool of Fedora and RHEL. After logging in to Cockpit with administrative access, a 389 Directory Server entry manages the instances on that machine - creating them, suffixes and databases, replication, plugins, TLS, logs and monitoring - and has an LDAP browser for the entries. It works through dsconf on the same machine, so it sees instances installed there, not one running inside a container. It does not manage OpenLDAP.",
        runs_on: "Cockpit on the machine that runs the 389 DS instance",
        good_for: "running 389 DS itself, not only its entries",
        install: [
            "not in nixpkgs: Cockpit is (services.cockpit), the 389 DS plugin is not",
            "cockpit-389-ds",
            "cockpit-389-ds",
            "-",
        ],
        first_start: &[],
    },
    Program {
        id: "cockpit",
        name: "Cockpit",
        site: "https://cockpit-project.org/",
        what: "the web admin tool of the machine the directory runs on",
        about: "A browser-based admin tool for one Linux machine: services, logs, storage, networking, accounts, a terminal. Plugins add pages - the 389 DS web console is one of them, so Cockpit is the way into it. It manages the machine it runs on: when that is a container, its services and logs are the container's, not the host's. Log in with an account of that machine; Administrative access then runs privileged tasks through sudo with the same password.",
        runs_on: "the Linux machine it manages, served on port 9090",
        good_for: "looking after the server machine itself, beside the directory",
        install: [
            "services.cockpit",
            "cockpit",
            "cockpit (installed on Fedora Server)",
            "-",
        ],
        first_start: &[],
    },
];

const SYSTEMS: [&str; 4] = ["NixOS", "Debian / Ubuntu", "Fedora", "Windows"];

/// Apache Directory Studio's first start on Windows against the OpenDJ the
/// ldap installer set up: no TLS (loopback only), and its admin account.
/// Shown instead of the OpenLDAP steps when the installer set OpenDJ up.
const STUDIO_OPENDJ: [&str; 6] = [
    "Start it with its name on this page (or ApacheDirectoryStudio.exe in the components folder of the install folder): it runs on the Java the installer put beside it. On a new workspace a Welcome tab fills the window, and may be blank: close it with the x on its tab. Under it is the LDAP perspective - LDAP Browser view top left, Connections view bottom left.",
    "Start the New Connection wizard: the New Connection... button, first in the Connections view's toolbar.",
    "Network Parameter page: a Connection name, Hostname 127.0.0.1, Port 389, Encryption method No encryption - the installer's OpenDJ listens on this PC only, so nothing crosses a network. Check Network Parameter, then Next.",
    "Authentication page: Simple Authentication, Bind DN or user uid=admin,dc=example,dc=com, Bind password OPENDJ_ADMIN_PASSWORD from C:\\ProgramData\\ldap\\credentials.txt - only administrators can read that file: open it from Notepad started as administrator. A wrong password shows LDAP result code 49 - invalidCredentials.",
    "Save password is on and keeps the password as plain text in the workspace's connections.xml: turn it off to be asked at each connect. Check Authentication, then Finish.",
    "The connection opens: the LDAP Browser view shows the DIT with dc=example,dc=com under it - ou=People holds the 20 example people OpenDJ's setup made. Select an entry to edit it in the Entry editor.",
];

/// Where programs on this page overlap, when to use one rather than the
/// other: program id, the modal's opening paragraph.
const WHEN: [(&str, &str); 3] = [
    (
        "directory-studio",
        "Use it rather than the 389 DS web console to work on entries: editing attributes, searching, LDIF import and export, reading the schema - from your own desktop, on 389 DS, OpenLDAP or any other server. Use the web console instead to run a 389 DS server itself: instances, replication, plugins, TLS.",
    ),
    (
        "ds389-console",
        "Use it rather than Apache Directory Studio to run the 389 DS server: create instances and suffixes, set up replication, plugins and TLS, read its logs and monitor it - work no LDAP client can do. Use it rather than the rest of Cockpit when the task is the directory; Cockpit is only the way in. For editing entries Directory Studio is quicker, and it works with OpenLDAP too.",
    ),
    (
        "cockpit",
        "Use it rather than the 389 DS web console when the task is the machine, not the directory: services, logs, storage, networking, accounts, a terminal. The 389 DS web console is one page inside Cockpit; go to it for anything about the directory server.",
    ),
];

/// A program's entry by its backend id, for an info button elsewhere.
pub fn program(id: &str) -> Option<&'static Program> {
    let desktop: &'static [Program] = &DESKTOP;
    let web: &'static [Program] = &WEB;
    desktop.iter().chain(web).find(|p| p.id == id)
}

/// The info button that opens a program's details.
#[component]
pub fn GuiInfo(g: &'static Program) -> Element {
    let system = crate::app::use_system();
    let windows = system.as_ref().is_some_and(|s| s.windows());
    let opendj = system.as_ref().is_some_and(|s| s.installed.opendj);
    let steps: Vec<&'static str> = if g.id == "directory-studio" && opendj {
        STUDIO_OPENDJ.to_vec()
    } else {
        g.first_start.to_vec()
    };
    rsx! {
        InfoButton { title: g.name.to_string(), wide: !g.first_start.is_empty(),
            div { class: if g.first_start.is_empty() { "" } else { "grid gap-x-8 lg:grid-cols-2" },
            div {
            if let Some((_, when)) = WHEN.iter().find(|w| w.0 == g.id) {
                h4 { class: H4, "When to use it" }
                p { class: "mt-1 mb-3 text-sm leading-relaxed text-base-content/80", "{when}" }
            }
            p { class: "text-sm leading-relaxed text-base-content/80", "{g.about}" }
            table { class: "table table-xs mt-3 text-xs",
                tbody {
                    tr {
                        td { class: "align-top font-medium whitespace-nowrap", "Runs on" }
                        td { class: "align-top text-base-content/80", "{g.runs_on}" }
                    }
                    tr {
                        td { class: "align-top font-medium whitespace-nowrap", "Good for" }
                        td { class: "align-top text-base-content/80", "{g.good_for}" }
                    }
                }
            }
            h4 { class: "{H4} mt-4", "Where to find it" }
            table { class: "table table-xs mt-1 text-xs",
                tbody {
                    for (s , i) in SYSTEMS.iter().zip(g.install.iter()) {
                        tr { key: "{s}",
                            td { class: "w-32 align-top font-medium",
                                "{s}"
                                if windows && *s == "Windows" {
                                    div { class: "font-normal text-base-content/60", "this PC" }
                                }
                            }
                            td { class: "align-top break-words font-mono text-base-content/80", "{i}" }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "Package names as of 2026-12-12: NixOS from nixpkgs; Debian, Ubuntu and Fedora from packages.debian.org, packages.ubuntu.com and packages.fedoraproject.org. Apache Directory Studio is from its own download page."
            }
            }
            if !g.first_start.is_empty() {
                div {
                    h4 { class: "{H4} mt-4 lg:mt-0", "First start" }
                    if opendj && g.id == "directory-studio" {
                        p { class: "mt-1 text-sm leading-relaxed text-base-content/80",
                            "With the OpenDJ the ldap installer set up on this PC:"
                        }
                    }
                    ol { class: "mt-1 list-decimal space-y-1 pl-5 text-sm leading-relaxed text-base-content/80",
                        for (i , step) in steps.iter().enumerate() {
                            li { key: "{i}", "{step}" }
                        }
                    }
                    p { class: "mt-2 {NOTE_CLASS}",
                        if opendj && g.id == "directory-studio" {
                            "The dialogs as checked against Studio 2.0.0-M17 and OpenLDAP 2.6 on 2026-12-12; the address, account and example entries are the installer's OpenDJ setup, checked 2026-12-17."
                        } else {
                            "Each step checked against Studio 2.0.0-M17 and OpenLDAP 2.6 on 2026-12-12: the wizard, the dialogs and their errors as Studio shows them, and the server's log for what reached it."
                        }
                    }
                }
            }
            }
        }
    }
}

/// The program's name: a link that starts it, or opens it for a web
/// application, when this machine can; else a link to its download page
/// when it is made for this operating system; plain text when it is not.
#[component]
fn GuiName(g: &'static Program, here: Option<GuiProgram>) -> Element {
    let mut result = use_signal(|| None::<Result<String, String>>);
    // The four the Windows installer can set up: on Windows, say so.
    let from_installer = crate::app::use_system().is_some_and(|s| s.windows())
        && ["directory-studio", "jxplorer", "ldap-admin", "phpldapadmin"].contains(&g.id);
    let missing_title = if from_installer {
        format!(
            "Not installed here: tick {} in the ldap installer (Settings > Apps > ldap > Modify), or click for {}",
            g.name, g.site
        )
    } else {
        format!("Not installed here: get {} from {}", g.name, g.site)
    };
    let action = here.as_ref().and_then(|h| h.action.clone());
    let runs_here = here.as_ref().is_some_and(|h| h.runs_here);
    let target = here.and_then(|h| h.target).unwrap_or_default();
    rsx! {
        match action.as_deref() {
            Some("start") => rsx! {
                button {
                    class: "link link-primary font-medium",
                    title: "Start {g.name} on this machine ({target})",
                    onclick: move |_| async move {
                        result.set(Some(api::gui_start(g.id).await));
                    },
                    "{g.name}"
                }
            },
            Some("open") => rsx! {
                a {
                    class: "link link-primary font-medium",
                    href: "{target}",
                    target: "_blank",
                    rel: "noopener",
                    title: "Open {g.name} at {target}",
                    "{g.name}"
                }
            },
            _ if runs_here => rsx! {
                a {
                    class: "link link-primary font-medium",
                    href: "{g.site}",
                    target: "_blank",
                    rel: "noopener",
                    title: "{missing_title}",
                    "{g.name}"
                }
                if from_installer {
                    div { class: "text-xs text-base-content/60", "not installed: tick it in the ldap installer" }
                } else {
                    div { class: "text-xs text-base-content/60", "not installed: opens its download page" }
                }
            },
            _ => rsx! { span { class: "font-medium", "{g.name}" } },
        }
        match &*result.read() {
            Some(Ok(_)) => rsx! { div { class: "text-xs text-success", "started" } },
            Some(Err(e)) => rsx! { div { class: "whitespace-normal text-xs text-error", "{e}" } },
            None => rsx! {},
        }
    }
}

#[component]
fn GuiTable(
    title: &'static str,
    intro: &'static str,
    rows: &'static [Program],
    here: Vec<GuiProgram>,
) -> Element {
    rsx! {
        h2 { class: "mt-6 text-lg font-semibold first:mt-0", "{title}" }
        p { class: "mb-1 text-sm text-base-content/80", "{intro}" }
        table { class: "table table-sm w-auto",
            tbody {
                for g in rows.iter() {
                    tr { key: "{g.name}",
                        // Fixed width, the same in both tables, so every
                        // info button sits in one column down the page.
                        td { class: "w-52 min-w-52 whitespace-nowrap",
                            GuiName {
                                g,
                                here: here.iter().find(|h| h.id.as_deref() == Some(g.id)).cloned(),
                            }
                        }
                        td { class: "w-8 px-0", GuiInfo { g } }
                        td { class: "text-base-content/80", "{g.what}" }
                    }
                }
            }
        }
    }
}

/// /gui
#[component]
pub fn Gui() -> Element {
    let list = use_resource(api::gui_list);
    let here = match &*list.read() {
        Some(Ok(l)) => l.clone(),
        _ => Vec::new(),
    };
    let error = match &*list.read() {
        Some(Err(e)) => Some(e.clone()),
        _ => None,
    };
    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "GUI" }
        p { class: "mb-4 max-w-3xl text-sm text-base-content/80",
            "Graphical programs for browsing and editing a directory: the windowed counterparts of the ldap* commands. They talk LDAP like any client, so they work with OpenLDAP and with Active Directory, and the server's access rules decide what each login may see and change."
        }
        p { class: "mb-4 max-w-3xl text-sm text-base-content/80",
            "Click a name to start the program on this machine. A program made for this operating system but not installed links to its download page instead; one made for another operating system has no link. A web application opens at its address when that is set (LDAP_APP_PHPLDAPADMIN_URL, LDAP_APP_LAM_URL, LDAP_APP_DS389_CONSOLE_URL, LDAP_APP_COCKPIT_URL), else at its project page."
        }
        // Three causes, told apart: no answer at all, a running app older
        // than this page (the route falls through to the page itself), or
        // an error it reported.
        if let Some(e) = error {
            p { class: "mb-4 max-w-3xl text-sm text-warning",
                if e.contains("not a backend route") {
                    "The running app is older than this page and cannot say which programs start here yet. Install the new version with just deploy."
                } else if e.contains("not reachable") {
                    "The app could not be reached, so which programs can start here is unknown: {e}"
                } else {
                    "Which programs can start here is unknown: {e}"
                }
            }
        }
        GuiTable {
            title: "Desktop",
            intro: "Programs installed on your own computer.",
            rows: &DESKTOP,
            here: here.clone(),
        }
        GuiTable {
            title: "Web",
            intro: "Applications installed once on a web server and used from a browser.",
            rows: &WEB,
            here,
        }
    }
}
