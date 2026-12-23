//! SSO: single sign-on, one page per operating system: the header's SSO
//! menu opens these. The tiles come from docs/sso-and-ldap.md: the OS's
//! own sections first, then those that hold on every system. Each tile's
//! title opens its own page, /sso/:os/:topic. Keep them saying what the doc
//! says.
use super::tile::{Tile, H4, PRE};
use crate::app::Route;
use crate::components::{WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

/// Slug, title.
const PAGES: [(&str, &str); 2] = [("linux", "Linux"), ("windows", "Windows")];

/// A tile: which page ("linux", "windows", or "" for both), slug, title,
/// the line on the card.
type TileDef = (&'static str, &'static str, &'static str, &'static str);

const TILES: [TileDef; 17] = [
    ("linux", "running-the-idp", "Running the identity provider", "Keycloak, Authentik, Authelia and Dex run on Linux as a package, a systemd service or a container; NixOS has modules for Keycloak, Authelia and Dex."),
    ("linux", "kerberos-desktop", "Desktop SSO with Kerberos", "With SSSD using Kerberos, the desktop login brings a ticket, and the browser hands it to the identity provider: no login form at all."),
    ("linux", "ssh", "SSH without a password", "The same Kerberos ticket logs in to other machines over SSH, with GSSAPI on both sides."),
    ("linux", "apps-behind-sso", "Putting applications behind SSO", "Applications that speak OIDC or SAML are pointed at the identity provider; for the rest an Apache module or oauth2-proxy logs the user in."),
    ("linux", "desktop-login", "Desktop login through an identity provider", "Logging in to the Linux desktop with OIDC instead of SSSD and LDAP is new: Ubuntu's authd does it against Entra ID and Google."),
    ("windows", "domain-desktop", "Desktop SSO comes with the domain", "A machine joined to Active Directory or Samba AD gets a Kerberos ticket at every login; browsers pass it on, nothing to install."),
    ("windows", "microsoft-idps", "Microsoft's own identity providers", "AD FS signs domain users in to SAML and OIDC applications; Entra ID does the same for cloud applications."),
    ("windows", "iis", "Applications on Windows servers", "IIS has Windows Authentication built in: a domain user opens the site and is logged in."),
    ("windows", "no-domain", "Without a domain", "A machine with local accounts, or logging in against OpenLDAP, holds no domain ticket: web SSO works, with one password typed."),
    ("", "what-the-directory-is-asked", "What the directory is asked", "Identity is a search, authentication a bind; with SSO only the identity provider does either."),
    ("", "same-password", "Same password is not single sign-on", "Applications that each bind to LDAP accept one password, typed in each; SSO asks for it once."),
    ("", "how-a-login-goes", "How an SSO login goes", "The OpenID Connect web flow, from the first click to the ID token, and why the next application needs no form."),
    ("", "protocols", "The protocols", "OpenID Connect, SAML 2.0, Kerberos and CAS: what the application gets from each, and where each is used."),
    ("", "identity-providers", "Identity providers that read LDAP", "Keycloak, Authentik, Authelia, Dex, LemonLDAP::NG, Shibboleth, Apereo CAS, AD FS and Entra ID: where they run and how they use LDAP."),
    ("", "connecting", "Connecting the identity provider to LDAP", "Whatever the server, it asks for the same: the connection, a service account, where the users are, the attribute mapping and the groups."),
    ("", "ldap-only-apps", "Applications that only speak LDAP", "Older tools, network devices and mail servers keep a direct LDAP connection; Authentik's LDAP interface can stand in front of them."),
    ("", "things-to-watch", "Things to watch", "Lockout in two places, sessions that outlive the directory, logout, the identity provider as a single point, drift, and clocks."),
];

const LEAD: &str = "text-sm leading-relaxed text-base-content/80";
const LIST: &str = "mt-2 list-disc space-y-1 pl-5 text-sm leading-relaxed text-base-content/80";

/// A table from rows of text; the first row is the head.
#[component]
fn Rows(rows: Vec<Vec<&'static str>>) -> Element {
    let head = rows.first().cloned().unwrap_or_default();
    rsx! {
        table { class: "table table-sm mt-2 text-sm",
            thead { tr { for h in head { th { key: "{h}", "{h}" } } } }
            tbody {
                for (i , r) in rows.into_iter().skip(1).enumerate() {
                    tr { key: "{i}",
                        for (j , c) in r.into_iter().enumerate() {
                            td { key: "{j}", class: if j == 0 { "align-top font-medium" } else { "align-top" }, "{c}" }
                        }
                    }
                }
            }
        }
    }
}

const FLOW: &str = " Browser          Application          Identity provider          LDAP
    | open app         |                       |                    |
    |----------------->| not logged in:        |                    |
    |<-----------------| go to the IdP         |                    |
    |----------------------------------------->| login form         |
    | user + password  |                       |                    |
    |----------------------------------------->| search for user -->|
    |                  |                       | bind as user ----->|
    |                  |                       | read groups ------>|
    |<-----------------------------------------| back to the app,   |
    |----------------->|                       | with a code        |
    |                  | code -> tokens ------>|                    |
    |                  |<----------------------| ID token: who,     |
    |<-----------------| logged in             | groups             |";

/// A tile's full text: its modal.
fn body(slug: &str) -> Element {
    match slug {
        "running-the-idp" => rsx! {
            p { class: LEAD, "Keycloak, Authentik, Authelia and the others run on Linux, as a package, a systemd service or a container. On NixOS there are modules for Keycloak (services.keycloak), Authelia and Dex." }
            WhereToFind { topic: "sso-server" }
        },
        "kerberos-desktop" => rsx! {
            p { class: LEAD, "A Linux desktop gets a Kerberos ticket at login when SSSD uses Kerberos for passwords: auth_provider = krb5 against an MIT KDC with users in OpenLDAP, or the ipa or ad provider against FreeIPA or Active Directory. klist shows the ticket." }
            h4 { class: "{H4} mt-4", "Telling the browser which hosts to trust" }
            ul { class: LIST,
                li { "Firefox: about:config, network.negotiate-auth.trusted-uris = sso.example.org." }
                li { "Chrome and Chromium: the AuthServerAllowlist policy (a JSON file in /etc/opt/chrome/policies/managed/ or /etc/chromium/policies/managed/), or --auth-server-allowlist." }
            }
            h4 { class: "{H4} mt-4", "The identity provider's side" }
            p { class: INFO_PARA_CLASS, "It needs a service principal HTTP/sso.example.org@REALM and its keytab (kadmin: ktadd on MIT, ipa-getkeytab on FreeIPA). Without Kerberos the user still gets SSO, but types the password once, in the identity provider's form." }
            WhereToFind { topic: "kerberos" }
        },
        "ssh" => rsx! {
            p { class: LEAD, "The ticket from the desktop login also logs in to other machines: GSSAPIAuthentication yes in sshd_config and ssh_config, and a host/ principal in each server's /etc/krb5.keytab." }
            pre { class: PRE, "# /etc/ssh/sshd_config and /etc/ssh/ssh_config\nGSSAPIAuthentication yes\n\nklist          # the ticket from the login\nssh server.example.org   # no password asked" }
            WhereToFind { topic: "ssh" }
        },
        "apps-behind-sso" => rsx! {
            p { class: LEAD, "Applications that speak OIDC or SAML are configured with the identity provider's address. For those that do not, something in front logs the user in and passes the name on in a header:" }
            ul { class: LIST,
                li { "Apache's mod_auth_openidc, for OIDC." }
                li { "Apache's mod_auth_gssapi, for Kerberos." }
                li { "oauth2-proxy in front of nginx." }
            }
        },
        "desktop-login" => rsx! {
            p { class: LEAD, "Logging in to the Linux desktop itself with OIDC, instead of through SSSD and LDAP, is new: Ubuntu's authd does it against Entra ID and Google. Most setups keep SSSD for the desktop and SSO for the web." }
        },
        "domain-desktop" => rsx! {
            p { class: LEAD, "A Windows machine joined to Active Directory or a Samba AD domain gets a Kerberos ticket at every login, with nothing to install. Browsers pass it on:" }
            ul { class: LIST,
                li { "Edge and Chrome: sites in the Local intranet zone (Internet Options > Security, or set by group policy) get the ticket; or the AuthServerAllowlist policy." }
                li { "Firefox: network.negotiate-auth.trusted-uris, or the Authentication policy by group policy." }
            }
            h4 { class: "{H4} mt-4", "An identity provider on Linux" }
            p { class: INFO_PARA_CLASS, "For Keycloak, say, to accept these tickets it needs a service account in AD with the SPN HTTP/sso.example.org (setspn -S) and a keytab made with ktpass. Keycloak then reads the users from AD over LDAP and the tickets over Kerberos." }
            pre { class: PRE, "setspn -S HTTP/sso.example.org EXAMPLE\\svc-keycloak\nktpass -out keycloak.keytab -princ HTTP/sso.example.org@EXAMPLE.ORG `\n  -mapuser EXAMPLE\\svc-keycloak -crypto AES256-SHA1 -ptype KRB5_NT_PRINCIPAL -pass *" }
            WhereToFind { topic: "domain-joined" }
        },
        "microsoft-idps" => rsx! {
            p { class: LEAD, "AD FS, a Windows Server role, signs domain users in to SAML and OIDC applications with the same Kerberos ticket (Windows Integrated Authentication)." }
            p { class: INFO_PARA_CLASS, "Entra ID does the same for cloud applications: Entra-joined and hybrid-joined machines hold a Primary Refresh Token from the desktop login, and domain-joined machines can use Seamless SSO." }
            WhereToFind { topic: "sso-server" }
        },
        "iis" => rsx! {
            p { class: LEAD, "IIS has Windows Authentication (Negotiate) built in: a domain user opens the site and is logged in. For OIDC or SAML, the application itself, or a module for it, talks to the identity provider." }
        },
        "no-domain" => rsx! {
            p { class: LEAD, "A Windows machine that logs in against a local account or against OpenLDAP (through a credential provider such as pGina) holds no Kerberos ticket from a domain. Web SSO still works, but the user types the password once in the identity provider's form." }
        },
        "what-the-directory-is-asked" => rsx! {
            p { class: LEAD, "Any system that logs users in against a directory asks it two things:" }
            Rows { rows: vec![
                vec!["Job", "The question", "How the directory answers"],
                vec!["Identity", "Who is jdoe: name, mail, groups, a stable id?", "a search, by a read-only service account, returning attributes"],
                vec!["Authentication", "Is this really jdoe: is the password right?", "a bind as the user's DN with the password typed, or a Kerberos ticket"],
            ] }
            p { class: INFO_PARA_CLASS, "A login against LDAP is therefore search, then bind: the service account searches for the entry whose uid (or sAMAccountName on Active Directory) is the name typed, then the system binds as that entry's DN with the password. If the bind succeeds, the password was right. What the user may then do is decided from the groups the search returned." }
            p { class: INFO_PARA_CLASS, "With SSO, only the identity provider does this. The applications behind it never talk to the directory." }
        },
        "same-password" => rsx! {
            p { class: LEAD, "An application can do the search and bind itself, with its own login form. Every application that does this accepts the same password, but the user types it in each one. That is same sign-on." }
            Rows { rows: vec![
                vec!["", "Each application binds to LDAP", "SSO through an identity provider"],
                vec!["Logins", "one per application", "one per session, for all applications"],
                vec!["Who sees the password", "every application", "only the identity provider"],
                vec!["LDAP connections", "one service account per application", "one, the identity provider's"],
                vec!["Second factor (MFA)", "each application, if it can", "once, at the identity provider"],
                vec!["Turning a user off", "the directory; sessions already open live on", "the directory and the identity provider's sessions"],
            ] }
        },
        "how-a-login-goes" => rsx! {
            p { class: LEAD, "With OpenID Connect, the usual web flow:" }
            pre { class: PRE, "{FLOW}" }
            p { class: INFO_PARA_CLASS, "The next application sends the browser to the identity provider too, which sees its own session cookie and sends the browser straight back with a new code: no form." }
        },
        "protocols" => rsx! {
            Rows { rows: vec![
                vec!["Protocol", "What the application gets", "Used for"],
                vec!["OpenID Connect (OIDC)", "a signed JSON token (JWT) with the user's name, mail and groups", "new web applications and mobile apps; the default today"],
                vec!["SAML 2.0", "a signed XML assertion, posted through the browser", "enterprise and older web software; many SaaS products"],
                vec!["Kerberos (SPNEGO, Negotiate)", "a ticket from the desktop login session, passed by the browser", "intranet sites; no login form at all"],
                vec!["CAS", "a ticket checked by the application at the CAS server", "universities and older Java applications"],
            ] }
            p { class: INFO_PARA_CLASS, "OAuth 2.0 alone is not a login protocol: it grants access to an API. OIDC is the login layer built on it." }
        },
        "identity-providers" => rsx! {
            Rows { rows: vec![
                vec!["Server", "Runs on", "Speaks", "LDAP use"],
                vec!["Keycloak", "Linux, Windows (Java), containers", "OIDC, SAML, Kerberos", "User federation > LDAP: read-only, writable or unsynced; imports users or looks them up on demand; group and role mappers"],
                vec!["Authentik", "Linux, containers", "OIDC, SAML, proxy", "LDAP source to read users; also serves an LDAP interface for applications that only speak LDAP"],
                vec!["Authelia", "Linux, containers", "OIDC", "LDAP as its user store; a login portal in front of a reverse proxy"],
                vec!["Dex", "Linux, containers", "OIDC", "LDAP connector; small, common in Kubernetes"],
                vec!["LemonLDAP::NG", "Linux", "SAML, OIDC, CAS, Kerberos", "LDAP as user store"],
                vec!["Shibboleth IdP", "Linux, Windows (Java)", "SAML", "LDAP for login and attributes; the standard in research and education"],
                vec!["Apereo CAS", "Linux, Windows (Java)", "CAS, SAML, OIDC", "LDAP for login and attributes"],
                vec!["AD FS", "Windows Server", "SAML, OIDC, WS-Federation, Kerberos", "Active Directory only"],
                vec!["Microsoft Entra ID", "cloud", "SAML, OIDC", "Active Directory through Entra Connect sync"],
            ] }
            WhereToFind { topic: "sso-server" }
        },
        "connecting" => rsx! {
            p { class: LEAD, "Whatever the server, it asks for the same things:" }
            ul { class: LIST,
                li { b { "Connection: " } "ldaps:// on 636, or StartTLS on 389. The identity provider sends every user's password over this connection." }
                li { b { "Service account: " } "a bind DN and password, read-only, allowed to search the users' and groups' subtrees and nothing more. Give it unlimited size limits if it imports all users." }
                li { b { "Where the users are: " } "the users' base DN, a filter such as (objectClass=inetOrgPerson) ((objectClass=user) on AD), and the attribute that is the login name (uid, or sAMAccountName on AD)." }
                li { b { "Attribute mapping: " } "uid to username, mail to e-mail, givenName and sn to the names; a stable id such as entryUUID (objectGUID on AD), so a renamed user stays the same account." }
                li { b { "Groups: " } "groupOfNames with member, posixGroup with memberUid, or the memberOf attribute on the user. The identity provider turns them into a groups claim or roles." }
                li { b { "Writes: " } "read-only is the safe default. Writable lets users change their password or profile through the identity provider, which then needs write rights on those attributes." }
            }
            WhereToFind { topic: "keycloak" }
        },
        "ldap-only-apps" => rsx! {
            p { class: LEAD, "Some software - older tools, network devices, mail servers - can only bind to LDAP. Those keep a direct connection, with their own service account. Authentik's LDAP interface can stand in front of them, so they still authenticate against the identity provider's users and its MFA rules where the client can pass a code." }
        },
        "things-to-watch" => rsx! {
            ul { class: "list-disc space-y-1 pl-5 text-sm leading-relaxed text-base-content/80",
                li { b { "Lockout in two places. " } "OpenLDAP's ppolicy (and AD's lockout policy) locks an account after failed binds; the identity provider has its own brute-force protection. Set one deliberately, or an attacker locks users out through the other." }
                li { b { "Sessions outlive the directory. " } "A user disabled in LDAP keeps any token already issued until it expires. Keep token lifetimes short, and end sessions at the identity provider when someone leaves." }
                li { b { "Logout. " } "Logging out of one application rarely logs out of the others. OIDC and SAML both define single logout; support in applications is uneven." }
                li { b { "The identity provider is now critical. " } "With it down nobody logs in anywhere. Run two, against replicated directory servers." }
                li { b { "Imported users drift. " } "An identity provider that copies users from LDAP shows a deleted or changed user only after its next sync." }
                li { b { "Clocks. " } "Kerberos refuses tickets when clocks differ by more than five minutes, and SAML assertions carry validity times. Run NTP everywhere: chrony or systemd-timesyncd on Linux, the domain hierarchy (w32time) on Windows." }
            }
        },
        _ => rsx! {},
    }
}

fn heading(os: &str, os_title: &'static str, title: Option<&str>) -> Element {
    rsx! {
        div { class: "mb-2 flex flex-wrap items-baseline gap-3",
            span { class: "text-sm text-base-content/70", "SSO" }
            span { class: "text-base-content/50", "/" }
            match title {
                Some(t) => rsx! {
                    Link { class: "link link-primary text-sm", to: Route::Sso { os: os.to_string() }, "{os_title}" }
                    span { class: "text-base-content/50", "/" }
                    h1 { class: "text-2xl font-semibold", "{t}" }
                },
                None => rsx! { h1 { class: "text-2xl font-semibold", "{os_title}" } },
            }
        }
    }
}

/// One row of tiles.
fn tiles(os: &'static str, which: &'static str) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-stretch gap-4",
            for (_, slug, title, summary) in TILES.iter().copied().filter(|t| t.0 == which) {
                Tile {
                    key: "{slug}",
                    title,
                    to: Route::SsoTopic { os: os.into(), topic: slug.into() },
                    summary: summary.to_string(),
                    wide: true,
                    div { class: "[&>p]:max-w-4xl [&>ul]:max-w-4xl [&>pre]:max-w-4xl [&>h4]:max-w-4xl", {body(slug)} }
                }
            }
        }
    }
}

