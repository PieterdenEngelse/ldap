//! OpenDJ: the server the Windows MSI sets up (its "Servers and tools"
//! page). The header shows this page instead of OpenLDAP and 389 DS on
//! Windows. What this PC has comes from /api/system, which reads the
//! installer's machine-wide settings file.
use super::tile::{Tile, H4, PRE};
use crate::api;
use crate::app::{use_system, Route};
use crate::components::{INFO_PARA_CLASS, NOTE_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

/// Where the installer puts OpenDJ when the system does not say (it does
/// whenever OpenDJ is set up).
const FOLDER: &str = r"C:\ProgramData\ldap\opendj";
const CREDENTIALS: &str = r"C:\ProgramData\ldap\credentials.txt";

#[component]
pub fn OpenDj() -> Element {
    let system = use_system();
    let installed = system
        .as_ref()
        .map(|s| s.installed.clone())
        .unwrap_or_default();
    let windows = system.as_ref().is_some_and(|s| s.windows());
    let folder = installed
        .opendj_folder
        .clone()
        .unwrap_or_else(|| FOLDER.to_string());
    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "OpenDJ" }
        p { class: "mb-4 max-w-3xl text-sm text-base-content/80",
            "One of the four "
            super::free_ldap_servers::FreeLdapServers {}
            ", written in Java, so it runs on Windows as well as on Linux. The ldap installer for Windows sets it up when OpenDJ is ticked on its Servers and tools page: a small directory on this PC for the app, the "
            Link { class: "link link-primary", to: Route::Gui {}, "GUI programs" }
            " and phpLDAPadmin to work on."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            ThisPc { installed: installed.clone(), windows }
            ManageTile { folder: folder.clone() }
            ServiceTile { folder: folder.clone() }
            KeptTile { folder }
        }
    }
}

/// What the installer set up here, or how to get it.
#[component]
fn ThisPc(installed: api::Installed, windows: bool) -> Element {
    let base = installed
        .opendj_base_dn
        .clone()
        .unwrap_or_else(|| "dc=example,dc=com".to_string());
    let url = installed
        .opendj_url
        .clone()
        .unwrap_or_else(|| "ldap://127.0.0.1:389".to_string());
    let credentials = installed
        .credentials_file
        .clone()
        .unwrap_or_else(|| CREDENTIALS.to_string());
    let summary = if installed.opendj {
        format!("Set up and running as a service: {url}, base {base}. Log in as uid=admin,{base}.")
    } else if windows {
        "Not set up on this PC. To add it: Settings > Apps > ldap > Modify, then tick OpenDJ directory server.".to_string()
    } else {
        "The ldap installer sets OpenDJ up on Windows. On Linux, install it from its download page, or use OpenLDAP or 389 DS.".to_string()
    };
    rsx! {
        Tile {
            title: "On this PC",
            summary,
            div {
                if installed.opendj {
                    table { class: "table table-xs text-xs",
                        tbody {
                            Row { k: "Address", v: url.clone() }
                            Row { k: "Base DN", v: base.clone() }
                            Row { k: "Admin", v: format!("uid=admin,{base}: every right on the data (an ACI on the base)") }
                            Row { k: "Root", v: "cn=Directory Manager: the data and OpenDJ's own configuration; for emergencies".to_string() }
                            Row { k: "Passwords", v: format!("{credentials}: OPENDJ_ADMIN_PASSWORD and OPENDJ_ROOT_PASSWORD. Only administrators can read it: open it from Notepad started as administrator.") }
                            Row {
                                k: "Encryption",
                                v: r"StartTLS on port 389, with a certificate for localhost and 127.0.0.1 the installer made (valid 20 years). The app uses it and checks the certificate against its public half, C:\ProgramData\ldap\opendj-cert.pem. Plain LDAP still works, on this PC only.".to_string(),
                            }
                            Row { k: "Example data", v: format!("ou=People,{base}: 20 people, uid=user.0 to user.19, made by OpenDJ's setup") }
                        }
                    }
                    p { class: INFO_PARA_CLASS,
                        "The app uses it already: the installer wrote its address, its base DN and the StartTLS settings to the machine-wide settings file, which the app reads after your own. The app reads it anonymously, as every client may until it logs in."
                    }
                } else {
                    p { class: INFO_PARA_CLASS,
                        "Ticked, the installer downloads OpenDJ 5.2.1 and Java 21, checks both against fixed checksums, and sets up the directory, the service and the admin user. Settings > Apps > ldap > Modify opens the same page of checkboxes later."
                    }
                }
            }
        }
    }
}

#[component]
fn Row(k: &'static str, v: String) -> Element {
    rsx! {
        tr {
            td { class: "align-top font-medium whitespace-nowrap", "{k}" }
            td { class: "align-top break-words text-base-content/80", "{v}" }
        }
    }
}

