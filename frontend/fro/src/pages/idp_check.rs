//! How to check the identity provider: the page the "How to check the
//! identity provider" tile links to, on each OS's Identity provider page
//! (identification.rs). Identification only: does the identity provider
//! find the right account and hand applications the right name, groups and
//! id. Steps run in order, from the directory up to the token.
use super::tile::{H4, PRE};
use crate::app::Route;
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;
use dioxus_router::Link;

/// One step: heading, what it checks, the commands (may be empty).
type Step = (&'static str, &'static str, &'static str);

/// The tile's summary and modal, the same on both OSes.
pub(super) const SUMMARY: &str = "Step by step, from the directory to the token an application receives: does the identity provider find the right account, with the right name, groups and stable id?";

const LINUX: [Step; 6] = [
    (
        "1. The directory answers the identity provider's search",
        "Search with the identity provider's own service account, base DN and filter. If this finds nothing or misses an attribute, the identity provider cannot do better. -W asks for the password, so it stays out of the shell history.",
        "ldapsearch -H ldaps://ldap.example.org \\
  -D cn=sso,ou=services,dc=example,dc=org -W \\
  -b ou=people,dc=example,dc=org '(uid=jdoe)' \\
  uid mail givenName sn entryUUID memberOf",
    ),
    (
        "2. The identity provider reaches the directory",
        "Keycloak: Admin console > User federation > your LDAP provider > Test connection, then Test authentication (binds as the service account). Authentik: Directory > Federation & Social login > the LDAP source shows its last sync. Authelia and Dex have no button: their log says whether the bind worked.",
        "journalctl -u keycloak -e        # or: docker logs keycloak
journalctl -u authelia -e | grep -i ldap",
    ),
    (
        "3. It finds the user",
        "Keycloak: Users > search jdoe. A user from LDAP shows Federation link: your provider; its Attributes tab has LDAP_ID (the entryUUID) and LDAP_ENTRY_DN; its Groups tab the groups the group mapper brought over. The same from the shell with kcadm.sh:",
        "kcadm.sh config credentials --server https://sso.example.org \\
  --realm master --user admin
kcadm.sh get users -r example -q username=jdoe
kcadm.sh get users/<id>/groups -r example",
    ),
    (
        "4. It is up and says who it is",
        "Every OIDC provider publishes its configuration. The issuer must be the address applications are configured with, character for character, or they reject its tokens.",
        "curl -s https://sso.example.org/realms/example/.well-known/openid-configuration \\
  | jq '.issuer, .token_endpoint'",
    ),
    (
        "5. The token names the right user",
        "Sign in as jdoe through a test client and read the ID token. With Keycloak: a client named test with Direct access grants on, for this check only. The token's middle part is base64url JSON. Check sub (the stable id: it must not change when the user is renamed), preferred_username, email and groups (groups needs a group mapper on the client).",
        "read -rs PW
curl -s https://sso.example.org/realms/example/protocol/openid-connect/token \\
  -d grant_type=password -d client_id=test -d scope=openid \\
  -d username=jdoe --data-urlencode password=\"$PW\" \\
  | jq -r '.id_token | split(\".\")[1] | gsub(\"-\";\"+\") | gsub(\"_\";\"/\") | @base64d | fromjson'",
    ),
    (
        "6. A change in the directory reaches it",
        "Change jdoe's mail in LDAP, then look again in step 3 or 5. A provider that imports users shows it only after its next sync (Keycloak: User federation > Synchronize changed users); one that looks users up on each login shows it at once. Turn the test client's Direct access grants off afterwards.",
        "",
    ),
];

const WINDOWS: [Step; 6] = [
    (
        "1. Active Directory has the account right",
        "What AD FS and Entra ID hand on comes from here. Get-ADUser needs the ActiveDirectory module (RSAT). On the user's own machine, whoami shows the same account as Windows sees it.",
        "Get-ADUser jdoe -Properties mail,userPrincipalName,objectGUID,memberOf
whoami /upn
whoami /groups",
    ),
    (
        "2. AD FS is up and says who it is",
        "The service runs on the AD FS server, and every AD FS publishes its OIDC configuration and its SAML metadata. The issuer must be the address the applications are configured with.",
        "Get-Service adfssrv
(Invoke-RestMethod https://adfs.example.org/adfs/.well-known/openid-configuration).issuer
Invoke-WebRequest https://adfs.example.org/FederationMetadata/2007-06/FederationMetadata.xml",
    ),
    (
        "3. It signs the user in",
        "AD FS has a test sign-in page, off by default. Turn it on, open it in a browser on a domain-joined machine, sign in as jdoe, and turn it off again. With the site in the Local intranet zone there is no form: the Kerberos ticket from the Windows login is used, which checks that too.",
        "Set-AdfsProperties -EnableIdpInitiatedSignonPage $true
# browse: https://adfs.example.org/adfs/ls/idpinitiatedsignon.aspx
Set-AdfsProperties -EnableIdpInitiatedSignonPage $false",
    ),
    (
        "4. It hands the application the right claims",
        "Each application is a relying party trust whose rules turn AD attributes into claims: UPN, mail, groups. Read the rules, and after a sign-in read what was issued in the event log: Event Viewer > Applications and Services Logs > AD FS > Admin (and Security, with auditing on).",
        "Get-AdfsRelyingPartyTrust -Name 'My app' | Select-Object -ExpandProperty IssuanceTransformRules
Get-WinEvent -LogName 'AD FS/Admin' -MaxEvents 20",
    ),
    (
        "5. Entra ID knows the user and the machine",
        "On an Entra-joined or hybrid-joined machine, dsregcmd shows whether the login got its token from Entra ID: AzureAdJoined : YES and AzureAdPrt : YES. In the Microsoft Entra admin center, Users > jdoe > Sign-in logs shows each sign-in, the application and what failed.",
        "dsregcmd /status | findstr /i \"AzureAdJoined AzureAdPrt TenantName\"",
    ),
    (
        "6. A Linux identity provider reading AD",
        "Keycloak or another provider reading Active Directory is checked as on the Linux page, with AD's names: sAMAccountName for the login name, objectGUID as the stable id, (objectClass=user) as the filter. From Windows the search of step 1 is:",
        "Get-ADUser -LDAPFilter '(sAMAccountName=jdoe)' -Properties objectGUID,mail,memberOf `
  -Credential (Get-Credential EXAMPLE\\svc-sso)",
    ),
];

/// /identification/:os/identity-provider/check
#[component]
pub fn IdpCheck(os: String) -> Element {
    let (title, steps): (&str, &[Step]) = match os.as_str() {
        "linux" => ("Linux", &LINUX),
        "windows" => ("Windows", &WINDOWS),
        _ => return rsx! { p { "No such page: {os}" } },
    };
    rsx! {
        div { class: "mb-2 flex flex-wrap items-baseline gap-3",
            span { class: "text-sm text-base-content/70", "Identification" }
            span { class: "text-base-content/50", "/" }
            Link { class: "link link-primary text-sm", to: Route::Identification { os: os.clone() }, "{title}" }
            span { class: "text-base-content/50", "/" }
            Link { class: "link link-primary text-sm",
                to: Route::IdentificationOption { os: os.clone(), option: "identity-provider".into() },
                "Identity provider"
            }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "How to check the identity provider" }
        }
        p { class: "mb-4 max-w-4xl text-sm text-base-content/80", "{SUMMARY}" }
        div { class: "gap-8 lg:columns-2",
            for (head, text, cmd) in steps.iter().copied() {
                div { key: "{head}", class: "mb-5 break-inside-avoid",
                    h4 { class: H4, "{head}" }
                    p { class: INFO_PARA_CLASS, "{text}" }
                    if !cmd.is_empty() {
                        pre { class: PRE, "{cmd}" }
                    }
                }
            }
        }
    }
}