/// /sso/:os
#[component]
pub fn Sso(os: String) -> Element {
    let Some((slug, title)) = PAGES.iter().find(|p| p.0 == os).copied() else {
        return rsx! { p { "No such page: {os}" } };
    };
    rsx! {
        {heading(slug, title, None)}
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80",
            "Single sign-on means logging in once and then using many applications without logging in again. One server, the identity provider, checks who the user is; the applications trust what it tells them and never see the password. LDAP is usually where the identity provider finds the users."
        }
        h2 { class: "mb-2 text-lg font-semibold", "On {title}" }
        {tiles(slug, slug)}
        h2 { class: "mt-6 mb-2 text-lg font-semibold", "On every system" }
        {tiles(slug, "")}
    }
}

/// /sso/:os/:topic - one tile's own page, a place for tiles on it.
#[component]
pub fn SsoTopic(os: String, topic: String) -> Element {
    let page = PAGES.iter().find(|p| p.0 == os).copied();
    let tile = TILES
        .iter()
        .find(|t| t.1 == topic && (t.0 == os || t.0.is_empty()));
    let (Some((slug, os_title)), Some((_, _, title, summary))) = (page, tile.copied()) else {
        return rsx! { p { "No such page: {os}/{topic}" } };
    };
    let topic_slug = tile.map(|t| t.1).unwrap_or_default();
    rsx! {
        {heading(slug, os_title, Some(title))}
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80",
            "{summary}"
            if topic_slug == "how-a-login-goes" {
                " "
                super::sso_flow_diagram::LoginFlowDiagram {}
            }
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            for p in super::sso_parts::parts(topic_slug) {
                Tile {
                    key: "{p.slug}",
                    title: p.title,
                    to: Route::SsoPart { os: slug.into(), topic: topic_slug.into(), part: p.slug.into() },
                    summary: p.summary.to_string(),
                    p { class: LEAD, "{p.about}" }
                }
            }
        }
    }
}

