//! Config's slapd tile: the server program and how it is started - its
//! command line, read live from the systemd unit, every option it takes,
//! and where each system keeps the startup settings.
use super::tile::{Tile, H4, PRE};
use crate::api;
use crate::components::{WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;

const COLS: &str = "gap-x-8 lg:columns-3 [&_h4]:break-after-avoid [&_pre]:break-inside-avoid [&_p]:break-inside-avoid [&_table]:break-inside-avoid";

/// slapd's command-line options (slapd(8)).
const OPTIONS: [(&str, &str); 13] = [
    ("-F <dir>", "start from a cn=config directory (slapd.d)"),
    ("-f <file>", "start from a slapd.conf file instead"),
    (
        "-h <urls>",
        "where to listen: ldap://, ldaps://, ldapi:// URLs",
    ),
    ("-u <user>", "drop to this user after opening the ports"),
    ("-g <group>", "and this group"),
    (
        "-d <level>",
        "debug level; also keeps slapd in the foreground",
    ),
    ("-s <level>", "which messages go to syslog"),
    ("-l <facility>", "the syslog facility, such as LOCAL4"),
    ("-n <name>", "the name used in the log"),
    ("-r <dir>", "chroot into this directory"),
    ("-o <opt>=<val>", "slp=, slp-attr= and other extra options"),
    ("-T <tool>", "run as a slap* tool: -Tcat is slapcat"),
    (
        "-V",
        "print the version (-VV, -VVV: also built-in backends and overlays)",
    ),
];

/// The argv of systemd's ExecStart property: "{ path=... ; argv[]=a b c ; ... }".
fn argv(exec: &str) -> Option<Vec<String>> {
    let a = exec.split_once("argv[]=")?.1;
    let a = a.split(" ; ").next()?;
    Some(a.split_whitespace().map(String::from).collect())
}

/// Options and their values, from argv after the program. A value runs to
/// the next option, so -h takes all its URLs.
fn options(args: &[String]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    for a in args.iter().skip(1) {
        if a.starts_with('-') && a.len() > 1 {
            out.push((a.clone(), String::new()));
        } else if let Some(last) = out.last_mut() {
            if !last.1.is_empty() {
                last.1.push(' ');
            }
            last.1.push_str(a);
        }
    }
    out
}

fn option_words(opt: &str, val: &str) -> String {
    match opt {
        "-F" => format!("configuration from the cn=config directory {val}"),
        "-f" => format!("configuration from the file {val}"),
        "-h" => format!(
            "listens on {}",
            val.split_whitespace().collect::<Vec<_>>().join(", ")
        ),
        "-d" if val == "0" => {
            "debug level 0: no debug output, but stays in the foreground so systemd can watch it"
                .into()
        }
        "-d" => format!("debug level {val}, in the foreground"),
        "-u" => format!("runs as user {val}"),
        "-g" => format!("runs as group {val}"),
        "-s" => format!("syslog level {val}"),
        "-l" => format!("syslog facility {val}"),
        _ => format!("{opt} {val}"),
    }
}

#[component]
pub(super) fn SlapdTile() -> Element {
    let slapd = use_resource(api::admin_slapd);
    let s = match &*slapd.read() {
        Some(Ok(s)) => Some(s.clone()),
        _ => None,
    };
    let prop = |k: &str| s.as_ref().and_then(|s| s.properties.get(k).cloned());
    let args = prop("ExecStart").and_then(|e| argv(&e)).unwrap_or_default();
    let opts = options(&args);
    let state = match (prop("ActiveState"), prop("SubState")) {
        (Some(a), Some(b)) => format!("{a} ({b})"),
        _ => "…".into(),
    };
    let summary = match (s.as_ref().and_then(|s| s.unit.clone()), args.is_empty()) {
        (Some(u), false) => format!(
            "The server program, run by {u}: {state}, started with {}.",
            opts.iter().map(|(o, _)| o.as_str()).collect::<Vec<_>>().join(" ")
        ),
        _ => "The server program and how it is started: its command line, the service that runs it, and where each system keeps those settings.".into(),
    };
    let command = args.join(" ");
    let rows: Vec<(String, String)> = [
        ("Unit", s.as_ref().and_then(|s| s.unit.clone())),
        ("State", Some(state.clone())),
        ("Since", prop("ActiveEnterTimestamp")),
        ("PID", prop("MainPID")),
        (
            "Memory",
            prop("MemoryCurrent")
                .and_then(|m| m.parse::<f64>().ok())
                .map(|b| format!("{:.1} MiB", b / 1048576.0)),
        ),
        ("Threads and tasks", prop("TasksCurrent")),
        ("Restarts", prop("NRestarts")),
        ("Unit file", prop("FragmentPath")),
    ]
    .into_iter()
    .filter_map(|(k, v)| v.map(|v| (k.to_string(), v)))
    .collect();

    rsx! {
        Tile { title: "slapd", summary, wide: true,
            div { class: COLS,
                h4 { class: H4, "The server program" }
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "slapd - the stand-alone LDAP daemon - is the OpenLDAP server. It is one process: it opens its ports, reads its configuration, then runs every request on a pool of threads. Almost everything about it is set in cn=config; what is not - which configuration to read, where to listen, which user to run as - is given on its command line when the service starts it."
                }
                h4 { class: H4, "Started like this, here" }
                if args.is_empty() {
                    p { class: INFO_PARA_CLASS, "The command line could not be read from the service: the admin connection or systemd is not available to the app." }
                } else {
                    pre { class: "{PRE} whitespace-pre-wrap break-all", "{command}" }
                    ul { class: "mt-1 list-disc pl-5 text-sm text-base-content/80",
                        for (o , v) in opts.iter() {
                            li { key: "{o}", span { class: "font-mono", "{o}" } " - {option_words(o, v)}" }
                        }
                    }
                }
                if !rows.is_empty() {
                    table { class: "table table-xs mt-2 text-xs",
                        tbody {
                            for (k , v) in rows {
                                tr { key: "{k}",
                                    td { class: "align-top whitespace-nowrap font-medium", "{k}" }
                                    td { class: "align-top break-all font-mono text-base-content/80", "{v}" }
                                }
                            }
                        }
                    }
                }
                p { class: INFO_PARA_CLASS,
                    "On NixOS the service runs slapd as the openldap user through systemd's User=, so no -u is needed; the -h list comes from services.openldap.urlList."
                }
                h4 { class: H4, "Every option" }
                table { class: "table table-xs mt-1 text-xs",
                    tbody {
                        for (o , what) in OPTIONS {
                            tr { key: "{o}",
                                td { class: "align-top whitespace-nowrap font-mono", "{o}" }
                                td { class: "align-top text-base-content/80", "{what}" }
                            }
                        }
                    }
                }
                p { class: INFO_PARA_CLASS,
                    "Changing an option means changing how the service starts slapd and restarting it - unlike cn=config, which changes while slapd runs."
                }
                p { class: INFO_PARA_CLASS,
                    a { class: "link link-primary", href: "https://www.openldap.org/software/man.cgi?query=slapd", target: "_blank", rel: "noopener noreferrer",
                        "slapd(8): the program and its options"
                    }
                }
            }
            WhereToFind { topic: "slapd-start" }
        }
    }
}
