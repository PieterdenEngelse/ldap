//! The front door. For now: whether the directory server answers.
use crate::api;
use crate::app::Route;
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

#[component]
pub fn Home() -> Element {
    let health = use_resource(api::health);

    rsx! {
        p { class: "mb-4 text-sm text-base-content/80",
            "LDAP (Lightweight "
            InfoButton {
                title: "Directory",
                label: "Directory".to_string(),
                body: "A directory is a database built for looking things up: people, groups, computers, printers - who and what exists in an organisation, and how to reach it. Like a telephone directory, it is read far more often than it is changed.\n\nIts entries sit in a tree, each named by its place in it (uid=jdoe,ou=people,dc=example,dc=local), and each holds attributes - a name, a mail address, a password hash - whose kinds the schema defines. Many programs share one directory, so a person exists once and logs in everywhere with the same account.\n\nUnlike a relational database it has no joins and no transactions across entries; in exchange, searches are fast and the tree can be copied to other servers.",
                p { class: INFO_PARA_CLASS,
                    a {
                        class: "link link-primary",
                        href: "https://www.rfc-editor.org/rfc/rfc4512#section-1",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "RFC 4512 §1: the directory and its information model"
                    }
                }
                p { class: INFO_PARA_CLASS,
                    span { class: "font-medium", "Directory or directories? " }
                    "Both. English puts a noun used to describe another noun in the singular, even when it means many: a bookstore sells many books, a shoe shop many shoes. So a Directory Access Protocol is a protocol for accessing directories - and there are many: OpenLDAP, Active Directory and 389-ds each hold their own, and one server can hold several trees, its naming contexts (below, in the healthcheck)."
                }
                p { class: INFO_PARA_CLASS,
                    "The singular also has a history: LDAP is the lightweight version of X.500, which imagined one worldwide Directory, a global telephone book in which every organisation held its own branch. That single Directory never came about."
                }
            }
            " Access Protocol) is "
            InfoButton {
                title: "Connection-oriented",
                label: "connection-oriented".to_string(),
                body: "A client first opens a connection to the server - TCP, on port 389 (636 for ldaps), or the local socket - and keeps it open for as long as it works. Everything that follows happens on that one connection: who you logged in as (the bind) and whether it was upgraded to TLS (StartTLS) belong to the connection, not to each request. Close it and both are gone; the next connection starts anonymous and unencrypted again.\n\nHTTP is the contrast: each request stands on its own and has to carry its credentials every time.",
                p { class: INFO_PARA_CLASS,
                    a {
                        class: "link link-primary",
                        href: "https://www.rfc-editor.org/rfc/rfc4511#section-5",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "RFC 4511 §5: LDAP over TCP, one protocol connection per transport connection"
                    }
                }
            }
            " and "
            InfoButton {
                title: "Message-based",
                label: "message-based".to_string(),
                body: "Client and server talk in messages: each request (bind, search, add, modify, delete, …) is one LDAPMessage with a message ID the client chooses, and every answer carries the same ID. A search answers with several messages - one per entry found, then one with the result code.\n\nBecause the ID ties answer to request, a client need not wait: it can send several requests on one connection and match the answers as they come, in any order, or abandon one by its ID. The messages are binary, encoded in ASN.1 BER, not text.",
                p { class: INFO_PARA_CLASS,
                    a {
                        class: "link link-primary",
                        href: "https://www.rfc-editor.org/rfc/rfc4511#section-4.1.1",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "RFC 4511 §4.1.1: the LDAPMessage envelope and its message ID"
                    }
                }
            }
            "."
        }
        div { class: "flex flex-wrap items-start gap-4",
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    Link { class: "card-title link link-primary", to: Route::HomeTopic { topic: "healthcheck".into() }, "Directory healthcheck" }
                    InfoButton {
                        title: "Directory healthcheck",
                        body: "Whether the app can reach the directory server, checked each time this page opens.",
                        p { class: INFO_PARA_CLASS,
                            span { class: "font-medium text-success", "answers" }
                            " means the server at that address replied. If it cannot be reached, the error shows here in red instead - never an empty list."
                        }
                        p { class: INFO_PARA_CLASS,
                            "The names below it are the server's "
                            span { class: "font-medium text-red-orange", "naming contexts" }
                            ": the top of each directory tree it holds, the entry every other entry sits under. dc=example,dc=local reads as the domain example.local, so a user there is named like uid=jdoe,ou=people,dc=example,dc=local."
                        }
                    }
                }
                // Three distinct states: loading, backend unreachable, and the
                // backend's own answer - which may itself be an LDAP error.
                match &*health.read() {
                    None => rsx! { p { class: "opacity-70", "Checking…" } },
                    Some(Err(e)) => rsx! {
                        p { class: "text-error", "{e}" }
                    },
                    Some(Ok(h)) if h.ldap.as_deref() == Some("ok") => rsx! {
                        p { class: "text-success", "{h.url.clone().unwrap_or_default()} answers" }
                        ul { class: "list-inside list-disc",
                            for ctx in h.naming_contexts.iter() {
                                li { key: "{ctx}", code { "{ctx}" } }
                            }
                        }
                    },
                    Some(Ok(h)) => rsx! {
                        p { class: "text-error",
                            "{h.url.clone().unwrap_or_default()}: {h.error.clone().unwrap_or_default()}"
                        }
                    },
                }
            }
        }
            SystemdTile { health }
        }
    }
}

