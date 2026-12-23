# Single sign-on and LDAP

2026-12-22

Single sign-on (SSO) means logging in once and then using many applications without logging in again. One server, the identity provider, checks who the user is; the applications trust what it tells them and never see the password. LDAP is usually where the identity provider finds the users.

## What the directory is asked

Any system that logs users in against a directory asks it two things:

| Job | The question | How the directory answers |
| --- | --- | --- |
| Identity | Who is `jdoe`: name, mail, groups, a stable id? | a search, by a read-only service account, returning attributes |
| Authentication | Is this really `jdoe`: is the password right? | a bind as the user's DN with the password typed, or a Kerberos ticket |

A login against LDAP is therefore *search, then bind*: the service account searches for the entry whose `uid` (or `sAMAccountName` on Active Directory) is the name typed, then the system binds as that entry's DN with the password. If the bind succeeds, the password was right. What the user may then do is decided from the groups the search returned.

With SSO, only the identity provider does this. The applications behind it never talk to the directory.

## Same password is not single sign-on

An application can do the search and bind itself, with its own login form. Every application that does this accepts the same password, but the user types it in each one. That is *same sign-on*.

| | Each application binds to LDAP | SSO through an identity provider |
| --- | --- | --- |
| Logins | one per application | one per session, for all applications |
| Who sees the password | every application | only the identity provider |
| LDAP connections | one service account per application | one, the identity provider's |
| Second factor (MFA) | each application, if it can | once, at the identity provider |
| Turning a user off | the directory; sessions already open live on | the directory and the identity provider's sessions |

## How an SSO login goes

With OpenID Connect, the usual web flow:

```
 Browser          Application          Identity provider          LDAP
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
    |<-----------------| logged in             | groups             |
```

The next application sends the browser to the identity provider too, which sees its own session cookie and sends the browser straight back with a new code: no form.

## The protocols

| Protocol | What the application gets | Used for |
| --- | --- | --- |
| OpenID Connect (OIDC) | a signed JSON token (JWT) with the user's name, mail and groups | new web applications and mobile apps; the default today |
| SAML 2.0 | a signed XML assertion, posted through the browser | enterprise and older web software; many SaaS products |
| Kerberos (SPNEGO, "Negotiate") | a ticket from the desktop login session, passed by the browser | intranet sites; no login form at all |
| CAS | a ticket checked by the application at the CAS server | universities and older Java applications |

OAuth 2.0 alone is not a login protocol: it grants access to an API. OIDC is the login layer built on it.

## Identity providers that read LDAP

| Server | Runs on | Speaks | LDAP use |
| --- | --- | --- | --- |
| Keycloak | Linux, Windows (Java), containers | OIDC, SAML, Kerberos | User federation > LDAP: read-only, writable or unsynced; imports users or looks them up on demand; group and role mappers |
| Authentik | Linux, containers | OIDC, SAML, proxy | LDAP source to read users; also serves an LDAP interface for applications that only speak LDAP |
| Authelia | Linux, containers | OIDC | LDAP as its user store; a login portal in front of a reverse proxy |
| Dex | Linux, containers | OIDC | LDAP connector; small, common in Kubernetes |
| LemonLDAP::NG | Linux | SAML, OIDC, CAS, Kerberos | LDAP as user store |
| Shibboleth IdP | Linux, Windows (Java) | SAML | LDAP for login and attributes; the standard in research and education |
| Apereo CAS | Linux, Windows (Java) | CAS, SAML, OIDC | LDAP for login and attributes |
| AD FS | Windows Server | SAML, OIDC, WS-Federation, Kerberos | Active Directory only |
| Microsoft Entra ID | cloud | SAML, OIDC | Active Directory through Entra Connect sync |

## Connecting the identity provider to LDAP

Whatever the server, it asks for the same things:

- **Connection**: `ldaps://` on 636, or StartTLS on 389. The identity provider sends every user's password over this connection.
- **Service account**: a bind DN and password, read-only, allowed to search the users' and groups' subtrees and nothing more. Give it unlimited size limits if it imports all users.
- **Where the users are**: the users' base DN, a filter such as `(objectClass=inetOrgPerson)` (`(objectClass=user)` on AD), and the attribute that is the login name (`uid`, or `sAMAccountName` on AD).
- **Attribute mapping**: `uid` to username, `mail` to e-mail, `givenName` and `sn` to the names; a stable id such as `entryUUID` (`objectGUID` on AD), so a renamed user stays the same account.
- **Groups**: `groupOfNames` with `member`, `posixGroup` with `memberUid`, or the `memberOf` attribute on the user. The identity provider turns them into a `groups` claim or roles.
- **Writes**: read-only is the safe default. Writable lets users change their password or profile through the identity provider, which then needs write rights on those attributes.

