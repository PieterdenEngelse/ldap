//! The Authentication tile's diagram: how one bind turns into the
//! connection's identity, on each path this server has - anonymous, simple
//! bind with its Argon2 check, SASL EXTERNAL on the local socket. Describes
//! openldap.nix like BIND_ACCOUNTS in security.rs; change them together.
use super::diagram::{Label, Node, Wire};
use crate::components::{InfoButton, INFO_PARA_CLASS};
use dioxus::prelude::*;

const W: f64 = 1200.0;
const H: f64 = 480.0;
/// Where the three paths split off the request.
const FAN_X: f64 = 225.0;
/// The middle of each path: anonymous, SASL, simple.
const ANON_Y: f64 = 57.0;
const SASL_Y: f64 = 185.0;
const SIMPLE_Y: f64 = 290.0;
/// Columns of the steps along a path, and their width.
const COL: [f64; 3] = [250.0, 490.0, 730.0];
const STEP_W: f64 = 200.0;
const ID_X: f64 = 990.0;

#[component]
pub fn AuthenticationDiagram() -> Element {
    rsx! {
        InfoButton { title: "How a bind becomes an identity, step by step", label: "diagram", wide: true,
            p { class: "mb-3 text-sm text-base-content/80",
                "A bind says who the client is. Each of this server's three ways ends the same: one identity for the connection, or a refusal that leaves it anonymous. What that identity may then do is the Authorisation tile's diagram."
            }
            // As wide as the modal, but never so tall the modal scrolls.
            div { class: "w-full",
                svg {
                    view_box: "0 0 {W} {H}",
                    class: "block h-auto w-full",
                    style: "max-height: calc(100vh - 13rem)",
                    role: "img",
                    "aria-label": "A BindRequest takes one of three paths - anonymous, SASL EXTERNAL, or simple bind with an Argon2 check - and ends in a connection identity or a refusal",
                    Node { x: 10.0, y: 140.0, w: 190.0, h: 120.0, title: "BindRequest",
                        lines: vec!["version 3", "a name: a dn, or empty", "simple or SASL", "→ one of three paths"],
                    }
                    // The fan: one line down the side, an arrow into each path.
                    Wire { points: vec![(200.0, 200.0), (FAN_X, 200.0)], dir: 'r' }
                    line {
                        x1: "{FAN_X}", y1: "{ANON_Y}", x2: "{FAN_X}", y2: "{SIMPLE_Y}",
                        class: "stroke-base-content/60", stroke_width: "1.5",
                    }
                    Wire { points: vec![(FAN_X, ANON_Y), (COL[0] - 2.0, ANON_Y)], dir: 'r' }
                    Wire { points: vec![(FAN_X, SASL_Y), (COL[0] - 2.0, SASL_Y)], dir: 'r' }
                    Wire { points: vec![(FAN_X, SIMPLE_Y), (COL[0] - 2.0, SIMPLE_Y)], dir: 'r' }

                    // Anonymous: nothing to check.
                    Node { x: COL[0], y: 30.0, w: 230.0, h: 55.0, title: "Anonymous",
                        lines: vec!["empty name, empty password"],
                    }
                    Wire { points: vec![(COL[0] + 230.0, ANON_Y), (1090.0, ANON_Y), (1090.0, 108.0)], dir: 'd' }
                    Label { x: 700.0, y: ANON_Y - 7.0, text: "allowed: nothing to check", middle: true }

                    // SASL EXTERNAL over the local socket.
                    Node { x: COL[0], y: 140.0, w: STEP_W, h: 90.0, title: "SASL",
                        lines: vec!["a mechanism by name", "SCRAM, GSSAPI: offered,", "no accounts here"],
                    }
                    Wire { points: vec![(COL[0] + STEP_W, SASL_Y), (COL[1] - 2.0, SASL_Y)], dir: 'r' }
                    Node { x: COL[1], y: 140.0, w: STEP_W, h: 90.0, title: "EXTERNAL, on ldapi",
                        lines: vec!["the kernel names the", "caller: uid 0, gid 0", "no password at all"],
                    }
                    Wire { points: vec![(COL[1] + STEP_W, SASL_Y), (COL[2] - 2.0, SASL_Y)], dir: 'r' }
                    Node { x: COL[2], y: 140.0, w: STEP_W, h: 90.0, title: "A name from that",
                        lines: vec!["gidNumber=0+uidNumber=0,", "cn=peercred,cn=external,", "cn=auth - the olcRootDN"],
                    }
                    Wire { points: vec![(COL[2] + STEP_W, SASL_Y), (ID_X - 2.0, SASL_Y)], dir: 'r' }

                    // Simple bind: find the entry, compare the hash.
                    Node { x: COL[0], y: 255.0, w: STEP_W, h: 70.0, title: "Simple bind",
                        lines: vec!["a dn and its password"],
                    }
                    Wire { points: vec![(COL[0] + STEP_W, SIMPLE_Y), (COL[1] - 2.0, SIMPLE_Y)], dir: 'r' }
                    Node { x: COL[1], y: 255.0, w: STEP_W, h: 70.0, title: "Find the entry",
                        lines: vec!["rule {1}: anonymous may", "auth on userPassword"],
                    }
                    Wire { points: vec![(COL[1] + STEP_W, SIMPLE_Y), (COL[2] - 2.0, SIMPLE_Y)], dir: 'r' }
                    Node { x: COL[2], y: 255.0, w: STEP_W, h: 70.0, title: "Compare the hash",
                        lines: vec!["Argon2, with the stored", "salt and settings"],
                    }
                    Wire { points: vec![(COL[2] + STEP_W, SIMPLE_Y), (ID_X - 2.0, SIMPLE_Y)], dir: 'r' }
                    Label { x: 960.0, y: SIMPLE_Y - 7.0, text: "match", middle: true }

                    // Where a simple bind fails.
                    Wire { points: vec![(COL[0] + 100.0, 325.0), (COL[0] + 100.0, 398.0)], dir: 'd' }
                    Label { x: COL[0] + 108.0, y: 365.0, text: "empty password: 53" }
                    Wire { points: vec![(COL[1] + 100.0, 325.0), (COL[1] + 100.0, 398.0)], dir: 'd' }
                    Label { x: COL[1] + 108.0, y: 365.0, text: "no such entry: 49" }
                    Wire { points: vec![(COL[2] + 100.0, 325.0), (COL[2] + 100.0, 398.0)], dir: 'd' }
                    Label { x: COL[2] + 108.0, y: 365.0, text: "wrong password: 49" }
                    Node { x: COL[0], y: 400.0, w: COL[2] + STEP_W - COL[0], h: 68.0, title: "Refused",
                        lines: vec!["the connection stays anonymous", "an unknown dn and a wrong password give the same 49: no one learns which accounts exist"],
                    }

                    Node { x: ID_X, y: 110.0, w: 200.0, h: 200.0, title: "Connection identity",
                        lines: vec!["a dn, or anonymous", "kept until the next", "bind, or the close", "", "→ the access rules", "decide what it may do", "(Authorisation)"],
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "These are the paths openldap.nix sets up. Not drawn because they are not configured: olcRootPW, a password for the root dn (here only the socket reaches it); olcSecurity simple_bind, which would refuse a simple bind without TLS with 13; and olcAuthzRegexp, which would map a SASL name onto an entry in the tree."
            }
        }
    }
}
