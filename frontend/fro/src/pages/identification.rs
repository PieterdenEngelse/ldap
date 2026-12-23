//! Identification, one page per operating system: the header's
//! Identification menu opens these. Each is a place for tiles on it; the
//! Linux page has one tile per NSS source of directory accounts, and the
//! Windows page has one tile per way of logging in to Windows with
//! directory accounts, each linking to its own sub-page.
use super::tile::{Tile, H4};
use crate::app::Route;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

/// The modals of the Linux intro's linked words.
const IDENTIFIES: &str = "Identifying says which account this is: its uid, its name, its groups. It checks nothing - whether the person really is that account is authentication, PAM's job, on the Authentication pages.\n\nThe kernel knows only numbers: files and processes carry a uid and a gid, and ls, ps and id turn them into names through NSS. Two machines that give jdoe the same uid treat her files as one owner's - which is why a directory hands out each uidNumber once, for every machine.";
const PRIMARY_GROUP: &str = "The group in the account's own gidNumber: the fourth field of its /etc/passwd line, or gidNumber on its posixAccount entry. Files the user creates get this group, and the user belongs to it without being listed as a member.\n\nEvery other group is a supplementary group, found the other way round: posixGroup entries that name the user in memberUid (or member, with the rfc2307bis schema). id jdoe shows both: gid= is the primary group, groups= all of them.";
const NSS: &str = "The C library's lookup for users, groups and host names. Every getpwnam, id, ls -l and ps goes through it. /etc/nsswitch.conf lists the sources in order: passwd: files sss means local accounts first, then SSSD.\n\nNSS only answers who someone is - user id, groups, home, shell. It never checks a password; that is PAM.";

/// The primary group against the supplementary groups, by what each does:
/// what, primary, supplementary.
const GROUP_DIFF: [(&str, &str, &str); 8] = [
    (
        "Access checks (files, devices, sockets)",
        "counts",
        "counts the same",
    ),
    (
        "Owner of new files and directories",
        "yes: they get this group, the process's effective gid",
        "never, unless the directory has the setgid bit, which gives its own group instead",
    ),
    (
        "Disk quota by group",
        "new files count against it, since they carry its gid",
        "only for files already in that group",
    ),
    (
        "New IPC objects (shared memory, message queues)",
        "get this group",
        "no",
    ),
    (
        "NFS v3, AUTH_SYS",
        "always sent",
        "at most 16 sent; the rest are silently dropped, and access through them fails",
    ),
    (
        "Changing it in a running session",
        "newgrp and sg switch it for one shell",
        "fixed at login: a group added or removed counts from the next login",
    ),
    (
        "Taking it away",
        "only by changing the account itself",
        "by removing the user from the group",
    ),
    (
        "chgrp a file to it",
        "allowed",
        "allowed: chgrp works to any group the user is in",
    ),
];

