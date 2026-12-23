//! The "diagram" link on SSO > How an SSO login goes: the OpenID Connect
//! web flow as a sequence diagram - one lifeline per party, one numbered
//! arrow per message. The same flow as the FLOW text in sso.rs.
use super::diagram::head;
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

const W: f64 = 920.0;
const TOP: f64 = 70.0;
const STEP: f64 = 38.0;

/// The parties, left to right: name, x of the lifeline.
const PARTIES: [(&str, f64); 4] = [
    ("Browser", 90.0),
    ("Application", 330.0),
    ("Identity provider", 590.0),
    ("LDAP", 830.0),
];

/// From, to, what goes across.
const MESSAGES: [(usize, usize, &str); 13] = [
    (0, 1, "open the application"),
    (1, 0, "not logged in: go to the identity provider"),
    (0, 2, "follow the redirect"),
    (2, 0, "login form"),
    (0, 2, "user name and password"),
    (2, 3, "search for the user"),
    (2, 3, "bind as the user, with the password"),
    (2, 3, "read the user's groups"),
    (2, 0, "back to the application, with a one-time code"),
    (0, 1, "the code"),
    (1, 2, "code for tokens, server to server"),
    (2, 1, "ID token: who the user is, the groups"),
    (1, 0, "logged in"),
];

#[component]
pub fn LoginFlowDiagram() -> Element {
    let h = TOP + MESSAGES.len() as f64 * STEP + 20.0;
    rsx! {
        InfoButton { title: "How an SSO login goes", label: "diagram", wide: true,
            p { class: "mb-3 text-sm text-base-content/80",
                "The OpenID Connect web flow, top to bottom: each arrow is one message, numbered in the order it happens. Only the identity provider talks to LDAP; the application never sees the password."
            }
            div { class: "mx-auto w-full", style: "max-width: calc((100vh - 15rem) * {W} / {h})",
                svg {
                    view_box: "0 0 {W} {h}",
                    class: "block h-auto w-full",
                    role: "img",
                    "aria-label": "Sequence diagram of an OpenID Connect login between browser, application, identity provider and LDAP",
                    for (i, (name, x)) in PARTIES.iter().enumerate() {
                        g { key: "p{i}",
                            rect { x: "{x - 80.0}", y: "8", width: "160", height: "34", rx: "8",
                                class: "fill-base-100 stroke-base-content/30", stroke_width: "1" }
                            text { x: "{x}", y: "30", text_anchor: "middle", font_size: "13", font_weight: "600",
                                class: "text-red-orange", fill: "currentColor", "{name}" }
                            line { x1: "{x}", y1: "42", x2: "{x}", y2: "{h - 6.0}",
                                class: "stroke-base-content/25", stroke_width: "1", stroke_dasharray: "4 4" }
                        }
                    }
                    for (i, (from, to, label)) in MESSAGES.iter().enumerate() {
                        {
                            let y = TOP + i as f64 * STEP + 14.0;
                            let x1 = PARTIES[*from].1;
                            let x2 = PARTIES[*to].1;
                            let right = x2 > x1;
                            let tip = if right { x2 - 2.0 } else { x2 + 2.0 };
                            let dir = if right { 'r' } else { 'l' };
                            let mid = (x1 + x2) / 2.0;
                            rsx! {
                                g { key: "m{i}",
                                    line { x1: "{x1}", y1: "{y}", x2: "{tip}", y2: "{y}",
                                        class: "stroke-base-content/60", stroke_width: "1.5" }
                                    polygon { points: head(tip, y, dir), class: "fill-base-content/60" }
                                    text { x: "{mid}", y: "{y - 6.0}", text_anchor: "middle", font_size: "12",
                                        class: "fill-base-content/80", "{i + 1}. {label}" }
                                }
                            }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "Steps 6 to 8 are the identity provider's search, as its own service account, then a bind as the user's DN. The next application repeats steps 1 to 3, but the identity provider finds its own session cookie and goes straight to step 9: no form."
            }
        }
    }
}
