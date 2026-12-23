//! This box: the identity providers on the machine the app runs on, as
//! /api/idp finds them (backend/src/idp.rs). The page the "This box" tile
//! links to, on each OS's Identity provider page (identification.rs). The
//! report is of this machine whichever OS page it is opened from; the
//! page says so when the two differ.
use super::tile::{H4, PRE};
use crate::api::{self, IdpDiscovery, IdpProvider};
use crate::app::Route;
use crate::components::{INFO_PARA_CLASS, NOTE_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

/// The tile's summary, the same on both OSes.
pub(super) const SUMMARY: &str = "Which identity providers are installed or running on this machine, found live: services, processes, containers, config files and the OIDC discovery documents they publish, with Kerberos and the machine's own domain.";

const SECTION: &str = "mb-6 break-inside-avoid";
const LIST: &str = "mt-1 list-disc space-y-1 pl-5 text-sm leading-relaxed text-base-content/80";
const MONO: &str = "font-mono text-xs break-all";

/// A label and a value on one line; nothing when the value is empty.
fn kv(label: &str, value: &str) -> Element {
    if value.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "mt-1 text-sm text-base-content/80",
            span { class: "text-base-content/60", "{label}: " }
            span { class: MONO, "{value}" }
        }
    }
}

fn discovery(d: &IdpDiscovery) -> Element {
    let s = |o: &Option<String>| o.clone().unwrap_or_default();
    let join = |v: &[String]| v.join(" ");
    rsx! {
        div { class: "mt-2 rounded border border-base-300 p-2",
            {kv("Address", &s(&d.url))}
            if d.issuer.as_deref().unwrap_or("").is_empty() {
                p { class: "mt-1 text-sm text-base-content/80", "Answers: the server is up. It publishes no discovery document at this address." }
            }
            {kv("Issuer (iss in every token)", &s(&d.issuer))}
            {kv("Login (authorization endpoint)", &s(&d.authorization_endpoint))}
            {kv("Token endpoint", &s(&d.token_endpoint))}
            {kv("User info", &s(&d.userinfo_endpoint))}
            {kv("Signing keys (JWKS)", &s(&d.jwks_uri))}
            {kv("Logout", &s(&d.end_session_endpoint))}
            {kv("Token signed with", &join(&d.signing_algs))}
            {kv("Scopes", &join(&d.scopes))}
            {kv("Claims", &join(&d.claims))}
            {kv("Grant types", &join(&d.grant_types))}
        }
    }
}

fn provider(p: &IdpProvider) -> Element {
    let name = p.name.clone().unwrap_or_default();
    let speaks = p.speaks.clone().unwrap_or_default();
    let (state, cls) = if p.active {
        ("running", "badge badge-success badge-sm")
    } else {
        ("installed, not running", "badge badge-ghost badge-sm")
    };
    rsx! {
        div { class: SECTION,
            h4 { class: "{H4} flex flex-wrap items-center gap-2",
                "{name}"
                span { class: cls, "{state}" }
            }
            p { class: "text-sm text-base-content/70", "Speaks {speaks}." }
            if !p.units.is_empty() {
                p { class: "mt-2 text-sm font-medium", "Services" }
                for u in p.units.iter() {
                    div { key: "{u.name.clone().unwrap_or_default()}", class: "mt-1 rounded border border-base-300 p-2",
                        {kv("Unit", &format!("{} ({})", u.name.clone().unwrap_or_default(), u.scope.clone().unwrap_or_default()))}
                        {kv("State", format!("{} {}", u.active_state.clone().unwrap_or_default(), u.sub_state.clone().unwrap_or_default()).trim())}
                        {kv("Since", u.since.as_deref().unwrap_or(""))}
                        {kv("Main PID", u.main_pid.as_deref().filter(|p| *p != "0").unwrap_or(""))}
                        {kv("Unit file", u.file.as_deref().unwrap_or(""))}
                        {kv("Runs", u.exec.as_deref().unwrap_or(""))}
                    }
                }
            }
            if !p.processes.is_empty() {
                p { class: "mt-2 text-sm font-medium", "Processes" }
                for pr in p.processes.iter() {
                    div { key: "{pr.pid.unwrap_or(0)}",
                        {kv(format!("PID {} {}", pr.pid.unwrap_or(0), pr.user.clone().unwrap_or_default()).trim(), pr.command.as_deref().unwrap_or(""))}
                    }
                }
            }
            if !p.containers.is_empty() {
                p { class: "mt-2 text-sm font-medium", "Containers" }
                for c in p.containers.iter() {
                    div { key: "{c.name.clone().unwrap_or_default()}", class: "mt-1 rounded border border-base-300 p-2",
                        {kv("Name", &format!("{} ({})", c.name.clone().unwrap_or_default(), c.engine.clone().unwrap_or_default()))}
                        {kv("Image", c.image.as_deref().unwrap_or(""))}
                        {kv("State", c.state.as_deref().unwrap_or(""))}
                        {kv("Ports", c.ports.as_deref().unwrap_or(""))}
                    }
                }
            }
            if !p.installed.is_empty() {
                p { class: "mt-2 text-sm font-medium", "Installed at" }
                ul { class: LIST,
                    for i in p.installed.iter() {
                        li { key: "{i}", class: MONO, "{i}" }
                    }
                }
            }
            for c in p.configs.iter() {
                div { key: "{c.path.clone().unwrap_or_default()}", class: "mt-2",
                    p { class: "text-sm font-medium",
                        "Config "
                        span { class: MONO, "{c.path.clone().unwrap_or_default()}" }
                    }
                    if !c.readable {
                        p { class: "text-sm text-base-content/70", "Exists, but this user cannot read it; an administrator can, with sudo." }
                    }
                    if !c.ldap_urls.is_empty() {
                        {kv("Directory it reads", &c.ldap_urls.join(" "))}
                    }
                    if !c.lines.is_empty() {
                        pre { class: PRE, "{c.lines.join(\"\\n\")}" }
                        p { class: NOTE_CLASS, "Lines about LDAP, users and groups; lines naming a password, secret, key or token are left out." }
                    }
                }
            }
            if !p.discovery.is_empty() {
                p { class: "mt-2 text-sm font-medium", "What it publishes" }
                for d in p.discovery.iter() {
                    div { key: "{d.url.clone().unwrap_or_default()}", {discovery(d)} }
                }
            }
        }
    }
}

