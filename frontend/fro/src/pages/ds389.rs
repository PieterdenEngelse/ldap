//! 389 DS: the 389 Directory Server, the other free LDAP server - Red
//! Hat's, the base of Red Hat Directory Server and FreeIPA's directory.
use super::tile::{Tile, H4};
use crate::api;
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;

#[component]
pub fn Ds389() -> Element {
    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "389 Directory Server (389 DS)" }
        p { class: "mb-4 text-sm text-base-content/80",
            "One of the four "
            super::free_ldap_servers::FreeLdapServers {}
            ", from the Fedora and Red Hat projects: the base of Red Hat Directory Server and of FreeIPA's directory. "
            super::ds389_diagram::Ds389Diagram {}
        }
        Ds389Links {}
        div { class: "flex flex-wrap items-stretch gap-4",
            BothTile {}
            StudioTile {}
            ConsoleTile {}
        }
    }
}

/// Three ways in: start the server, browse it with Directory Studio, run
/// it from its web console. Each a link only where this machine can do it.
#[component]
fn Ds389Links() -> Element {
    let server = use_resource(api::ds389_server);
    let programs = use_resource(api::gui_list);
    let mut started = use_signal(|| None::<Result<String, String>>);
    let mut studio = use_signal(|| None::<Result<String, String>>);
    let find = |id: &str| {
        programs
            .read()
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .and_then(|l| l.iter().find(|p| p.id.as_deref() == Some(id)).cloned())
    };
    let studio_here = find("directory-studio").and_then(|p| p.action) == Some("start".into());
    // The console as the backend found it: its address, and whether
    // anything answers there right now.
    let console = match &*server.read() {
        None => None,
        Some(Ok(s)) => Some(s.console.clone()),
        Some(Err(_)) => Some(None),
    };
    rsx! {
        div { class: "mb-4 flex flex-wrap items-baseline gap-x-6 gap-y-2 text-sm",
            span {
                match &*server.read() {
                    None => rsx! { span { class: "text-base-content/60", "389 DS server: looking…" } },
                    Some(Err(e)) => rsx! { span { class: "text-error", "389 DS server: backend unreachable: {e}" } },
                    Some(Ok(s)) => match (&s.unit, s.state.as_deref()) {
                        (None, _) => rsx! {
                            a { class: "link link-primary", href: "https://www.port389.org/docs/389ds/download.html", target: "_blank", rel: "noopener",
                                "389 DS server: not on this machine, get it"
                            }
                        },
                        (Some(u), Some("active")) => rsx! {
                            span { title: "{u}", "389 DS server: running" }
                        },
                        (Some(u), st) => {
                            let st = st.unwrap_or("unknown").to_string();
                            rsx! {
                                button { class: "link link-primary", title: "systemctl start {u}, in a terminal that asks for the password",
                                    onclick: move |_| async move { started.set(Some(api::ds389_start().await)) },
                                    "Start the 389 DS server ({st})"
                                }
                            }
                        }
                    },
                }
                match &*started.read() {
                    Some(Ok(m)) => rsx! { span { class: "ml-2 text-success", "{m}" } },
                    Some(Err(e)) => rsx! { span { class: "ml-2 text-error", "{e}" } },
                    None => rsx! {},
                }
            }
            span { class: "inline-flex items-center gap-1",
                if studio_here {
                    button { class: "link link-primary", title: "New Connection: the 389 DS host and port, bind as cn=Directory Manager",
                        onclick: move |_| async move { studio.set(Some(api::gui_start("directory-studio").await)) },
                        "Browse it in Apache Directory Studio"
                    }
                } else {
                    a { class: "link link-primary", href: "https://directory.apache.org/studio/", target: "_blank", rel: "noopener",
                        "Apache Directory Studio: not installed, get it"
                    }
                }
                if let Some(g) = super::gui::program("directory-studio") {
                    super::gui::GuiInfo { g }
                }
                match &*studio.read() {
                    Some(Ok(_)) => rsx! { span { class: "ml-2 text-success", "started: connect to the 389 DS port as cn=Directory Manager" } },
                    Some(Err(e)) => rsx! { span { class: "ml-2 text-error", "{e}" } },
                    None => rsx! {},
                }
            }
            span { class: "inline-flex items-center gap-1",
            match console {
                None => rsx! { span { class: "text-base-content/60", "389 DS web console: looking…" } },
                Some(Some(api::Ds389Console { url: Some(url), up: true })) => rsx! {
                    a { class: "link link-primary", href: "{url}", target: "_blank", rel: "noopener",
                        title: "Answering at {url}",
                        "Run it from the 389 DS web console (running)"
                    }
                },
                Some(Some(api::Ds389Console { url: Some(url), up: false })) => rsx! {
                    span { title: "Nothing accepts connections at {url}",
                        "389 DS web console: not answering at {url} - start the server it runs with first"
                    }
                },
                Some(_) => rsx! {
                    a { class: "link link-primary", href: "https://www.port389.org/docs/389ds/howto/howto-install-389.html", target: "_blank", rel: "noopener",
                        title: "LDAP_APP_DS389_CONSOLE_URL is not set",
                        "389 DS web console: not set up, how to install it"
                    }
                },
            }
            if let Some(g) = super::gui::program("ds389-console") {
                super::gui::GuiInfo { g }
            }
            }
        }
    }
}

