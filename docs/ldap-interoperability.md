# LDAP interoperability

2026-12-23

## What interoperability means

Any LDAPv3 client can talk to any LDAPv3 server: the wire protocol, search filters and LDIF are standard. What does not carry over is everything around the protocol: schema, server configuration, access rules, password storage and replication.

So a client that searches and binds works against OpenLDAP, 389 DS, OpenDJ and Active Directory alike, provided it is told which attribute and object class names to use. Moving a whole directory from one server to another is the hard part: the data moves as LDIF, the configuration is rewritten by hand.

| Layer | Portable? | Defined by |
| --- | --- | --- |
| Protocol: bind, search, add, modify, delete | Yes | RFC 4511 |
| Names (DNs) and search filters | Yes | RFC 4514, RFC 4515 |
| Data exchange (LDIF) | Yes, for entries | RFC 2849 |
| Core schema: person, inetOrgPerson, groupOfNames | Mostly | RFC 4519, RFC 2798 |
| POSIX accounts (posixAccount, posixGroup) | Mostly; AD differs | RFC 2307, and its unofficial successor rfc2307bis |
| Server configuration | No | each server |
| Access control | No | each server |
| Password hashes | Partly | each server |
| Replication | No | each server |

## What works everywhere

These parts behave the same on every LDAPv3 server, so a client built on them alone needs no changes per server.

- **Simple bind** with a DN and password, over TLS. Active Directory also accepts `user@domain` (the userPrincipalName) as the bind name; the others need a full DN.
- **StartTLS** on port 389 (RFC 4513) and **LDAPS** on 636. Both encrypt the same protocol.
- **Search** with base, scope (base, one, sub) and filters such as `(&(objectClass=person)(uid=jdoe))`.
- **Add, modify, delete, modrdn** with the same operations and result codes: 0 success, 32 noSuchObject, 49 invalidCredentials, 50 insufficientAccessRights, 68 entryAlreadyExists.
- **The root DSE**: a base search on the empty DN returns `namingContexts`, `supportedControl`, `supportedExtension`, `supportedSASLMechanisms` and `supportedLDAPVersion`. A client can read what a server offers before using it.
- **Standard controls**: paged results (1.2.840.113556.1.4.319) works everywhere, despite its Microsoft OID. Server-side sort is common but not universal.
- **LDIF** for entries: `ldapsearch` output from one server can be loaded into another, once schema and DNs match.
- **SASL EXTERNAL and GSSAPI** are standard mechanisms; which ones a server enables varies.

Check what a server supports:

```
ldapsearch -x -H ldap://server -b "" -s base '(objectClass=*)' '+'
```

## Where servers differ

Each of these breaks a migration or a client that assumes one server's habits.

- **Schema.** All servers ship the core schema, but extra object classes differ: OpenLDAP loads schema files on demand (cosine, inetorgperson, nis), 389 DS ships most of them loaded, Active Directory has its own (user, group) with POSIX attributes only as RFC 2307 fields on them. A custom schema must be rewritten per server: OpenLDAP takes LDIF under cn=schema,cn=config, 389 DS a file in its schema directory, AD a schema extension that can never be removed.
- **Groups.** groupOfNames and groupOfUniqueNames list members by DN, posixGroup by uid (memberUid), and AD's group by DN in `member`. rfc2307bis makes posixGroup a DN-based group; the original RFC 2307 does not.
- **memberOf.** AD maintains it always. 389 DS needs the MemberOf plugin, OpenLDAP the memberof overlay (or dynlist since 2.5). Without it, "which groups is jdoe in" is a search of the groups, not an attribute of jdoe.
- **Unique IDs.** `entryUUID` (OpenLDAP, OpenDJ), `nsUniqueId` (389 DS, which also supports entryUUID since 2.0), `objectGUID` (AD, binary). A client keyed on one fails on another.
- **Password hashes.** OpenLDAP and 389 DS read each other's `{SSHA}`, `{SSHA512}` and `{CRYPT}` values. 389 DS defaults to `{PBKDF2-SHA512}`, which OpenLDAP reads only with a module. AD stores no readable hash at all: passwords cannot be exported from it, only reset.
- **Password policy.** OpenLDAP's ppolicy overlay and 389 DS's global policy both follow the draft behera schema; AD uses domain policy and fine-grained password policies, set outside LDAP.
- **Access control.** OpenLDAP `olcAccess` rules, 389 DS `aci` attributes in the tree, OpenDJ `aci` with its own syntax, AD security descriptors (`nTSecurityDescriptor`). Nothing converts one into another; each is rewritten.
- **Configuration.** OpenLDAP keeps it in the cn=config tree, 389 DS in cn=config (dse.ldif) with the dsconf tool, OpenDJ in cn=config with dsconfig, AD in the domain and in Group Policy.
- **Replication.** syncrepl (OpenLDAP), multi-supplier replication agreements (389 DS), OpenDJ's own replication, AD's multi-master. They never replicate with each other; data crosses servers only through a sync tool.
- **Size and time limits.** Defaults differ (OpenLDAP 500 entries, AD 1000 per page). A portable client uses paged results instead of relying on the limit.