/// /identification/:os/identity-provider/this-box
#[component]
pub fn IdpThisBox(os: String) -> Element {
    let title = match os.as_str() {
        "linux" => "Linux",
        "windows" => "Windows",
        _ => return rsx! { p { "No such page: {os}" } },
    };
    let report = use_resource(api::idp);
    rsx! {
        div { class: "mb-2 flex flex-wrap items-baseline gap-3",
            span { class: "text-sm text-base-content/70", "Identification" }
            span { class: "text-base-content/50", "/" }
            Link { class: "link link-primary text-sm", to: Route::Identification { os: os.clone() }, "{title}" }
            span { class: "text-base-content/50", "/" }
            Link { class: "link link-primary text-sm",
                to: Route::IdentificationOption { os: os.clone(), option: "identity-provider".into() },
                "Identity provider"
            }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "This box" }
        }
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80", "{SUMMARY}" }
        match &*report.read() {
            None => rsx! { p { class: "text-sm text-base-content/60", "Looking… (the discovery addresses take up to two seconds)" } },
            Some(Err(e)) => rsx! { p { class: "text-sm text-error", "Backend unreachable: {e}" } },
            Some(Ok(r)) => {
                let here = r.os.clone().unwrap_or_default();
                let running: Vec<String> = r.providers.iter().filter(|p| p.active).filter_map(|p| p.name.clone()).collect();
                let other_os = (here == "linux" && os == "windows") || (here == "windows" && os == "linux");
                let here_title = if here == "windows" { "Windows" } else if here == "linux" { "Linux" } else { here.as_str() };
                let headline = match running.len() {
                    0 if r.providers.is_empty() => "No identity provider is installed or running on this machine.".to_string(),
                    0 => "No identity provider runs on this machine; one is installed.".to_string(),
                    1 => format!("Running here: {}.", running[0]),
                    _ => format!("Running here: {}.", running.join(", ")),
                };
                rsx! {
                    p { class: "mb-4 max-w-4xl text-base font-medium", "{headline}" }
                    if other_os {
                        p { class: "mb-4 max-w-4xl text-sm text-base-content/80",
                            "This machine runs {here_title}, so these are its findings; opened on a {title} machine, the app looks there in the {title} way."
                        }
                    }
                    div { class: "gap-8 lg:columns-2",
                        for p in r.providers.iter() {
                            div { key: "{p.name.clone().unwrap_or_default()}", {provider(p)} }
                        }
                        if !r.other_oidc.is_empty() {
                            div { class: SECTION,
                                h4 { class: H4, "Other OpenID Connect providers" }
                                p { class: INFO_PARA_CLASS, "A discovery document answers on this machine, from a server none of the checks above recognised:" }
                                for d in r.other_oidc.iter() {
                                    div { key: "{d.url.clone().unwrap_or_default()}", {discovery(d)} }
                                }
                            }
                        }
                        div { class: SECTION,
                            h4 { class: H4, "The machine's own side" }
                            p { class: "text-sm text-base-content/80",
                                "Where the machine itself takes its accounts from, and the Kerberos ticket a browser would hand an identity provider for a login without a form."
                            }
                            for f in r.machine.iter() {
                                div { key: "{f.label.clone().unwrap_or_default()}", class: "mt-2",
                                    p { class: "text-sm font-medium", "{f.label.clone().unwrap_or_default()}" }
                                    pre { class: PRE, "{f.value.clone().unwrap_or_default()}" }
                                }
                            }
                        }
                        if !r.not_found.is_empty() {
                            div { class: SECTION,
                                h4 { class: H4, "Looked for, not found" }
                                p { class: "text-sm text-base-content/80", "{r.not_found.join(\", \")}." }
                            }
                        }
                        div { class: SECTION,
                            h4 { class: H4, "What was checked" }
                            ul { class: LIST,
                                for c in r.checks.iter() {
                                    li { key: "{c}", "{c}" }
                                }
                            }
                            p { class: INFO_PARA_CLASS,
                                "All as the user the app runs as, without an administrator: a provider run by another user shows through its service and its process, not through that user's containers or files."
                            }
                        }
                        if !r.limits.is_empty() {
                            div { class: SECTION,
                                h4 { class: H4, "What could not be read" }
                                ul { class: LIST,
                                    for l in r.limits.iter() {
                                        li { key: "{l}", "{l}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
