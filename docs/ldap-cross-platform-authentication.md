# LDAP cross-platform authentication services

2026-12-22

A directory holds the users; an authentication service is the program on each machine, or in front of each application, that asks the directory whether a login is right. Each operating system has its own such service, and they do not all speak to the same kind of directory. This page lists them per platform, and the directory choices that serve Linux, macOS and Windows at once.

[Connecting to LDAP](connecting-to-ldap.md) explains the two jobs every one of these services does - identity (a search) and authentication (a bind or a Kerberos ticket) - and how SSSD works inside Linux.

## The services at a glance

| Service | Runs on | Talks to | What it gives |
| --- | --- | --- | --- |
| SSSD | Linux, FreeBSD | any LDAP server, Kerberos, FreeIPA, Active Directory | console, SSH and desktop logins; users and groups for every program; offline login from its cache |
| nslcd (nss-pam-ldapd) | Linux, BSD | any LDAP server | the same, without cache or Kerberos; smaller |
| Winbind (Samba) | Linux, Unix | Active Directory or a Samba AD domain controller | logins and file-share identities on a domain-joined Linux machine |
| realmd | Linux | Active Directory, FreeIPA | not a login service: discovers the domain, joins it and writes SSSD's configuration |
| Directory Utility, LDAPv3 | macOS | any LDAP server with RFC 2307 attributes | Mac logins and users from LDAP |
| Directory Utility, Active Directory | macOS | Active Directory, Samba AD | Mac joined to the domain, with mobile (cached) accounts |
| Windows logon (Netlogon, Kerberos) | Windows | Active Directory, Samba AD | domain logins, group policy; nothing else is supported out of the box |
| Credential providers (pGina, multiOTP) | Windows | any LDAP server | a Windows login checked by an LDAP bind, mapped onto a local account |
| MIT or Heimdal Kerberos KDC | any | can keep its principals in OpenLDAP | tickets every platform understands; single sign-on between machines |
| FreeRADIUS | Linux, BSD | any LDAP server | Wi-Fi (802.1X), VPN and switch logins from any device |
| Keycloak, Authentik, Authelia, Dex | Linux, containers | any LDAP server | web single sign-on (OIDC, SAML) for applications on any platform |

## Linux

Linux reads the directory through NSS (who is this user) and PAM (is the password right), and a local daemon answers both.

- **SSSD** is the default on Fedora, RHEL, Debian, Ubuntu and SUSE, and on NixOS through `services.sssd`. One daemon serves several domains: plain LDAP (`id_provider = ldap`), Kerberos for passwords (`auth_provider = krb5`), FreeIPA (`ipa`) or Active Directory (`ad`). Its cache lets a laptop log in with no network.
- **nslcd** does the same against plain LDAP only. Choose it for a small server where SSSD's cache and providers are not wanted.
- **Winbind** is for machines that must be real members of an Active Directory domain, chiefly Samba file servers whose share permissions use Windows identities. For logins alone SSSD's `ad` provider is simpler.

Configuration: `/etc/sssd/sssd.conf` (owned by root, mode 600, or SSSD refuses to start), `/etc/nslcd.conf`, `/etc/samba/smb.conf`. `authselect` (Fedora, RHEL) and `pam-auth-update` (Debian, Ubuntu) write the PAM and NSS lines.

## macOS

macOS has both a generic LDAP client and an Active Directory client, in **System Settings > Users & Groups > Network Account Server > Edit > Open Directory Utility**, or from the command line with `dsconfigldap` and `dsconfigad`.

- **LDAPv3** connects to OpenLDAP or 389 DS. It expects RFC 2307 attributes (`uidNumber`, `gidNumber`, `homeDirectory`, `loginShell`); its "RFC 2307 (Unix)" mapping template matches a directory built for Linux. Passwords are checked by a bind, so use LDAPS or StartTLS.
- **Active Directory** joins the Mac to a domain and creates mobile accounts, so the user can log in away from the network. It works against Samba AD as well.

Apple has put its newer work into Platform SSO, which signs in against cloud identity providers such as Microsoft Entra ID or Okta, not against an LDAP server. The LDAPv3 and AD plugins still ship but get little attention.

## Windows

A Windows login is a Kerberos login against a domain controller. Windows has no built-in way to log in against OpenLDAP or 389 DS, and they cannot act as a domain controller. The choices:

| Option | How it works | Trade-off |
| --- | --- | --- |
| Active Directory | Windows' own directory; Linux joins it with SSSD, Macs with the AD plugin | the standard answer; needs Windows Server licences |
| Samba AD domain controller | Samba 4 implements an AD domain controller: LDAP, Kerberos, DNS, group policy | Windows joins it like AD, Linux and macOS too; its LDAP is Samba's own, not OpenLDAP |
| Credential provider | pGina or the multiOTP Credential Provider replaces the login box and checks the password with an LDAP bind | no domain, no group policy; the user is mapped onto a local account; projects are small and pGina is little maintained |
| Kerberos realm trust | `ksetup` points Windows at an MIT Kerberos realm, whose principals can live in OpenLDAP | each domain account is mapped by hand; rarely worth it |

On Windows Server, **AD LDS** (Lightweight Directory Services) is an LDAP server for applications. It cannot log Windows users in either.

## One directory for all three

| Setup | Linux | macOS | Windows |
| --- | --- | --- | --- |
| Active Directory | SSSD `ad` or Winbind | AD plugin | native |
| Samba AD domain controller | SSSD `ad` or Winbind | AD plugin | native |
| FreeIPA (389 DS + MIT Kerberos) | SSSD `ipa`, full | LDAPv3 plugin, plus Kerberos | only through a trust with an Active Directory domain |
| OpenLDAP or 389 DS alone | SSSD or nslcd | LDAPv3 plugin | credential provider only |
| OpenLDAP + MIT Kerberos | SSSD `ldap` + `krb5` | LDAPv3 + Kerberos | realm trust, mapped by hand |

When Windows desktops must log in, the directory is Active Directory or Samba AD; OpenLDAP can then be kept for applications and fed from it. Without Windows logins, OpenLDAP or FreeIPA serves Linux and Macs fully.

## Logins that are not desktop logins

Many logins never touch the operating system, and for those the platform does not matter.

- **Web applications** (GLPI, Nextcloud, Grafana, wikis) bind to LDAP themselves, or better, hand login to an SSO server - Keycloak, Authentik, Authelia or Dex - that reads users from LDAP and passes the application an OIDC or SAML token. One login then covers every application, and the application never sees a password.
- **Wi-Fi, VPN and network equipment** ask a RADIUS server. FreeRADIUS checks the user against LDAP. Phones, Macs, Windows and Linux all speak 802.1X.
- **SSH keys** can be kept in the directory (`sshPublicKey`, from the openssh-lpk schema) and served by SSSD's `sss_ssh_authorizedkeys`.

## Picking one

1. Windows desktops must log in with directory accounts: Active Directory, or Samba AD to avoid licences.
2. Linux and Macs only: OpenLDAP or 389 DS with SSSD; FreeIPA when Kerberos, host management and sudo rules are wanted in one install.
3. Mostly web applications: keep the directory you have and put an SSO server in front of it.
4. Every case: TLS on every connection that carries a password (LDAPS on 636, or StartTLS on 389), and a read-only service account for searches.
