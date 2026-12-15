# Connecting to LDAP

2026-12-13

Nothing logs in to LDAP directly: a system in between - SSSD on Linux, the application itself, or a single sign-on server - searches the directory for the user and checks the password with a bind. Windows is the exception: it logs in against Active Directory, which OpenLDAP cannot stand in for.

![Every login reaches the directory through a middleman: Linux logins, login screens and single sign-on apps reach OpenLDAP through SSSD, the application or an SSO server; Windows logins go through a domain controller to Active Directory](connecting-to-ldap.svg)

## Two jobs

Every system that uses a directory asks it two different questions, and they travel by different paths.

| Job | The question | How the directory answers |
| --- | --- | --- |
| Identity | Who is `jdoe`: user id, groups, home directory, shell, display name, mail? | a search, by a service account or anonymously, returning attributes |
| Authentication | Is this really `jdoe`: is the password right? | a bind as the user's DN with the password typed, or a Kerberos ticket |

A third question, what `jdoe` may do, is usually answered by the system itself from the groups it read: group `glpi-users` may log in to GLPI, group `wheel` may use sudo.

The directory never sees the login screen or the web form. It sees LDAP requests from the system in between, which holds a connection to the server, reads users and checks passwords on their behalf.

## Linux and Unix

Linux splits the two jobs between two library layers, and a local daemon answers both from the directory.

**Why two layers.** They answer different questions for different callers. NSS answers "who is uid 1000?" for every program, all the time: `ls -l` turns each file's owner number into a name, `ps` each process's. So it must be fast, and it holds no secrets. PAM answers "is this really jdoe?" only for the few programs that log someone in, and may ask for a password or a second factor. Kept apart, the two can come from different places: names from LDAP and passwords from Kerberos, or local accounts and LDAP side by side. Both came from Sun in the 1990s and every Unix and Linux system took them over.

**Why one daemon.** NSS and PAM modules are libraries loaded into each program that calls them. The early LDAP modules (`nss_ldap`) opened an LDAP connection inside every one of those processes: hundreds of connections, a boot that hung while the server was unreachable, and the service account's password readable by anything that loaded the module. SSSD and nslcd move that work into one daemon. The modules in each program only talk to it over a local socket; the daemon alone holds the connection, the password and the cache.

| Layer | Job | Asks | Configured in |
| --- | --- | --- | --- |
| NSS (Name Service Switch) | identity: `getpwnam`, `getgrnam`, `id`, `ls -l` | `passwd: files sss` means local files first, then SSSD | `/etc/nsswitch.conf` |
| PAM (Pluggable Authentication Modules) | authentication at login, `su`, `sudo`, ssh, screen lock | `pam_sss.so` in the auth and account stacks | `/etc/pam.d/` |

The daemon in between is usually **SSSD** (System Security Services Daemon). It keeps one connection to the server, caches users and groups, and can let a user log in while the server is unreachable (`cache_credentials = True`). The older, smaller alternative is **nslcd** from nss-pam-ldapd, with `pam_ldap` and `/etc/nslcd.conf`.

A minimal SSSD domain for an OpenLDAP server, in `/etc/sssd/sssd.conf` (mode 600):

```
[sssd]
domains = example

[domain/example]
id_provider = ldap
auth_provider = ldap
ldap_uri = ldaps://ldap.example.org
ldap_search_base = dc=example,dc=org
ldap_default_bind_dn = cn=svc-sssd,ou=services,dc=example,dc=org
ldap_default_authtok = <its password>
ldap_tls_cacert = /etc/ssl/certs/ca.pem
cache_credentials = True
```

SSSD refuses to send passwords over an unencrypted connection: `auth_provider = ldap` needs ldaps:// or StartTLS.

### What it reads

A user must carry the `posixAccount` object class, a group `posixGroup`. Without them the entry is not a Unix account, whatever else it holds.

| Attribute | Becomes |
| --- | --- |
| `uid` | the login name |
| `uidNumber`, `gidNumber` | the numeric user id and primary group, unique across the domain |
| `homeDirectory`, `loginShell` | home and shell |
| `gecos` or `cn` | the full name |
| `memberUid` (posixGroup) | the group's members, by login name |
| `userPassword` | checked by a bind, never read |

