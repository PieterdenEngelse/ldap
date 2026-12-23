//! Authentication, one page per operating system: the header's
//! Authentication menu opens these. One tile per way that operating system
//! checks a login against a directory, each linking to its own sub-page.
//! Who the account is lives on the Identification pages; this is only the
//! password check. Taken from docs/ldap-cross-platform-authentication.md.
use super::tile::{Tile, H4};
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;
use dioxus_router::Link;

struct Opt {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    /// The modal: heading, text.
    sections: &'static [(&'static str, &'static str)],
}

const LINUX: [Opt; 5] = [
    Opt {
        slug: "sssd",
        title: "SSSD",
        summary: "The default daemon: checks logins against LDAP, Kerberos, FreeIPA or Active Directory, and offline from its cache.",
        sections: &[
            ("How it works", "The default on Fedora, RHEL, Debian, Ubuntu and SUSE, and on NixOS through services.sssd. One daemon serves several domains: plain LDAP (id_provider = ldap), Kerberos for passwords (auth_provider = krb5), FreeIPA (ipa) or Active Directory (ad)."),
            ("Talks to", "Any LDAP server, Kerberos, FreeIPA, Active Directory."),
            ("What it gives", "Console, SSH and desktop logins. Its cache lets a laptop log in with no network."),
            ("Configuration", "/etc/sssd/sssd.conf, owned by root with mode 600, or SSSD refuses to start."),
        ],
    },
    Opt {
        slug: "nslcd",
        title: "nslcd (nss-pam-ldapd)",
        summary: "The same against plain LDAP only, without cache or Kerberos: smaller, for a small server.",
        sections: &[
            ("How it works", "Checks logins against plain LDAP only. Choose it for a small server where SSSD's cache and providers are not wanted."),
            ("Talks to", "Any LDAP server."),
            ("What it gives", "Console, SSH and desktop logins, without a cache or Kerberos."),
            ("Configuration", "/etc/nslcd.conf."),
        ],
    },
    Opt {
        slug: "winbind",
        title: "Winbind (Samba)",
        summary: "Logins on a Linux machine that is a real member of an Active Directory or Samba AD domain.",
        sections: &[
            ("How it works", "For machines that must be real members of an Active Directory domain, chiefly Samba file servers whose share permissions use Windows identities. For logins alone SSSD's ad provider is simpler."),
            ("Talks to", "Active Directory or a Samba AD domain controller."),
            ("What it gives", "Logins and file-share identities on a domain-joined Linux machine."),
            ("Configuration", "/etc/samba/smb.conf."),
        ],
    },
    Opt {
        slug: "realmd",
        title: "realmd",
        summary: "Not a login service: discovers an Active Directory or FreeIPA domain, joins it and writes SSSD's configuration.",
        sections: &[
            ("How it works", "Not a login service itself: it discovers the domain, joins the machine to it and writes SSSD's configuration. SSSD then checks the logins."),
            ("Talks to", "Active Directory, FreeIPA."),
        ],
    },
    Opt {
        slug: "oidc",
        title: "OIDC",
        summary: "The login is checked by an OpenID Connect provider such as Entra ID, Google or Keycloak, with its own MFA, instead of a directory.",
        sections: &[
            ("How it works", "PAM hands the login to a daemon that asks the provider. Most use the device authorization grant: the login prompt shows a URL and a code or QR code, the user signs in on a phone or browser at the provider, with its MFA, and the daemon receives the token. Ubuntu's authd (pam_authd) does this, as does SSSD 2.11's idp provider (auth_provider = idp); Himmelblau signs in to Entra ID with the password and MFA directly, or a Hello PIN."),
            ("Talks to", "Entra ID and Google (authd), Entra ID and Keycloak (SSSD), Entra ID (Himmelblau)."),
            ("What it gives", "Desktop and console logins; SSH too, through keyboard-interactive. After the first online login authd asks for a local password, used offline and for later logins."),
            ("Configuration", "authd: a broker per provider under /etc/authd/brokers.d/. SSSD: sssd.conf, id_provider = idp. Himmelblau: /etc/himmelblau/himmelblau.conf."),
        ],
    },
];