/// Its own tools, in its bat folder.
#[component]
fn ManageTile(folder: String) -> Element {
    rsx! {
        Tile {
            title: "Managing it",
            summary: "OpenDJ's own tools are .bat files in its bat folder: a control panel with windows, and command-line tools.".to_string(),
            wide: true,
            div { class: "grid gap-x-8 lg:grid-cols-2",
                div {
                    h4 { class: H4, "Where" }
                    pre { class: PRE, "{folder}\\bat" }
                    p { class: INFO_PARA_CLASS,
                        "Only administrators can open the folder (it holds the directory's data too): start the tools from a command prompt run as administrator. They find the Java the installer put beside the app by themselves."
                    }
                    h4 { class: H4, "control-panel.bat" }
                    p { class: INFO_PARA_CLASS,
                        "OpenDJ's graphical control panel: the server's state, its base DNs and their entries, indexes, schema, backup and restore. Log in as cn=Directory Manager."
                    }
                    h4 { class: H4, "status.bat" }
                    p { class: INFO_PARA_CLASS,
                        "Whether the server runs, its ports and its base DNs with their entry counts, as text."
                    }
                }
                div {
                    h4 { class: H4, "The ldap* tools" }
                    p { class: INFO_PARA_CLASS,
                        "ldapsearch.bat, ldapmodify.bat, ldapdelete.bat, ldapcompare.bat and ldappasswordmodify.bat are OpenDJ's versions of OpenLDAP's commands on the "
                        Link { class: "link link-primary", to: Route::Commands {}, "Commands" }
                        " page, so Windows gets them too. Most options are the same; the server is given as -h host and -p port instead of -H with a URL:"
                    }
                    pre { class: PRE, "ldapsearch.bat -h 127.0.0.1 -p 389 -b \"dc=example,dc=com\" \"(uid=user.0)\"" }
                    h4 { class: H4, "dsconfig.bat" }
                    p { class: INFO_PARA_CLASS,
                        "The configuration: run it without arguments for a menu. OpenDJ keeps its configuration under cn=config like OpenLDAP, but as ds-cfg- attributes in config\\config.ldif, and dsconfig is the way to change it - over the admin port, 4444."
                    }
                    p { class: "mt-3 {NOTE_CLASS}",
                        "Also there: backup.bat and restore.bat, export-ldif.bat and import-ldif.bat, rebuild-index.bat, start-ds.bat and stop-ds.bat (use the service instead)."
                    }
                }
            }
        }
    }
}

/// The Windows service, its ports and logs.
#[component]
fn ServiceTile(folder: String) -> Element {
    rsx! {
        Tile {
            title: "The service",
            summary: "Windows service OpenDJ Server: starts with Windows, listens on 127.0.0.1 only - port 389 for LDAP, 4444 for administration.".to_string(),
            div {
                p { class: INFO_PARA_CLASS,
                    "Start, stop or restart it in Services (services.msc), or from a command prompt run as administrator:"
                }
                pre { class: PRE, "net stop \"OpenDJ Server\"\nnet start \"OpenDJ Server\"" }
                h4 { class: "{H4} mt-4", "Only this PC" }
                p { class: INFO_PARA_CLASS,
                    "The installer sets every listener to 127.0.0.1, like the app itself: nothing on the network reaches the directory. Opening it up means changing the LDAP connection handler's listen address with dsconfig, adding TLS, and a firewall rule - a server for others needs all three."
                }
                h4 { class: "{H4} mt-4", "Logs" }
                pre { class: PRE, "{folder}\\logs" }
                p { class: INFO_PARA_CLASS,
                    "access (every operation), errors (the server's own messages) and server.out (its start). native-windows.out is the service wrapper's; it shows why a start hangs, such as no Java found. The installer's own log, including OpenDJ's setup, is C:\\ProgramData\\ldap\\logs\\setup.log."
                }
            }
        }
    }
}

/// What stays when OpenDJ is unticked or ldap is uninstalled.
#[component]
fn KeptTile(folder: String) -> Element {
    rsx! {
        Tile {
            title: "Removing it",
            summary: "Unticking OpenDJ, or uninstalling ldap, removes the service but keeps the directory's data and the passwords.".to_string(),
            div {
                p { class: INFO_PARA_CLASS,
                    "OpenDJ keeps its program and its data in one folder, so the installer leaves the folder in place:"
                }
                pre { class: PRE, "{folder}" }
                p { class: INFO_PARA_CLASS,
                    "Ticking OpenDJ again sets the service up on that same directory: the entries you made stay, and so do the passwords - no new example data. To start from nothing, delete the folder (as administrator) before ticking it again."
                }
            }
        }
    }
}