## Linux

**Running the identity provider.** Keycloak, Authentik, Authelia and the others run on Linux, as a package, a systemd service or a container. On NixOS there are modules for Keycloak (`services.keycloak`), Authelia and Dex.

**Desktop SSO with Kerberos.** A Linux desktop gets a Kerberos ticket at login when SSSD uses Kerberos for passwords: `auth_provider = krb5` against an MIT KDC with users in OpenLDAP, or the `ipa` or `ad` provider against FreeIPA or Active Directory. `klist` shows the ticket. Browsers then hand it to the identity provider, once told which hosts to trust:

- Firefox: `about:config`, `network.negotiate-auth.trusted-uris` = `sso.example.org`.
- Chrome and Chromium: the `AuthServerAllowlist` policy (a JSON file in `/etc/opt/chrome/policies/managed/` or `/etc/chromium/policies/managed/`), or `--auth-server-allowlist`.

The identity provider needs a service principal `HTTP/sso.example.org@REALM` and its keytab (`kadmin: ktadd` on MIT, `ipa-getkeytab` on FreeIPA). Without Kerberos the user still gets SSO, but types the password once, in the identity provider's form.

**SSH without a password.** The same ticket logs in to other machines: `GSSAPIAuthentication yes` in `sshd_config` and `ssh_config`, and a `host/` principal in each server's `/etc/krb5.keytab`.

**Putting applications behind SSO.** Applications that speak OIDC or SAML are configured with the identity provider's address. For those that do not: Apache's `mod_auth_openidc` (OIDC) or `mod_auth_gssapi` (Kerberos), or `oauth2-proxy` in front of nginx, log the user in and pass the name on in a header.

**Desktop login through an identity provider.** Logging in to the Linux desktop itself with OIDC, instead of through SSSD and LDAP, is new: Ubuntu's `authd` does it against Entra ID and Google. Most setups keep SSSD for the desktop and SSO for the web.

## Windows

**Desktop SSO comes with the domain.** A Windows machine joined to Active Directory or a Samba AD domain gets a Kerberos ticket at every login, with nothing to install. Browsers pass it on:

- Edge and Chrome: sites in the *Local intranet* zone (Internet Options > Security, or set by group policy) get the ticket; or the `AuthServerAllowlist` policy.
- Firefox: `network.negotiate-auth.trusted-uris`, or the `Authentication` policy by group policy.

For an identity provider on Linux (Keycloak, say) to accept these tickets, it needs a service account in AD with the SPN `HTTP/sso.example.org` (`setspn -S`) and a keytab made with `ktpass`. Keycloak then reads the users from AD over LDAP and the tickets over Kerberos.

**Microsoft's own identity providers.** AD FS, a Windows Server role, signs domain users in to SAML and OIDC applications with the same Kerberos ticket (Windows Integrated Authentication). Entra ID does the same for cloud applications: Entra-joined and hybrid-joined machines hold a Primary Refresh Token from the desktop login, and domain-joined machines can use Seamless SSO.

**Applications on Windows servers.** IIS has *Windows Authentication* (Negotiate) built in: a domain user opens the site and is logged in. For OIDC or SAML, the application itself, or a module for it, talks to the identity provider.

**Without a domain.** A Windows machine that logs in against a local account or against OpenLDAP (through a credential provider such as pGina) holds no Kerberos ticket from a domain. Web SSO still works, but the user types the password once in the identity provider's form.

## Applications that only speak LDAP

Some software (older tools, network devices, mail servers) can only bind to LDAP. Those keep a direct connection, with their own service account. Authentik's LDAP interface can stand in front of them, so they still authenticate against the identity provider's users and its MFA rules where the client can pass a code.

## Things to watch

- **Lockout in two places.** OpenLDAP's ppolicy (and AD's lockout policy) locks an account after failed binds; the identity provider has its own brute-force protection. Set one deliberately, or an attacker locks users out through the other.
- **Sessions outlive the directory.** A user disabled in LDAP keeps any token already issued until it expires. Keep token lifetimes short, and end sessions at the identity provider when someone leaves.
- **Logout.** Logging out of one application rarely logs out of the others. OIDC and SAML both define single logout; support in applications is uneven.
- **The identity provider is now critical.** With it down nobody logs in anywhere. Run two, against replicated directory servers.
- **Imported users drift.** An identity provider that copies users from LDAP shows a deleted or changed user only after its next sync.
- **Clocks.** Kerberos refuses tickets when clocks differ by more than five minutes, and SAML assertions carry validity times. Run NTP everywhere: chrony or systemd-timesyncd on Linux, the domain hierarchy (w32time) on Windows.
