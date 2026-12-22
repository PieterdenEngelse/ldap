//! Identification, one page per operating system: the header's
//! Identification menu opens these. Each is a place for tiles on it; the
//! Linux page has one tile per NSS source of directory accounts, and the
//! Windows page has one tile per way of logging in to Windows with
//! directory accounts, each linking to its own sub-page.
use super::tile::{Tile, H4};
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;
use dioxus_router::Link;

/// Slug, title.
const PAGES: [(&str, &str); 2] = [("linux", "Linux"), ("windows", "Windows")];

/// The Windows options, for identification only - where Windows gets the
/// account, its SID and its groups. How the password is checked is on the
/// Authentication page (auth_windows.rs). Slug, title, where the account
/// comes from, trade-off.
const WINDOWS: [(&str, &str, &str, &str); 4] = [
    (
        "active-directory",
        "Active Directory",
        "Accounts live in AD, each with its SID (objectSid) and its groups; Windows builds the user's token from them at login. Linux identifies the same accounts through SSSD, mapping each SID to a uid and gid or reading uidNumber and gidNumber.",
        "One account store for Windows, Linux and macOS; needs Windows Server licences.",
    ),
    (
        "samba-ad",
        "Samba AD domain controller",
        "Samba keeps the accounts in its own directory, with SIDs and groups as AD has them; Windows reads them the same way. Linux identifies them through SSSD or winbind.",
        "The accounts are Samba's, not OpenLDAP's: keeping the two in step is a separate job.",
    ),
    (
        "credential-provider",
        "Credential provider",
        "The directory account is mapped onto a local Windows account, created at the first login, with a SID local to that machine. pGina can put it in local groups by its LDAP groups.",
        "Each machine has its own copy of the account with its own SID: file permissions and profiles do not carry from one machine to the next.",
    ),
    (
        "kerberos-trust",
        "Kerberos realm trust",
        "Each Kerberos principal is mapped onto a local Windows account with ksetup /mapuser - one by one, or * * for local accounts of the same name. The user is that local account, with its SID and local groups.",
        "The local accounts must exist on every machine; the directory supplies no groups.",
    ),
];

/// The Linux options, for identification only - where Linux gets the user's
/// uid, primary group, home, shell and groups (NSS). How the password is
/// checked (PAM) is not here. Slug, title, where the account comes from,
/// trade-off. Source: docs/ldap-cross-platform-authentication.md, Linux.
const LINUX: [(&str, &str, &str, &str); 3] = [
    (
        "sssd",
        "SSSD",
        "NSS's sss module asks the sssd daemon, which reads the user from plain LDAP (posixAccount: uid, uidNumber, gidNumber, homeDirectory, loginShell), FreeIPA or Active Directory (uidNumber and gidNumber, or the SID mapped to an id), with the user's groups. It caches them, so getent passwd jdoe still answers with no network. /etc/nsswitch.conf: passwd: files sss.",
        "The default on Fedora, RHEL, Debian, Ubuntu and SUSE, and on NixOS through services.sssd; several directories in one daemon. More to configure, and a changed group shows only when the cache expires (sss_cache -E clears it).",
    ),
    (
        "nslcd",
        "nslcd (nss-pam-ldapd)",
        "NSS's ldap module asks the nslcd daemon, which searches one LDAP server for posixAccount and posixGroup entries. /etc/nsswitch.conf: passwd: files ldap.",
        "Small and simple, for plain LDAP only. No cache: while the server is down, directory users are unknown to the machine.",
    ),
    (
        "winbind",
        "Winbind (Samba)",
        "NSS's winbind module asks winbindd on a machine joined to an Active Directory or Samba AD domain. It maps each account's SID to a uid and gid (idmap backends rid, ad, autorid), or reads uidNumber and gidNumber. /etc/nsswitch.conf: passwd: files winbind.",
        "Needs a domain, not plain OpenLDAP. The choice for Samba file servers whose share permissions use Windows identities; for identities alone SSSD's ad provider is simpler.",
    ),
];