/// The Primary group modal's table: what the primary group does that the
/// others do not.
#[component]
fn PrimaryGroupDiff() -> Element {
    rsx! {
        // mt-4 here: H4 drops its own top margin as a first child.
        div { class: "mt-4 max-w-4xl",
            h4 { class: H4, "What it does differently" }
            p { class: INFO_PARA_CLASS,
                "For permissions there is no difference: the kernel checks a file's group against the primary group and every supplementary group alike. The primary group differs in what else it does:"
            }
            table { class: "table table-sm mt-2 text-sm",
                thead { tr { th { "What" } th { "Primary group" } th { "Supplementary groups" } } }
                tbody {
                    for (what, primary, other) in GROUP_DIFF {
                        tr { key: "{what}",
                            td { class: "align-top font-medium", "{what}" }
                            td { class: "align-top", "{primary}" }
                            td { class: "align-top", "{other}" }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "In short: the primary group decides who owns what the user creates, supplementary groups decide what the user may reach. Hence a shared project folder gets its group with the setgid bit (chmod g+s): files made in it take the project group, not each user's primary group."
            }
        }
    }
}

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

/// The identity provider tile, one per OS, after the options: it
/// identifies the user to applications, not to the machine. Same shape as
/// an option: slug, title, where the account comes from, trade-off.
type Opt = (&'static str, &'static str, &'static str, &'static str);
const IDP_LINUX: Opt = (
    "identity-provider",
    "Identity provider",
    "Keycloak, Authentik, Authelia or Dex, running on Linux as a service or a container, reads the account from LDAP and tells web applications who the user is, in a signed token: the name, mail, groups and a stable id (entryUUID). The applications never read the directory themselves.",
    "It identifies the user to applications, not to the machine: Linux itself still gets the uid and groups through NSS, from SSSD or nslcd. Ubuntu's authd is the exception, a desktop login whose account comes from an OIDC provider such as Entra ID or Google.",
);
const IDP_WINDOWS: Opt = (
    "identity-provider",
    "Identity provider",
    "AD FS, a Windows Server role, or Microsoft Entra ID tells applications who the domain user is, in a signed token: the user principal name, a stable id (objectGUID), and the groups as claims. Keycloak and the other Linux identity providers can read Active Directory over LDAP the same way.",
    "It identifies the user to applications, not to Windows: the login still gets its SID and groups from the domain. Entra-joined machines are the exception: there the account Windows logs in with is the Entra ID account itself.",
);

/// The OIDC tile, one per OS: the machine itself takes its accounts from
/// an OpenID Connect provider. Same shape as an option. How the login is
/// checked is on the Authentication pages (authentication_os.rs).
const OIDC_LINUX: Opt = (
    "oidc",
    "OIDC",
    "The account comes from an OpenID Connect provider such as Entra ID, Google or Keycloak instead of a directory. The token names the user (sub, preferred_username, email) and can carry groups, but no uid or gid numbers, and OIDC has no way to list users. So a local daemon creates the user at the first login and makes up the numbers: Ubuntu's authd (NSS module authd), SSSD 2.11's idp provider (id_provider = idp, reading users and groups through the provider's API), or Himmelblau for Entra ID (NSS module himmelblau). /etc/nsswitch.conf: passwd: files authd, sss or himmelblau.",
    "No directory server to run, and the same account as the user's mail and web apps. But the uid is made up on each machine unless the daemon derives it the same way everywhere, so NFS and shared disks need care; getent passwd shows only users who have logged in, and groups are only those the provider sends.",
);
const OIDC_WINDOWS: Opt = (
    "oidc",
    "OIDC",
    "On a machine joined to Microsoft Entra ID the account is the Entra ID account itself, shown as AzureAD\\name. Its SID, S-1-12-1-..., is derived from the account's Entra object id, so it is the same on every machine; Entra groups become SIDs in the token, and Entra roles such as Global Administrator are put in the local Administrators group.",
    "No domain controller to run, and the same account as Microsoft 365. Entra ID is the only OpenID Connect provider Windows takes accounts from: Keycloak, Okta or Google reach it only by being federated behind Entra ID. No OpenLDAP, and no group policy without Intune.",
);

fn oidc(os: &str) -> Option<Opt> {
    match os {
        "linux" => Some(OIDC_LINUX),
        "windows" => Some(OIDC_WINDOWS),
        _ => None,
    }
}

fn idp(os: &str) -> Option<Opt> {
    match os {
        "linux" => Some(IDP_LINUX),
        "windows" => Some(IDP_WINDOWS),
        _ => None,
    }
}

/// An option's tile, linking to its own page.
fn option_tile(os: &'static str, (key, name, how, trade): Opt) -> Element {
    rsx! {
        Tile {
            key: "{key}",
            title: name,
            to: Route::IdentificationOption { os: os.into(), option: key.into() },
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
        div { class: "mb-3 text-sm",
            super::os_diagrams::OsDiagram { kind: "identification", os: slug.to_string() }
        }
        if slug == "linux" {
            p { class: "mb-4 max-w-4xl text-sm text-base-content/80",
                "Linux "
                InfoButton { title: "Identifies: which account this is", label: "identifies", wide: true,
                    body: IDENTIFIES.to_string(),
                    WhereToFind { topic: "nss" }
                }
                " an account by its uid number; the name, "
                InfoButton { title: "Primary group", label: "primary group", wide: true,
                    body: PRIMARY_GROUP.to_string(),
                    PrimaryGroupDiff {}
                    WhereToFind { topic: "primary-group" }
                }
                ", home directory and shell come with it, and the groups by their gid numbers. Programs ask "
                InfoButton { title: "NSS: Name Service Switch", label: "NSS", wide: true,
                    body: NSS.to_string(),
                    WhereToFind { topic: "nss" }
                }
                " for them, and /etc/nsswitch.conf says where NSS looks: the local files first, then a directory through a daemon. The choices:"
            }
            div { class: "flex flex-wrap items-stretch gap-4",
                for o in LINUX {
                    {option_tile("linux", o)}
                }
                {option_tile("linux", IDP_LINUX)}
                {option_tile("linux", OIDC_LINUX)}
            }
        }
        if slug == "windows" {
            p { class: "mb-4 max-w-4xl text-sm text-base-content/80",
                "Windows identifies an account by its SID, its security identifier; the name, the groups and the profile hang off it. A local account comes from the machine's own account database, a domain account from a domain controller. Windows does not read accounts from OpenLDAP or 389 DS. The choices:"
            }
            div { class: "flex flex-wrap items-stretch gap-4",
                for o in WINDOWS {
                    {option_tile("windows", o)}
                }
                {option_tile("windows", IDP_WINDOWS)}
                {option_tile("windows", OIDC_WINDOWS)}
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
    let found = options(&os)
        .iter()
        .copied()
        .chain(idp(&os))
        .chain(oidc(&os))
        .find(|o| o.0 == option);
    let os_page = PAGES.iter().find(|p| p.0 == os);
    let (Some((_, name, how, _)), Some((os_slug, os_title))) = (found, os_page.copied()) else {
        return rsx! { p { "No such page: {os}/{option}" } };
    };
    rsx! {
        {heading(os_title, name, Some(Route::Identification { os: os_slug.into() }))}
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80", "{how}" }
        if option == "identity-provider" {
            div { class: "flex flex-wrap items-stretch gap-4",
                Tile {
                    title: "This box",
                    to: Route::IdpThisBox { os: os_slug.into() },
                    summary: super::idp_this_box::SUMMARY.to_string(),
                    p { class: INFO_PARA_CLASS, "{super::idp_this_box::SUMMARY}" }
                    p { class: INFO_PARA_CLASS,
                        "The page asks the app's backend, live: systemd units or Windows services, processes, the user's podman and docker containers, the usual install folders and config files (their LDAP lines, never a secret), and the OpenID Connect discovery document on the local ports these servers use. Then the machine's own side: the Kerberos ticket, the realm, SSSD, and on Windows the domain and Entra ID join. It also lists what it checked and what it could not read without an administrator."
                    }
                }
                Tile {
                    title: "How to check the identity provider",
                    to: Route::IdpCheck { os: os_slug.into() },
                    summary: super::idp_check::SUMMARY.to_string(),
                    p { class: INFO_PARA_CLASS, "{super::idp_check::SUMMARY}" }
                    p { class: INFO_PARA_CLASS,
                        "The page goes from the bottom up: the directory answers the search, the identity provider reaches the directory and finds the user, it publishes its configuration, the token it issues names the right user, and a change in the directory reaches it."
                    }
                }
            }
        }
    }
}
