//! The Security page's diagram: one picture of the path every request takes
//! through slapd - encryption, bind, access rules, data - for each kind of
//! client this server has. Static like BIND_ACCOUNTS and ACCESS_RULES in
//! security.rs (it describes openldap.nix), except this app's own line, which
//! is read live. Change them together.
use super::security::Term;
use crate::api::{self, Health};
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

const W: f64 = 1200.0;
const H: f64 = 490.0;
const CLIENT_X: f64 = 10.0;
const CLIENT_W: f64 = 230.0;
const CLIENT_H: f64 = 58.0;
const ROW0: f64 = 60.0;
const ROW_STEP: f64 = 85.0;
/// Where the wires end: the left edge of the encryption stage.
const STAGE_X: f64 = 500.0;
const STAGE_TOP: f64 = 50.0;
const STAGE_H: f64 = 410.0;

/// The four stages inside slapd: x, width, heading, lines under it.
const STAGES: [(f64, f64, &str, &[&str]); 4] = [
    (
        500.0,
        175.0,
        "1 · Encryption",
        &[
            "certificate signed by",
            "the local CA",
            "",
            "StartTLS on port 389",
            "LDAPS on port 636",
            "offered, not required",
        ],
    ),
    (
        705.0,
        165.0,
        "2 · Bind: who are you",
        &[
            "a password is checked",
            "against its Argon2 hash",
            "",
            "SASL EXTERNAL: the",
            "kernel names uid 0",
            "",
            "→ one identity (a dn)",
            "for the connection",
        ],
    ),
    (
        900.0,
        165.0,
        "3 · Access rules",
        &[
            "{0} root manage,",
            "     admin write",
            "{1} userPassword: self",
            "     write, anonymous auth",
            "{2} svc-glpi read,",
            "     self read",
            "",
            "first match decides,",
            "per entry and attribute",
            "→ a level, or nothing",
        ],
    ),
    (
        1095.0,
        85.0,
        "4 · Data",
        &["dc=example,", "dc=local", "", "cn=config:", "root only"],
    ),
];

/// Phrases in the stage lines that open a term's modal: phrase, key in
/// security.rs TERMS.
const LINKS: [(&str, &str); 1] = [("Argon2 hash", "argon2")];

/// Font size and line spacing of the stage lines.
const LINE_FONT: f64 = 12.0;
const LINE_STEP: f64 = 18.0;

fn line_y(j: usize) -> f64 {
    STAGE_TOP + 48.0 + j as f64 * LINE_STEP
}

/// A right-pointing arrowhead whose tip is at (x, y).
fn arrowhead(x: f64, y: f64) -> String {
    format!("{x},{y} {},{} {},{}", x - 9.0, y - 4.5, x - 9.0, y + 4.5)
}

/// Where each linked phrase sits in the drawing: key, x, baseline y, width
/// (the whole line, so the target is generous), term.
fn link_boxes() -> Vec<(String, f64, f64, f64, &'static str)> {
    let mut out = Vec::new();
    for (i, (x, w, _, lines)) in STAGES.iter().enumerate() {
        for (j, line) in lines.iter().enumerate() {
            if let Some((_, term)) = LINKS.iter().find(|(p, _)| line.contains(p)) {
                out.push((format!("k{i}-{j}"), x + 6.0, line_y(j), w - 12.0, *term));
            }
        }
    }
    out
}