/// /sso/:os/:topic/:part - a part's page: its steps, with the commands.
#[component]
pub fn SsoPart(os: String, topic: String, part: String) -> Element {
    let page = PAGES.iter().find(|p| p.0 == os).copied();
    let tile = TILES
        .iter()
        .find(|t| t.1 == topic && (t.0 == os || t.0.is_empty()))
        .copied();
    let found = super::sso_parts::part(&topic, &part);
    let (Some((slug, os_title)), Some((_, topic_slug, topic_title, _)), Some(p)) =
        (page, tile, found)
    else {
        return rsx! { p { "No such page: {os}/{topic}/{part}" } };
    };
    rsx! {
        div { class: "mb-2 flex flex-wrap items-baseline gap-3",
            span { class: "text-sm text-base-content/70", "SSO" }
            span { class: "text-base-content/50", "/" }
            Link { class: "link link-primary text-sm", to: Route::Sso { os: slug.into() }, "{os_title}" }
            span { class: "text-base-content/50", "/" }
            Link { class: "link link-primary text-sm", to: Route::SsoTopic { os: slug.into(), topic: topic_slug.into() }, "{topic_title}" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{p.title}" }
        }
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80", "{p.about}" }
        div { class: "gap-8 lg:columns-2",
            for (head , text , cmd) in p.steps.iter().copied() {
                div { key: "{head}", class: "mb-5 break-inside-avoid",
                    h4 { class: H4, "{head}" }
                    if !text.is_empty() {
                        p { class: INFO_PARA_CLASS, "{text}" }
                    }
                    if !cmd.is_empty() {
                        pre { class: PRE, "{cmd}" }
                    }
                }
            }
        }
    }
}