Sudo rules (`sudoRole` entries) and ssh public keys (`sshPublicKey`, used through `sss_ssh_authorizedkeys`) can come from the directory too, with their schemas loaded.

### Per distribution

| System | Setup |
| --- | --- |
| Debian, Ubuntu | `apt install sssd-ldap libnss-sss libpam-sss`, then `sssd.conf`; `pam-auth-update` adds `pam_sss` |
| RHEL, Fedora | `dnf install sssd-ldap`, then `authselect select sssd` writes NSS and PAM |
| NixOS | `services.sssd.enable = true` with `services.sssd.config`, or `users.ldap.enable` for nslcd |

Check with `getent passwd jdoe` (identity) and `su - jdoe` (authentication).

## Windows

Windows logs users in against Active Directory, not against LDAP as such. A computer is joined to a domain (Settings > Accounts > Access work or school, or `Add-Computer -DomainName example.org`). From then on a login is a Kerberos exchange with a domain controller, and the user's groups arrive in the ticket. LDAP is how the computer and its tools read the directory, not how the password is checked.

| Directory | Can Windows log in against it? |
| --- | --- |
| Active Directory | yes: the normal case |
| Samba 4 as an AD domain controller | yes: Samba speaks AD's protocols, with its own built-in LDAP server |
| OpenLDAP alone | no: it has no Kerberos KDC, Netlogon or group policy |
| OpenLDAP behind a Samba NT4-style domain | yes, but that domain type is legacy and lacks modern Windows features |

Third-party credential providers that check a password with an LDAP bind exist, but they are add-ons outside Windows' own security model.

What works with any LDAP server on Windows: applications. Software that does its own login (a web app, a database, a ticketing tool) binds to OpenLDAP exactly as it would on Linux, as described under Applications.

## Applications

An application with an LDAP login does both jobs itself, almost always in the same pattern, **search then bind**:

1. The user types `jdoe` and a password into the application's form.
2. The application binds as its own **service account** and searches for the user: `(&(objectClass=inetOrgPerson)(uid=jdoe))` under its base DN.
3. Exactly one entry must come back; its DN is now known, such as `uid=jdoe,ou=people,dc=example,dc=org`.
4. The application opens a second connection and binds as that DN with the typed password. Success means the password is right; `invalidCredentials` (49) means it is not.
5. It reads the attributes it needs - name, mail, groups - and creates or updates its own local user record.

The password is never read from the directory; it is only tried in a bind. The simpler **direct bind** skips the search and builds the DN from a template (`uid=%s,ou=people,...`), which breaks as soon as users live in more than one branch.

### Who may log in

Access is usually decided by group, in one of two ways:

| Method | Filter | Needs |
| --- | --- | --- |
| `memberOf` on the user | `(&(uid=jdoe)(memberOf=cn=app-users,ou=groups,dc=example,dc=org))` | the memberOf overlay on the server |
| search the group | `(&(objectClass=groupOfNames)(member=<user DN>))` | nothing extra; one more search |

### Settings every application asks for

| Setting | Typical value |
| --- | --- |
| Server URL | `ldaps://ldap.example.org` or `ldap://` with StartTLS |
| Base DN | `ou=people,dc=example,dc=org` |
| Bind DN and password | the service account, read access only |
| Login attribute | `uid` (OpenLDAP), `sAMAccountName` (Active Directory) |
| User filter | `(objectClass=inetOrgPerson)`, plus a group condition |
| CA certificate | the CA that signed the server's certificate |

### Examples

| Application | Where |
| --- | --- |
| GLPI | Setup > Authentication > LDAP directories: server, base DN, root DN (the bind DN) and its password, connection filter, login field |
| Apache httpd | `mod_authnz_ldap`: `AuthLDAPURL`, `AuthLDAPBindDN`, `Require ldap-group` |
| Nextcloud | the LDAP user and group backend app |
| Grafana | `ldap.toml`: servers, bind DN, search filter, group mappings to roles |
| Keycloak | User federation > LDAP; then every application behind Keycloak logs in by OpenID Connect or SAML |

A single sign-on server such as Keycloak is the other way to hook applications up: only it talks LDAP, and the applications trust its tokens. Users then log in once, and no application ever sees a password.

