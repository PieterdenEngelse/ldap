//! Router, layout, and the chrome every page shares.
//!
//! The backend serves this bundle with a ServeDir that falls back to
//! index.html, so a client-side route survives a reload or a pasted link.
use crate::components::Header;
use crate::pages::{
    AppLog, AuthenticationOption, AuthenticationOs, AuthenticationSub, AuthorisationSub, Commands,
    CommandsSide, Concept, ConceptPerformance, Config, ConfigTopic, ConnectingPage,
    DistributedDirectories, DistributedTopic, Ds389, Ds389Topic, Gui, Home, HomeTopic,
    Identification, IdentificationOption, IdpCheck, IdpThisBox, Interop, InteropItem, InteropTopic,
    Log, Monitor, MonitorTopic, ObjectClasses, OpenDj, OpenLdap, OpenLdapTopic, PageNotFound,
    Plugins, PluginsTopic, ReplicationSub, Schema, SchemaDiagram, Security, SecurityTopic, Sso,
    SsoPart, SsoTopic, TextFormat, TextFormatTopic,
};
use dioxus::prelude::*;
use dioxus_router::{Outlet, Routable, Router};

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Layout)]
        #[route("/")]
        Home {},
        #[route("/home/:topic")]
        HomeTopic { topic: String },
        #[route("/home/connecting/:page")]
        ConnectingPage { page: String },
        #[route("/concept")]
        Concept {},
        #[route("/concept/text-format")]
        TextFormat {},
        #[route("/concept/text-format/:topic")]
        TextFormatTopic { topic: String },
        #[route("/concept/object-classes")]
        ObjectClasses {},
        #[route("/concept/distributed-directories")]
        DistributedDirectories {},
        #[route("/concept/distributed-directories/:topic")]
        DistributedTopic { topic: String },
        #[route("/concept/distributed-directories/replication/:sub")]
        ReplicationSub { sub: String },
        #[route("/concept/performance")]
        ConceptPerformance {},
        #[route("/schema")]
        Schema {},
        #[route("/schema/diagram")]
        SchemaDiagram {},
        #[route("/security")]
        Security {},
        #[route("/security/:topic")]
        SecurityTopic { topic: String },
        #[route("/security/authentication/:sub")]
        AuthenticationSub { sub: String },
        #[route("/security/authorisation/:sub")]
        AuthorisationSub { sub: String },
        #[route("/openldap")]
        OpenLdap {},
        #[route("/openldap/:topic")]
        OpenLdapTopic { topic: String },
        #[route("/opendj")]
        OpenDj {},
        #[route("/389-ds")]
        Ds389 {},
        #[route("/389-ds/:topic")]
        Ds389Topic { topic: String },
        #[route("/authentication/:os")]
        AuthenticationOs { os: String },
        #[route("/authentication/:os/:option")]
        AuthenticationOption { os: String, option: String },
        #[route("/identification/:os")]
        Identification { os: String },
        #[route("/identification/:os/:option")]
        IdentificationOption { os: String, option: String },
        #[route("/identification/:os/identity-provider/check")]
        IdpCheck { os: String },
        #[route("/identification/:os/identity-provider/this-box")]
        IdpThisBox { os: String },
        #[route("/sso/:os")]
        Sso { os: String },
        #[route("/sso/:os/:topic")]
        SsoTopic { os: String, topic: String },
        #[route("/sso/:os/:topic/:part")]
        SsoPart { os: String, topic: String, part: String },
        #[route("/interop")]
        Interop {},
        #[route("/interop/:topic")]
        InteropTopic { topic: String },
        #[route("/interop/:topic/:item")]
        InteropItem { topic: String, item: String },
        #[route("/plugins")]
        Plugins {},
        #[route("/plugins/:topic")]
        PluginsTopic { topic: String },
        #[route("/commands")]
        Commands {},
        #[route("/commands/:side")]
        CommandsSide { side: String },
        #[route("/gui")]
        Gui {},
        #[route("/config")]
        Config {},
        #[route("/config/:topic")]
        ConfigTopic { topic: String },
        #[route("/monitor")]
        Monitor {},
        #[route("/monitor/:topic")]
        MonitorTopic { topic: String },
        #[route("/log")]
        Log {},
        #[route("/log/app")]
        AppLog {},
    #[end_layout]
    // After the layout's end so an unknown path gets a 404, not a blank page.
    #[route("/:..segments")]
    PageNotFound { segments: Vec<String> },
}

#[component]
pub fn App() -> Element {
    // The stored theme choice, or dark, applied once before the first paint.
    use_hook(crate::theme::restore);

    rsx! {
        document::Stylesheet { href: asset!("/assets/styling/output.css") }
        Router::<Route> {}
    }
}

/// GET /api/system, fetched once by the layout and shared: the OS, and on
/// Windows what the MSI set up. None until it answers, or when it fails -
/// the pages then keep their Linux form, as before the endpoint existed.
pub fn use_system() -> Option<crate::api::System> {
    let r = use_context::<Resource<Result<crate::api::System, String>>>();
    let v = r.read().as_ref().and_then(|r| r.as_ref().ok()).cloned();
    v
}

#[component]
fn Layout() -> Element {
    let system = use_resource(crate::api::system);
    use_context_provider(|| system);
    rsx! {
        div { class: "flex min-h-screen flex-col bg-base-200 text-base-content",
            Header {}
            main { class: "min-w-0 flex-1 px-4 py-4", Outlet::<Route> {} }
        }
    }
}