/// Apache Directory Studio pointed at 389 DS: what it reaches there and
/// how to connect.
#[component]
fn StudioTile() -> Element {
    rsx! {
        Tile {
            title: "Apache Directory Studio",
            to: Route::Ds389Topic { topic: "directory-studio".into() },
            extra: rsx! {
                super::ds389_tools_diagram::StudioDiagram {}
                a { class: "link link-primary text-sm", href: "https://directory.apache.org/studio/users-guide.html", target: "_blank", rel: "noopener", title: "Apache Directory Studio User's Guide, on directory.apache.org", "manual" }
            },
            summary: "A desktop LDAP client that works with 389 DS like with any LDAP server: browse and edit its entries, read its schema and configuration.".to_string(),
            wide: true,
            div { class: "grid gap-x-8 lg:grid-cols-2",
                div {
                    h4 { class: H4, "What it reaches in 389 DS" }
                    p { class: INFO_PARA_CLASS,
                        "The entries under each suffix, the schema under cn=schema, the server's configuration under cn=config and its counters under cn=monitor. The configuration is the same data as the dse.ldif file, served over LDAP; its attributes start with nsslapd- and differ from OpenLDAP's olc ones."
                    }
                    h4 { class: H4, "Connecting" }
                    p { class: INFO_PARA_CLASS,
                        "New Connection: the 389 DS host and the port it listens on - 389, or 3389 when it runs beside OpenLDAP - with StartTLS, or ldaps:// on 636 or 3636. Bind as cn=Directory Manager with the password set when the instance was created, or as an account with the rights you need."
                    }
                }
                div {
                    h4 { class: H4, "Changing the configuration" }
                    p { class: INFO_PARA_CLASS,
                        "Edits under cn=config take effect at once for most attributes; some, such as a port, only after the server restarts. 389 DS writes them back to dse.ldif itself, so do not edit that file while the server runs."
                    }
                    h4 { class: H4, "What it does not do" }
                    p { class: INFO_PARA_CLASS,
                        "Create instances, set up replication or manage the service: that is the web console or the dsconf and dsctl commands on the server's machine."
                    }
                }
            }
        }
    }
}