## Servers compared

The same feature goes by a different name, attribute or tool on each server.

| | OpenLDAP | 389 DS | OpenDJ | Active Directory |
| --- | --- | --- | --- | --- |
| User object class | inetOrgPerson + posixAccount | inetOrgPerson + posixAccount | inetOrgPerson + posixAccount | user (uidNumber etc. as optional fields) |
| Login name | uid | uid | uid | sAMAccountName, userPrincipalName |
| Unique ID | entryUUID | nsUniqueId, entryUUID | entryUUID | objectGUID (binary) |
| Group membership | memberof overlay | MemberOf plugin | isMemberOf, built in | memberOf, built in |
| Default password hash | {SSHA} | {PBKDF2-SHA512} | {SSHA512} | not readable |
| Access control | olcAccess | aci | aci (own syntax) | security descriptors |
| Configuration | cn=config, ldapmodify | cn=config, dsconf | cn=config, dsconfig | Group Policy, ADSI Edit |
| Replication | syncrepl | replication agreements | own replication | multi-master, built in |
| Logs in Windows | no | no | no | yes |
| Runs on | Linux, BSD | Linux | Linux, Windows (Java) | Windows Server |

Samba AD domain controller behaves like Active Directory for clients, including the AD schema and objectGUID.

## Clients across servers

A client stays portable when every server-specific name is a setting, not code.

1. **Make the names settings.** Base DN, user filter, login attribute, group filter, member attribute and unique ID attribute. GLPI, Grafana, Nextcloud and Keycloak all expose these, with presets for OpenLDAP and AD.
2. **Search, then bind.** Bind as a service account, search for the user to find the DN, bind as that DN with the password. This works on every server; building the DN from the user name does not.
3. **Read groups both ways.** Use memberOf when the server has it, else search for groups whose member equals the user's DN.
4. **Page every search** with the paged results control, so size limits never cut a result short.
5. **Ask the root DSE** for naming contexts and supported controls instead of hard-coding them.
6. **Treat unique IDs as opaque bytes.** objectGUID is binary; entryUUID is a string.

SSSD shows the pattern: one `id_provider = ldap` with `ldap_schema` set to `rfc2307`, `rfc2307bis` or `ad`, and attribute maps where names differ.

```
[domain/example]
id_provider = ldap
ldap_uri = ldaps://ldap.example.org
ldap_search_base = dc=example,dc=org
ldap_schema = rfc2307bis
ldap_user_name = uid          # sAMAccountName against AD
ldap_user_uuid = entryUUID    # objectGUID against AD
ldap_group_member = member
```

Against Active Directory itself, `id_provider = ad` is simpler: it knows the AD names and maps SIDs to uid numbers.

## Moving data between servers

Entries move as LDIF; schema, access rules and configuration are rebuilt on the new server.

1. **Export the entries only**, without operational attributes. On OpenLDAP `slapcat -b dc=example,dc=org` includes them (entryUUID, createTimestamp, entryCSN): strip them, or export with `ldapsearch -x -LLL ... '*'` instead. On 389 DS use `dsconf ... backend export`, on AD `ldifde -f out.ldf`.
2. **Load the schema first.** Every object class and attribute in the export must exist on the target, or the import refuses the entry.
3. **Transform the LDIF.** Rename the base DN if it changes, map object classes and attributes (uid to sAMAccountName, posixGroup memberUid to member DNs), drop attributes the target computes itself (memberOf, nsUniqueId, objectGUID).
4. **Import in tree order**: parents before children, groups after the users they list. `ldapadd -c` continues past errors and reports them.
5. **Carry the passwords.** A hash moves as is between OpenLDAP, 389 DS and OpenDJ when the target understands its scheme; check one account with a bind before the rest. Out of AD nothing moves: users set new passwords, or a sync tool captures them as they change.
6. **Rewrite access rules and indexes** by hand in the target's syntax.
7. **Point clients at the new server** one at a time, checking each with a search and a bind.

For a lasting sync rather than a one-time move, a sync tool keeps two servers in step: LSC (LDAP Synchronization Connector) or Microsoft Identity Manager. Keycloak's user federation is not one: it reads several directories for logins but copies nothing between them.

## Checklist

Before a client or a migration goes live against a second server type:

- [ ] Root DSE read: naming context, TLS, paged results and SASL mechanisms confirmed
- [ ] Login attribute, user filter and group filter set for this server
- [ ] Group membership read the way this server offers it (memberOf or a group search)
- [ ] Unique ID attribute set (entryUUID, nsUniqueId or objectGUID)
- [ ] Schema loaded for every object class in use
- [ ] One migrated account binds with its old password, or a reset plan exists
- [ ] Access rules rewritten and tested with the service account
- [ ] Indexes created for the attributes clients search on
- [ ] Searches paged, none relying on the server's size limit