## What the directory must hold

| For | Object classes | Key attributes |
| --- | --- | --- |
| A person for applications | `inetOrgPerson` | `uid`, `cn`, `sn`, `mail`, `userPassword` |
| A Unix account as well | add `posixAccount` (and `shadowAccount` for password ageing) | `uidNumber`, `gidNumber`, `homeDirectory`, `loginShell` |
| A group for applications | `groupOfNames` | `cn`, `member` (full DNs) |
| A group for Unix | `posixGroup` | `cn`, `gidNumber`, `memberUid` (login names) |
| A service account | `simpleSecurityObject` with `organizationalRole` or `applicationProcess` | `cn`, `userPassword` |

`posixAccount` and `posixGroup` come from the `nis` schema (RFC 2307), or its successor `rfc2307bis`, which lets one group be both `groupOfNames` and `posixGroup`.

### Access rules

Each consumer gets its own service account and only what it needs:

```
to attrs=userPassword
   by self write
   by anonymous auth
   by * none
to dn.subtree="ou=people,dc=example,dc=org"
   by dn.exact="cn=svc-app,ou=services,dc=example,dc=org" read
   by self read
   by * none
```

`by anonymous auth` is what makes step 4 of search then bind work: the bind itself happens before the user is anyone. No service account should be able to read `userPassword`.

## On this server

On this machine only applications use the directory: no operating system login does. `/etc/nsswitch.conf` reads `passwd: files systemd`, and there is no SSSD or nslcd, so Linux accounts stay local.

| Who | Connects as | May | Set in |
| --- | --- | --- | --- |
| GLPI | `cn=svc-glpi,ou=services,dc=example,dc=local` | read the whole tree, never passwords | `/etc/nixos/openldap.nix`, rule `{2}` |
| GLPI users | their own DN, by search then bind | read their own entry, change their own password | rules `{1}` and `{2}` |
| Apache Directory Studio | `cn=admin,ou=services,dc=example,dc=local` | read and write the data tree, not cn=config | rule `{0}` |
| The ldap app | anonymous, plus pde's Unix identity over `ldapi:///` | read the root DSE and schema; read cn=config and cn=Monitor | rules on those databases |
| root | its Unix identity over `ldapi:///` (SASL EXTERNAL) | everything: it is the root DN | `olcRootDN` |

GLPI decides who may log in by group: the memberOf overlay keeps `memberOf` on each user in step with `member` on `groupOfNames` groups, so GLPI's connection filter can ask for `memberOf=cn=glpi-users,...`. A staged module, `~/nixos-staging/glpi-ldapsync/glpi.nix`, adds a nightly `glpi-console ldap:synchronize_users --only-update-existing` that refreshes users already in GLPI; new users still arrive by logging in.

slapd listens on 127.0.0.1 only, ports 389 and 636, so every consumer runs on this machine. A second computer would need slapd to listen on a network address first, with TLS.

## Pitfalls

| Pitfall | What goes wrong | Avoid it by |
| --- | --- | --- |
| Plain ldap:// across a network | the bind sends the password in clear | ldaps:// or StartTLS everywhere a password travels |
| One shared admin bind for every application | a leak in one exposes all; no audit trail | one read-only service account per consumer |
| An empty password | many servers treat a bind with a DN and no password as anonymous, and report success | applications must refuse empty passwords before binding |
| Direct bind with a DN template | users outside the template's branch cannot log in | search then bind |
| Duplicate `uidNumber` | two users own the same files | allocate numbers centrally |
| Server down, no cache | nobody can log in, including admins | SSSD's credential cache; keep a local admin account |
| Deleted user still in a group | `member` points at nothing; logins by group misjudge | the refint overlay, which removes the dangling DN |

## Sources

- [OpenLDAP Admin Guide: access control](https://www.openldap.org/doc/admin26/access-control.html)
- [SSSD documentation: LDAP provider](https://sssd.io/docs/)
- [RFC 2307: using LDAP as a network information service](https://www.rfc-editor.org/rfc/rfc2307)
- This machine: `/etc/nixos/openldap.nix`, `/etc/nsswitch.conf`, `~/nixos-staging/glpi-ldapsync/glpi.nix`
