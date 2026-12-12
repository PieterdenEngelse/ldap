//! GUI: graphical programs for browsing and editing an LDAP directory -
//! the windowed counterparts of the ldap* commands. NixOS package names
//! were checked against nixpkgs on this machine (2026-12-12), Debian/
//! Ubuntu and Fedora names against their package search sites the same
//! day; Apache Directory Studio's were not looked up there.
use super::tile::H4;
use crate::api::{self, GuiProgram};
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

#[derive(PartialEq)]
struct Program {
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
}

const DESKTOP: [Program; 5] = [
    Program {
        id: "directory-studio",
        name: "Apache Directory Studio",
        site: "https://directory.apache.org/studio/downloads.html",
        what: "the most complete LDAP desktop client: browse, edit, schema, LDIF",
        about: "An Eclipse-based client from the Apache Directory project. Browses the tree, edits entries with a form per attribute syntax, runs searches, imports and exports LDIF and DSML, shows the server's schema and edits cn=config. Works with any LDAP server, Active Directory included.",
        runs_on: "Linux, Windows, macOS; needs Java 17 or later",
        good_for: "day-to-day editing, reading the schema, LDIF import and export",
        install: [
            "pkgs.apache-directory-studio",
            "not packaged: the download from directory.apache.org/studio",
            "not packaged: the download from directory.apache.org/studio",
            "installer from directory.apache.org/studio",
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
            "installer from jxplorer.org",
        ],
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
            "download from ldapadmin.org",
        ],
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
    },
];

const WEB: [Program; 2] = [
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
            "-",
        ],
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
    },
];

const SYSTEMS: [&str; 4] = ["NixOS", "Debian / Ubuntu", "Fedora", "Windows"];

/// The info button that opens a program's details.
#[component]
fn GuiInfo(g: &'static Program) -> Element {
    rsx! {
        InfoButton { title: g.name.to_string(),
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
                            td { class: "w-32 align-top font-medium", "{s}" }
                            td { class: "align-top break-words font-mono text-base-content/80", "{i}" }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "NixOS as checked against nixpkgs on this machine; Debian, Ubuntu and Fedora against packages.debian.org, packages.ubuntu.com and packages.fedoraproject.org (2026-12-12), except Apache Directory Studio, which is from its own download page."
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
                    title: "Not installed here: get {g.name} from {g.site}",
                    "{g.name}"
                }
                div { class: "text-xs text-base-content/60", "not installed: opens its download page" }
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
            "Click a name to start the program on this machine. A program made for this operating system but not installed links to its download page instead; one made for another operating system has no link. A web application opens at its address when that is set (LDAP_APP_PHPLDAPADMIN_URL, LDAP_APP_LAM_URL), else at its project page."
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
