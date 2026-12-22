//! The Authentication page's Windows logins tile: how the password is
//! checked when a Windows machine logs in with directory accounts. Where the
//! account itself comes from is on Identification > Windows.
use super::tile::Tile;
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;
use dioxus_router::Link;

/// Option, how it works, trade-off.
const OPTIONS: [(&str, &str, &str); 4] = [
    (
        "Active Directory",
        "Windows' own directory; Linux joins it with SSSD, Macs with the AD plugin",
        "the standard answer; needs Windows Server licences",
    ),
    (
        "Samba AD domain controller",
        "Samba 4 implements an AD domain controller: LDAP, Kerberos, DNS, group policy",
        "Windows joins it like AD, Linux and macOS too; its LDAP is Samba's own, not OpenLDAP",
    ),
    (
        "Credential provider",
        "pGina or the multiOTP Credential Provider replaces the login box and checks the password with an LDAP bind",
        "no domain, no group policy; the user is mapped onto a local account; projects are small and pGina is little maintained",
    ),
    (
        "Kerberos realm trust",
        "ksetup points Windows at an MIT Kerberos realm, whose principals can live in OpenLDAP",
        "each domain account is mapped by hand; rarely worth it",
    ),
];

#[component]
pub(super) fn AuthWindows() -> Element {
    rsx! {
        Tile {
            title: "Windows logins",
            to: Route::AuthenticationSub { sub: "windows-logins".into() },
            summary: "A Windows login is a Kerberos login against a domain controller; OpenLDAP and 389 DS cannot be one. Four ways around it.".to_string(),
            wide: true,
            div { class: "max-w-5xl",
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "A Windows login is a Kerberos login against a domain controller. Windows has no built-in way to log in against OpenLDAP or 389 DS, and they cannot act as a domain controller. The choices:"
                }
                table { class: "table table-sm mt-2 text-sm",
                    thead { tr { th { "Option" } th { "How it works" } th { "Trade-off" } } }
                    tbody {
                        for (name, how, trade) in OPTIONS {
                            tr { key: "{name}",
                                td { class: "font-medium", "{name}" }
                                td { "{how}" }
                                td { "{trade}" }
                            }
                        }
                    }
                }
                p { class: INFO_PARA_CLASS,
                    "Where the account, its SID and its groups come from: "
                    Link { class: "link link-primary", to: Route::Identification { os: "windows".into() }, "Identification > Windows" }
                    "."
                }
            }
        }
    }
}