/// A command, written as it is typed, that opens a modal saying what it does.
#[component]
fn Command(
    id: String,
    cmd: String,
    body: String,
    /// Ends this page's own backend for good (stop, disable): the modal
    /// asks first, since nothing on the page can start it again.
    #[props(default)]
    confirm: bool,
) -> Element {
    rsx! {
        li { class: "font-mono text-xs",
            InfoButton { title: cmd.clone(), label: cmd.clone(), body, wide: true,
                RunPanel { id, confirm }
            }
        }
    }
}

const OUT_CLASS: &str =
    "mt-2 max-h-[60vh] overflow-auto whitespace-pre-wrap break-words rounded-box bg-base-200 p-3 font-mono text-xs leading-relaxed";

/// Runs the command when its modal opens (or on the button, for one that
/// needs confirming) and shows what it printed.
#[component]
fn RunPanel(id: String, confirm: bool) -> Element {
    let mut result = use_signal(|| None::<Result<api::Ran, String>>);
    let mut running = use_signal(|| false);
    let mut job_log = use_signal(|| None::<Result<api::Ran, String>>);
    let run = {
        let id = id.clone();
        move || {
            let id = id.clone();
            running.set(true);
            spawn(async move {
                result.set(Some(api::run_service(&id).await));
                running.set(false);
            });
        }
    };
    {
        let mut run = run.clone();
        use_hook(move || {
            if !confirm {
                run();
            }
        });
    }
    let after = match id.as_str() {
        "restart" => "Restarting: this page loses the backend for a few seconds, then carries on.",
        "stop" => "Stopping: this page stops answering now. Start it again in a terminal with systemctl --user start ldap.service.",
        "disable" => "Stopping, and no longer starting at login: this page stops answering now. Undo in a terminal with systemctl --user enable --now ldap.service.",
        _ => "",
    };
    let detached = matches!(id.as_str(), "deploy" | "install-service");

    rsx! {
        div { class: "mt-3 border-t border-base-300 pt-3",
            if confirm && result().is_none() && !running() {
                button {
                    class: "btn btn-error btn-sm",
                    onclick: {
                        let mut run = run.clone();
                        move |_| run()
                    },
                    "Run it"
                }
            }
            if running() {
                p { class: "text-sm opacity-70", "Running…" }
            }
            match result() {
                None => rsx! {},
                Some(Err(e)) => rsx! { p { class: "text-sm text-error", "{e}" } },
                Some(Ok(r)) if r.error.is_some() => rsx! {
                    p { class: "text-sm text-error", "Refused: {r.error.clone().unwrap_or_default()}" }
                },
                Some(Ok(r)) => rsx! {
                    p { class: "font-mono text-xs text-base-content/70", "$ {r.command.clone().unwrap_or_default()}" }
                    match r.state.as_deref() {
                        Some("started") => rsx! { p { class: "mt-2 text-sm text-success", "{after}" } },
                        Some("failed") => rsx! {
                            p { class: "mt-2 text-sm text-error",
                                "Failed"
                                if let Some(c) = r.exit { " (exit {c})" }
                                ":"
                            }
                        },
                        _ => rsx! {},
                    }
                    if !r.output.is_empty() {
                        pre { class: OUT_CLASS, "{r.output}" }
                    }
                    if detached && r.state.as_deref() == Some("done") {
                        p { class: "mt-2 text-sm text-base-content/80",
                            "It runs on its own as ldap-job.service, so the restart at the end does not cut it off; a build takes a few minutes. Its log:"
                        }
                        button {
                            class: "btn btn-sm mt-2",
                            onclick: move |_| {
                                spawn(async move {
                                    job_log.set(Some(api::run_service("job-log").await));
                                });
                            },
                            if job_log().is_some() { "Refresh the log" } else { "Show the log" }
                        }
                        match job_log() {
                            None => rsx! {},
                            Some(Err(e)) => rsx! { p { class: "mt-2 text-sm text-error", "{e}" } },
                            Some(Ok(l)) => rsx! { pre { class: OUT_CLASS, "{l.output}" } },
                        }
                    }
                },
            }
        }
    }
}

