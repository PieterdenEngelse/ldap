//! The 389 DS page's diagram: the path a request takes through ns-slapd,
//! 389 DS's server - encryption, bind, access control, plugins, data - and
//! replication out to other servers. The counterpart of the Security page's
//! slapd diagram. It shows a default instance, not one read live.
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

const W: f64 = 1410.0;
const H: f64 = 560.0;
const CLIENT_X: f64 = 10.0;
const CLIENT_W: f64 = 230.0;
const CLIENT_H: f64 = 58.0;
const ROW0: f64 = 60.0;
const ROW_STEP: f64 = 85.0;
/// Where the wires end: the left edge of the encryption stage.
const STAGE_X: f64 = 470.0;
const STAGE_TOP: f64 = 50.0;
const STAGE_H: f64 = 410.0;
/// The box around the stages: ns-slapd.
const SERVER_X: f64 = 450.0;
const SERVER_BOTTOM: f64 = 475.0;

/// The five stages inside ns-slapd: x, width, heading, lines under it.
const STAGES: [(f64, f64, &str, &[&str]); 5] = [
    (
        470.0,
        165.0,
        "1 · Encryption",
        &[
            "certificate in the",
            "instance's NSS",
            "database",
            "",
            "StartTLS on port 389",
            "LDAPS on port 636",
            "",
            "nsslapd-minssf can",
            "demand it",
        ],
    ),
    (
        665.0,
        175.0,
        "2 · Bind: who are you",
        &[
            "a password is checked",
            "against its PBKDF2 hash",
            "",
            "password policy:",
            "expiry, lockout",
            "",
            "ldapi autobind: root",
            "becomes Directory",
            "Manager",
            "",
            "→ one identity (a dn)",
            "for the connection",
        ],
    ),
    (
        870.0,
        180.0,
        "3 · Access control",
        &[
            "aci attributes in the",
            "entries themselves,",
            "inherited down the tree",
            "",
            "deny beats allow",
            "no aci allows it:",
            "refused",
            "",
            "Directory Manager",
            "bypasses every aci",
            "→ allowed, or nothing",
        ],
    ),
    (
        1080.0,
        165.0,
        "4 · Plugins",
        &[
            "memberOf",
            "referential integrity",
            "DNA: next uidNumber",
            "attribute uniqueness",
            "managed entries",
            "",
            "before and after each",
            "change; OpenLDAP",
            "calls these overlays",
        ],
    ),
    (
        1275.0,
        115.0,
        "5 · Data",
        &[
            "one backend per",
            "suffix: userRoot",
            "",
            "LMDB (default",
            "since 3.0) or",
            "Berkeley DB",
            "",
            "cn=config:",
            "dse.ldif",
            "",
            "changelog",
        ],
    ),
];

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

/// A down-pointing arrowhead whose tip is at (x, y).
fn arrowhead_down(x: f64, y: f64) -> String {
    format!("{x},{y} {},{} {},{}", x - 4.5, y - 9.0, x + 4.5, y - 9.0)
}

/// Clients: name, how it binds, label on its wire, dashed (never on a network).
const CLIENTS: [(&str, &str, &str, bool); 5] = [
    (
        "An application",
        "its service account, password",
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
        "Directory Manager",
        "the root dn, password",
        "TLS if the client asks",
        false,
    ),
    (
        "Web console, dsconf",
        "Directory Manager",
        "LDAPS, or the socket",
        false,
    ),
    (
        "root on the machine",
        "ldapi autobind",
        "ldapi socket, no network",
        true,
    ),
];

#[component]
pub fn Ds389Diagram() -> Element {
    let stage_mid = STAGE_TOP + STAGE_H / 2.0;
    let (data_x, data_w, _, _) = STAGES[4];
    let repl_x = 1000.0;
    let repl_y = 500.0;
    let repl_w = W - 10.0 - repl_x;
    rsx! {
        InfoButton {
            title: "How a request reaches a 389 DS directory, step by step",
            label: "diagram",
            wide: true,
            p { class: "mb-3 text-sm text-base-content/80",
                "Every request goes through ns-slapd, 389 DS's server, from left to right: how the connection is protected, who the client is, what that identity may do, the plugins that act on a change, and only then the data. Changes go on from the changelog to the other servers. Compare the Security page's diagram of OpenLDAP's slapd: the same steps, other names."
            }
            div { class: "mx-auto w-full", style: "max-width: calc((100vh - 13rem) * {W} / {H})",
                svg {
                    view_box: "0 0 {W} {H}",
                    class: "block h-auto w-full",
                    role: "img",
                    "aria-label": "Five kinds of client connect to ns-slapd, where each request passes encryption, bind, access control and plugins and then reaches the data; changes replicate to other 389 DS servers",
                    // ns-slapd around its five stages.
                    rect {
                        x: "{SERVER_X}", y: "10", width: "{W - 10.0 - SERVER_X}", height: "{SERVER_BOTTOM - 10.0}", rx: "10",
                        class: "fill-base-200/40 stroke-base-content/30",
                        stroke_width: "1.2",
                    }
                    text { x: "{STAGE_X}", y: "36", font_size: "15", font_weight: "600", class: "fill-base-content",
                        "ns-slapd: one 389 DS instance"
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
                                text { key: "l{j}", x: "{x + 10.0}", y: "{line_y(j)}", font_size: "{LINE_FONT}", class: "fill-base-content/80",
                                    "{line}"
                                }
                            }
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
                    // Replication: from the changelog to the other servers.
                    line {
                        x1: "{data_x + data_w / 2.0}", y1: "{STAGE_TOP + STAGE_H}", x2: "{data_x + data_w / 2.0}", y2: "{repl_y - 2.0}",
                        class: "stroke-base-content/60",
                        stroke_width: "1.5",
                    }
                    polygon { points: arrowhead_down(data_x + data_w / 2.0, repl_y), class: "fill-base-content/60" }
                    rect {
                        x: "{repl_x}", y: "{repl_y}", width: "{repl_w}", height: "50", rx: "8",
                        class: "fill-base-200 stroke-base-content/30",
                        stroke_width: "1",
                    }
                    text { x: "{repl_x + 12.0}", y: "{repl_y + 21.0}", font_size: "14", font_weight: "600", class: "fill-base-content",
                        "Other 389 DS servers"
                    }
                    text { x: "{repl_x + 12.0}", y: "{repl_y + 40.0}", font_size: "12", class: "fill-base-content/70",
                        "multi-supplier replication: each can take changes"
                    }
                    for (i , (name , bind , wire , local)) in CLIENTS.iter().enumerate() {
                        {
                            let y = ROW0 + i as f64 * ROW_STEP;
                            let mid = y + CLIENT_H / 2.0;
                            let x1 = CLIENT_X + CLIENT_W;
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
                                        class: "stroke-base-content/60",
                                        stroke_width: "1.5",
                                        stroke_dasharray: if *local { "5 4" } else { "none" },
                                    }
                                    polygon { points: arrowhead(STAGE_X, mid), class: "fill-base-content/60" }
                                    text { x: "{(x1 + SERVER_X) / 2.0}", y: "{mid - 7.0}", font_size: "11.5", text_anchor: "middle", class: "fill-base-content/80",
                                        "{wire}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "A default instance, as a new 389 DS sets it up - not read from a running server. The socket line is dashed because it never leaves the machine. Where OpenLDAP differs: access rules live in cn=config (olcAccess) rather than as aci attributes in the data, overlays do the plugins' work, and replication is syncrepl rather than a changelog the servers exchange."
            }
        }
    }
}