#[component]
pub fn SecurityDiagram() -> Element {
    let health = use_resource(api::health);
    let h: Option<Health> = match &*health.read() {
        Some(Ok(h)) => Some(h.clone()),
        _ => None,
    };
    // This app's wire, live: how it connects right now.
    let mode = h.as_ref().and_then(|h| h.connection.clone());
    let verify = h.as_ref().and_then(|h| h.tls_verify);
    let app_wire = match (mode.as_deref(), verify) {
        (Some("starttls"), Some(false)) => "StartTLS, any certificate accepted",
        (Some("starttls"), _) => "StartTLS, certificate checked",
        (Some("ldaps"), Some(false)) => "LDAPS, any certificate accepted",
        (Some("ldaps"), _) => "LDAPS, certificate checked",
        (Some("ldapi"), _) => "local socket, no network",
        (Some("plain"), _) => "plain text, unencrypted",
        _ => "…",
    };
    let app_plain = mode.as_deref() == Some("plain");

    // Clients: name, how it binds, label on its wire, dashed (never on a network).
    let clients: [(&str, &str, &str, bool); 5] = [
        ("This app", "anonymous: root DSE, schema", app_wire, false),
        (
            "GLPI",
            "cn=svc-glpi, password",
            "TLS if the client asks",
            false,
        ),
        (
            "Admin tools",
            "cn=admin, password",
            "TLS if the client asks",
            false,
        ),
        (
            "A user",
            "uid=…, their own password",
            "TLS if the client asks",
            false,
        ),
        (
            "root on this machine",
            "SASL EXTERNAL",
            "ldapi:/// socket, no network",
            true,
        ),
    ];
    let stage_mid = STAGE_TOP + STAGE_H / 2.0;

    rsx! {
        InfoButton {
            title: "How a request reaches the directory, step by step",
            label: "diagram",
            wide: true,
            p { class: "mb-3 text-sm text-base-content/80",
                "Every request goes through slapd from left to right: first how the connection is protected, then who the client is, then what that identity may do, and only then the data. The Encryption tile explains step 1, the Authentication tile steps 2 and 3."
            }
            // The svg scales with the modal, so the clickable layers over its
            // linked phrases are placed in percent of the drawing.
            div { class: "relative mx-auto w-full max-w-[1200px]",
            svg {
                view_box: "0 0 {W} {H}",
                class: "block h-auto w-full",
                role: "img",
                "aria-label": "Five kinds of client connect to slapd, where each request passes encryption, bind, access rules and then reaches the data",
                // slapd around its four stages.
                rect {
                    x: "480", y: "10", width: "{W - 490.0}", height: "{H - 20.0}", rx: "10",
                    class: "fill-base-200/40 stroke-base-content/30",
                    stroke_width: "1.2",
                }
                text { x: "500", y: "36", font_size: "15", font_weight: "600", class: "fill-base-content",
                    "slapd on this machine"
                }
                for (i , (x , w , head , lines)) in STAGES.iter().enumerate() {
                    g { key: "s{i}",
                        rect {
                            x: "{x}", y: "{STAGE_TOP}", width: "{w}", height: "{STAGE_H}", rx: "8",
                            class: "fill-base-100 stroke-base-content/30",
                            stroke_width: "1",
                        }
                        text { x: "{x + 10.0}", y: "{STAGE_TOP + 24.0}", font_size: "13", font_weight: "600", class: "text-red-orange", fill: "currentColor",
                            "{head}"
                        }
                        for (j , line) in lines.iter().enumerate() {
                            text {
                                key: "l{j}",
                                x: "{x + 10.0}",
                                y: "{line_y(j)}",
                                font_size: "{LINE_FONT}",
                                class: "fill-base-content/80",
                                style: "white-space: pre",
                                match LINKS.iter().find_map(|(p, _)| line.split_once(p).map(|(a, b)| (a, *p, b))) {
                                    Some((before, phrase, after)) => rsx! {
                                        tspan { "{before}" }
                                        tspan { class: "fill-primary underline", "{phrase}" }
                                        tspan { "{after}" }
                                    },
                                    None => rsx! { "{line}" },
                                }
                            }
                        }
                        // Arrow on to the next stage.
                        if i + 1 < STAGES.len() {
                            line {
                                x1: "{x + w}", y1: "{stage_mid}", x2: "{STAGES[i + 1].0 - 2.0}", y2: "{stage_mid}",
                                class: "stroke-base-content/60",
                                stroke_width: "1.5",
                            }
                            polygon { points: arrowhead(STAGES[i + 1].0, stage_mid), class: "fill-base-content/60" }
                        }
                    }
                }
                for (i , (name , bind , wire , local)) in clients.iter().enumerate() {
                    {
                        let y = ROW0 + i as f64 * ROW_STEP;
                        let mid = y + CLIENT_H / 2.0;
                        let x1 = CLIENT_X + CLIENT_W;
                        let warn = i == 0 && app_plain;
                        rsx! {
                            g { key: "c{i}",
                                rect {
                                    x: "{CLIENT_X}", y: "{y}", width: "{CLIENT_W}", height: "{CLIENT_H}", rx: "8",
                                    class: "fill-base-200 stroke-base-content/30",
                                    stroke_width: "1",
                                }
                                text { x: "{CLIENT_X + 12.0}", y: "{y + 24.0}", font_size: "14", font_weight: "600", class: "fill-base-content",
                                    "{name}"
                                }
                                text { x: "{CLIENT_X + 12.0}", y: "{y + 44.0}", font_size: "12", class: "fill-base-content/70",
                                    "{bind}"
                                }
                                line {
                                    x1: "{x1}", y1: "{mid}", x2: "{STAGE_X - 2.0}", y2: "{mid}",
                                    class: if warn { "stroke-error" } else { "stroke-base-content/60" },
                                    stroke_width: "1.5",
                                    stroke_dasharray: if *local { "5 4" } else { "none" },
                                }
                                polygon {
                                    points: arrowhead(STAGE_X, mid),
                                    class: if warn { "fill-error" } else { "fill-base-content/60" },
                                }
                                text {
                                    x: "{(x1 + STAGE_X) / 2.0}", y: "{mid - 7.0}", font_size: "11.5", text_anchor: "middle",
                                    class: if warn { "fill-error" } else { "fill-base-content/80" },
                                    "{wire}"
                                }
                            }
                        }
                    }
                }
            }
            for (key , x , y , w , term) in link_boxes() {
                {
                    let style = format!(
                        "left: {}%; top: {}%; width: {}%; height: {}%",
                        x / W * 100.0,
                        (y - LINE_FONT - 2.0) / H * 100.0,
                        w / W * 100.0,
                        (LINE_FONT + 6.0) / H * 100.0,
                    );
                    rsx! {
                        div { key: "{key}", class: "absolute [&>button]:h-full [&>button]:w-full", style: "{style}",
                            Term { term, label: "", trigger: rsx! { span {} } }
                        }
                    }
                }
            }
            }
            p { class: INFO_PARA_CLASS,
                "This app's line is read live from the backend; the rest is how openldap.nix sets the server up. The socket line is dashed because it never leaves the machine, so it needs no encryption. The other clients choose for themselves whether to use TLS: the server offers it but does not yet demand it."
            }
        }
    }
}