/// One OS's options.
fn options(os: &str) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    match os {
        "linux" => &LINUX,
        "windows" => &WINDOWS,
        _ => &[],
    }
}

fn heading(os_title: &'static str, title: &str, parent: Option<Route>) -> Element {
    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            span { class: "text-sm text-base-content/70", "Identification" }
            span { class: "text-base-content/50", "/" }
            match parent {
                Some(to) => rsx! {
                    Link { class: "link link-primary text-sm", to, "{os_title}" }
                    span { class: "text-base-content/50", "/" }
                },
                None => rsx! {},
            }
            h1 { class: "text-2xl font-semibold", "{title}" }
        }
    }
}

/// /identification/:os
#[component]
pub fn Identification(os: String) -> Element {
    let Some((slug, title)) = PAGES.iter().find(|p| p.0 == os).copied() else {
        return rsx! { p { "No such page: {os}" } };
    };
    rsx! {
        {heading(title, title, None)}
        if slug == "linux" {
            p { class: "mb-4 max-w-4xl text-sm text-base-content/80",
                "Linux identifies an account by its uid number; the name, primary group, home directory and shell come with it, and the groups by their gid numbers. Programs ask NSS for them, and /etc/nsswitch.conf says where NSS looks: the local files first, then a directory through a daemon. The choices:"
            }
            div { class: "flex flex-wrap items-stretch gap-4",
                for (key, name, how, trade) in LINUX {
                    Tile {
                        key: "{key}",
                        title: name,
                        to: Route::IdentificationOption { os: "linux".into(), option: key.into() },
                        summary: how.to_string(),
                        div { class: "max-w-2xl",
                            h4 { class: H4, "Where the account comes from" }
                            p { class: INFO_PARA_CLASS, "{how}" }
                            h4 { class: "{H4} mt-4", "Trade-off" }
                            p { class: INFO_PARA_CLASS, "{trade}" }
                        }
                    }
                }
            }
        }
        if slug == "windows" {
            p { class: "mb-4 max-w-4xl text-sm text-base-content/80",
                "Windows identifies an account by its SID, its security identifier; the name, the groups and the profile hang off it. A local account comes from the machine's own account database, a domain account from a domain controller. Windows does not read accounts from OpenLDAP or 389 DS. The choices:"
            }
            div { class: "flex flex-wrap items-stretch gap-4",
                for (key, name, how, trade) in WINDOWS {
                    Tile {
                        key: "{key}",
                        title: name,
                        to: Route::IdentificationOption { os: "windows".into(), option: key.into() },
                        summary: how.to_string(),
                        div { class: "max-w-2xl",
                            h4 { class: H4, "Where the account comes from" }
                            p { class: INFO_PARA_CLASS, "{how}" }
                            h4 { class: "{H4} mt-4", "Trade-off" }
                            p { class: INFO_PARA_CLASS, "{trade}" }
                        }
                    }
                }
            }
            p { class: "mt-4 max-w-4xl text-sm text-base-content/80",
                "How the password is checked at a Windows login: "
                Link { class: "link link-primary", to: Route::AuthenticationSub { sub: "windows-logins".into() }, "Windows logins, on the Authentication page" }
                "."
            }
        }
    }
}

/// /identification/:os/:option - one option's own page, a place for tiles
/// on it.
#[component]
pub fn IdentificationOption(os: String, option: String) -> Element {
    let found = options(&os).iter().find(|o| o.0 == option);
    let os_page = PAGES.iter().find(|p| p.0 == os);
    let (Some((_, name, how, _)), Some((os_slug, os_title))) = (found.copied(), os_page.copied())
    else {
        return rsx! { p { "No such page: {os}/{option}" } };
    };
    rsx! {
        {heading(os_title, name, Some(Route::Identification { os: os_slug.into() }))}
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80", "{how}" }
    }
}