/// How the app runs as a service: which backend answers right now, and the
/// commands that install, update and look after it.
#[component]
fn SystemdTile(health: Resource<Result<api::Health, String>>) -> Element {
    let summary = match &*health.read() {
        None => "Checking which backend answers…".to_string(),
        Some(Err(_)) => {
            "No backend answers: ldap.service is stopped, or failed - see its status and log."
                .to_string()
        }
        Some(Ok(h)) => match h.systemd {
            Some(true) => {
                "This page is served by ldap.service, the installed copy systemd runs.".to_string()
            }
            Some(false) => {
                "This page is served by a backend started by hand, not by ldap.service.".to_string()
            }
            None => {
                "The backend does not say how it was started - it predates this check.".to_string()
            }
        },
    };
    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    Link { class: "card-title link link-primary", to: Route::HomeTopic { topic: "systemd".into() }, "systemd" }
                    InfoButton {
                        title: "systemd",
                        body: "The app runs as ldap.service, a systemd user service: it starts at login, restarts itself after a crash, and runs the installed copy in ~/.local/lib/ldap - not the build in the repo.\n\nSo a code change reaches localhost:3300 only through just deploy. Settings live in ~/.config/ldap/env, readable by you alone, and are read when the service starts.\n\nThe just commands need the dev shell: run them as nix develop --command just ... in ~/Projects/ldap.",
                        p { class: INFO_PARA_CLASS,
                            a {
                                class: "link link-primary",
                                href: "https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "systemd.service(5): how a unit file describes a service"
                            }
                        }
                    }
                }
                p { class: "text-sm text-base-content/80", "{summary}" }
                p { class: "text-sm text-base-content/80",
                    "Click a command to run it on this machine; its modal says what it does and shows what it printed."
                }
                h3 { class: "mt-2 text-sm font-semibold", "Set up and update" }
                ul { class: "space-y-1",
                    Command {
                        id: "install-service",
                        cmd: "just install-service",
                        body: "One-time setup. Writes ~/.config/ldap/env if it does not exist yet (an existing one is kept, with your settings), installs the unit to ~/.config/systemd/user and enables it, so it starts at every login.\n\nThen run just deploy to put the app in place and start it.",
                    }
                    Command {
                        id: "deploy",
                        cmd: "just deploy",
                        body: "Builds release copies of the backend and the web page, installs them in ~/.local/lib/ldap and restarts ldap.service last, so the new backend starts with the new page in place.\n\nThe only way a code change reaches localhost:3300.",
                    }
                }
                h3 { class: "mt-2 text-sm font-semibold", "Look after it" }
                ul { class: "space-y-1",
                    Command {
                        id: "status",
                        cmd: "systemctl --user status ldap.service",
                        body: "Whether the service runs, since when, its process id and its last log lines. The first thing to check when this page does not load.",
                    }
                    Command {
                        id: "log",
                        cmd: "journalctl --user -u ldap.service -n 200",
                        body: "The last 200 lines of the service's log: startup, the address it listens on, the directory it talks to, and every error. In a terminal, -f instead of -n 200 keeps following it live.",
                    }
                    Command {
                        id: "restart",
                        cmd: "systemctl --user restart ldap.service",
                        body: "Stops and starts the service. Needed after editing ~/.config/ldap/env, because settings are read only at startup.",
                    }
                    Command {
                        id: "stop",
                        confirm: true,
                        cmd: "systemctl --user stop ldap.service",
                        body: "Stops the service until the next start or login. Frees port 3300, so just run can start a development backend there; systemctl --user start ldap.service brings the service back.",
                    }
                    Command {
                        id: "disable",
                        confirm: true,
                        cmd: "systemctl --user disable --now ldap.service",
                        body: "Stops the service and no longer starts it at login. enable --now undoes it. The installed copy and the env file stay.",
                    }
                }
            }
        }
    }
}