/// The 389 DS web console: the Cockpit plugin that runs the server itself.
#[component]
fn ConsoleTile() -> Element {
    rsx! {
        Tile {
            title: "389 DS web console",
            to: Route::Ds389Topic { topic: "web-console".into() },
            extra: rsx! {
                super::ds389_tools_diagram::ConsoleDiagram {}
                a { class: "link link-primary text-sm", href: "https://docs.redhat.com/en/documentation/red_hat_directory_server/13", target: "_blank", rel: "noopener", title: "Red Hat Directory Server 13 documentation: 389 DS's manual, web console included - port389.org links it as the product documentation", "manual" }
            },
            summary: "389 DS's own graphical tool, a plugin in Cockpit: creates and runs the instances on its machine, not only their entries.".to_string(),
            wide: true,
            div { class: "grid gap-x-8 lg:grid-cols-2",
                div {
                    h4 { class: H4, "What it is" }
                    p { class: INFO_PARA_CLASS,
                        "The cockpit-389-ds package: a 389 Directory Server entry in Cockpit, the browser-based admin tool of Fedora and RHEL. It drives the dsconf and dsctl commands, so it manages the instances on the machine - or in the container - where Cockpit runs."
                    }
                    h4 { class: H4, "Logging in" }
                    p { class: INFO_PARA_CLASS,
                        "Open Cockpit (port 9090 by default) and log in with an account of that machine. Turn on administrative access, which asks that account's sudo password: without it the 389 DS entry cannot read the instances."
                    }
                }
                div {
                    h4 { class: H4, "What it does" }
                    p { class: INFO_PARA_CLASS,
                        "Creates and removes instances; adds suffixes and databases; sets up replication, plugins, TLS certificates and password policy; shows the logs and the monitor counters; and has an LDAP browser for the entries."
                    }
                    h4 { class: H4, "What it does not do" }
                    p { class: INFO_PARA_CLASS,
                        "Manage an instance on another machine, or OpenLDAP. Its LDAP browser is simpler than Directory Studio's."
                    }
                }
            }
        }
    }
}

/// Whether OpenLDAP and 389 DS can run at the same time, and how they can
/// work together.
#[component]
fn BothTile() -> Element {
    rsx! {
        Tile {
            title: "Next to OpenLDAP",
            to: Route::Ds389Topic { topic: "next-to-openldap".into() },
            summary: "Both can run at the same time - as two separate directories, not one directory over two servers. They do not replicate with each other.".to_string(),
            wide: true,
            div { class: "grid gap-x-8 lg:grid-cols-2",
                div {
                    h4 { class: H4, "On one machine" }
                    p { class: INFO_PARA_CLASS,
                        "Both listen on 389 and 636 by default, so one must move - 389 DS to 3389 and 3636, for example. On separate machines ports do not matter."
                    }
                    p { class: INFO_PARA_CLASS,
                        "Nothing is shared: each has its own data, its own configuration (OpenLDAP's cn=config, 389 DS's dse.ldif), its own service and its own administrator."
                    }
                    h4 { class: H4, "What it is usually for" }
                    p { class: INFO_PARA_CLASS,
                        "Trying 389 DS beside an existing OpenLDAP, or running both during a migration. A client - GLPI, SSSD - normally points at one of them."
                    }
                }
                div {
                    h4 { class: H4, "No replication between them" }
                    p { class: INFO_PARA_CLASS,
                        "OpenLDAP replicates with syncrepl; 389 DS with its own multi-supplier replication. Neither speaks the other's, so one cannot be kept as a copy of the other."
                    }
                    h4 { class: H4, "Linking them" }
                    p { class: INFO_PARA_CLASS,
                        "One can send clients to the other with a referral. OpenLDAP can also pass requests on to 389 DS through a back-ldap or back-meta database, so clients see one tree."
                    }
                    h4 { class: H4, "Moving data" }
                    p { class: INFO_PARA_CLASS,
                        "Export LDIF from one and import it into the other. The schemas differ a little - 389 DS has nsAccount and attributes starting with nsds - so entries using those may need editing."
                    }
                }
            }
        }
    }
}
