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
            "The other free LDAP server, from the Fedora and Red Hat projects: the base of Red Hat Directory Server and of FreeIPA's directory. "
            super::ds389_diagram::Ds389Diagram {}
        }
        Ds389Links {}
        div { class: "flex flex-wrap items-stretch gap-4", BothTile {} }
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
    let console_url = find("ds389-console")
        .filter(|p| p.action.as_deref() == Some("open"))
        .and_then(|p| p.target);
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
            span {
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
                match &*studio.read() {
                    Some(Ok(_)) => rsx! { span { class: "ml-2 text-success", "started: connect to the 389 DS port as cn=Directory Manager" } },
                    Some(Err(e)) => rsx! { span { class: "ml-2 text-error", "{e}" } },
                    None => rsx! {},
                }
            }
            match console_url {
                Some(url) => rsx! {
                    a { class: "link link-primary", href: "{url}", target: "_blank", rel: "noopener",
                        "Run it from the 389 DS web console"
                    }
                },
                None => rsx! {
                    a { class: "link link-primary", href: "https://www.port389.org/docs/389ds/howto/howto-install-389.html", target: "_blank", rel: "noopener",
                        title: "LDAP_APP_DS389_CONSOLE_URL is not set",
                        "389 DS web console: not set up, how to install it"
                    }
                },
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