const WINDOWS: [Opt; 5] = [
    Opt {
        slug: "active-directory",
        title: "Active Directory",
        summary: "Windows' own directory: logins are Kerberos logins against its domain controllers.",
        sections: &[
            ("How it works", "Windows' own directory; Linux joins it with SSSD, Macs with the AD plugin. Windows logs in through Netlogon and Kerberos, with group policy."),
            ("Trade-off", "The standard answer; needs Windows Server licences."),
        ],
    },
    Opt {
        slug: "samba-ad",
        title: "Samba AD domain controller",
        summary: "Samba 4 as an AD domain controller: Windows logs in against it as against AD.",
        sections: &[
            ("How it works", "Samba 4 implements an AD domain controller: LDAP, Kerberos, DNS, group policy."),
            ("Trade-off", "Windows joins it like AD, Linux and macOS too; its LDAP is Samba's own, not OpenLDAP."),
        ],
    },
    Opt {
        slug: "credential-provider",
        title: "Credential provider",
        summary: "pGina or multiOTP replaces the login box and checks the password with an LDAP bind.",
        sections: &[
            ("How it works", "pGina or the multiOTP Credential Provider replaces the login box and checks the password with an LDAP bind. Works with any LDAP server."),
            ("Trade-off", "No domain, no group policy; the user is mapped onto a local account; projects are small and pGina is little maintained."),
        ],
    },
    Opt {
        slug: "kerberos-trust",
        title: "Kerberos realm trust",
        summary: "ksetup points Windows at an MIT Kerberos realm, whose principals can live in OpenLDAP.",
        sections: &[
            ("How it works", "ksetup points Windows at an MIT Kerberos realm, whose principals can live in OpenLDAP."),
            ("Trade-off", "Each domain account is mapped by hand; rarely worth it."),
        ],
    },
    Opt {
        slug: "oidc",
        title: "OIDC",
        summary: "On an Entra-joined machine the password, Windows Hello or a security key is checked by Microsoft Entra ID over OAuth 2.0 and OpenID Connect.",
        sections: &[
            ("How it works", "Windows sends the login to Entra ID, which checks it and returns a Primary Refresh Token: the machine's proof of the sign-in, which also signs the user in to Microsoft 365 and other Entra apps without asking again. With Web sign-in (Windows 11) the login screen shows the provider's own page, so a federated provider's login and MFA appear there. Offline, Windows uses the cached login."),
            ("Trade-off", "Only Entra ID: Keycloak, Okta or Google check Windows logins only when federated behind Entra ID. Needs an Entra ID tenant; no OpenLDAP."),
        ],
    },
];

fn options(os: &str) -> Option<(&'static str, &'static [Opt])> {
    match os {
        "linux" => Some(("Linux", &LINUX)),
        "windows" => Some(("Windows", &WINDOWS)),
        _ => None,
    }
}

fn heading(title: &str, parent: Option<(&'static str, Route)>) -> Element {
    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            span { class: "text-sm text-base-content/70", "Authentication" }
            span { class: "text-base-content/50", "/" }
            if let Some((name, to)) = parent {
                Link { class: "link link-primary text-sm", to, "{name}" }
                span { class: "text-base-content/50", "/" }
            }
            h1 { class: "text-2xl font-semibold", "{title}" }
        }
    }
}

/// /authentication/:os
#[component]
pub fn AuthenticationOs(os: String) -> Element {
    let Some((title, opts)) = options(&os) else {
        return rsx! { p { "No such page: {os}" } };
    };
    let intro = match os.as_str() {
        "linux" => "Linux asks PAM whether a password is right, and a local daemon answers it against the directory. authselect (Fedora, RHEL) and pam-auth-update (Debian, Ubuntu) write the PAM lines.",
        _ => "A Windows login is a Kerberos login against a domain controller. Windows has no built-in way to log in against OpenLDAP or 389 DS, and they cannot act as a domain controller. On Windows Server, AD LDS is an LDAP server for applications; it cannot log Windows users in either. The choices:",
    };
    rsx! {
        {heading(title, None)}
        div { class: "mb-3 text-sm",
            super::os_diagrams::OsDiagram { kind: "authentication", os: os.clone() }
        }
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80", "{intro}" }
        div { class: "flex flex-wrap items-stretch gap-4",
            for o in opts.iter() {
                Tile {
                    key: "{o.slug}",
                    title: o.title,
                    to: Route::AuthenticationOption { os: os.clone(), option: o.slug.into() },
                    summary: o.summary.to_string(),
                    div { class: "max-w-2xl",
                        for (i, (h, text)) in o.sections.iter().enumerate() {
                            h4 { key: "{h}", class: if i == 0 { H4.to_string() } else { format!("{H4} mt-4") }, "{h}" }
                            p { class: INFO_PARA_CLASS, "{text}" }
                        }
                    }
                }
            }
        }
        p { class: "mt-4 max-w-4xl text-sm text-base-content/80",
            "Who the account is - its name, ID and groups: "
            Link { class: "link link-primary", to: Route::Identification { os: os.clone() }, "Identification, {title}" }
            "."
        }
    }
}

/// /authentication/:os/:option - one option's own page, a place for tiles
/// on it.
#[component]
pub fn AuthenticationOption(os: String, option: String) -> Element {
    let Some((os_title, opts)) = options(&os) else {
        return rsx! { p { "No such page: {os}" } };
    };
    let Some(o) = opts.iter().find(|o| o.slug == option) else {
        return rsx! { p { "No such page: {os}/{option}" } };
    };
    rsx! {
        {heading(o.title, Some((os_title, Route::AuthenticationOs { os: os.clone() })))}
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80", "{o.summary}" }
    }
}
