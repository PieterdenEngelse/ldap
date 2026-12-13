# Apache Directory Studio manual

2026-12-13

## Before you start

Apache Directory Studio is a desktop LDAP client from the Apache Directory project: browse a directory tree, edit entries, search, read the schema, and move data in and out as LDIF. It talks to any LDAP server, including OpenLDAP and Active Directory. This manual was checked against Studio 2.0.0-M17, the latest release (July 2021), and OpenLDAP 2.6.

### Install it

| System | How |
| --- | --- |
| NixOS | `pkgs.apache-directory-studio`, wrapped to disable TLS 1.3 (below) |
| Debian, Ubuntu | not packaged: the download from [directory.apache.org/studio](https://directory.apache.org/studio/downloads.html) |
| Fedora | not packaged: the same download |
| Windows, macOS | the installer from the same page |

Studio needs Java 11 or later; its launcher refuses an older one.

### Disable TLS 1.3 for Studio

Studio 2.0.0-M17 loses replies on TLS 1.3 connections. slapd answers, Studio waits 30 seconds and reports `ERR_04169 The response queue has been emptied` - even when the bind succeeded. It is a known bug in the network library Studio ships ([DIRSTUDIO-1287](https://gh.r-mj.com/apache/directory-studio/pull/102)), fixed in no release yet.

The fix that works: start Studio with TLS 1.3 on Java's list of disabled algorithms, so it negotiates TLS 1.2. Studio alone is affected; the server keeps TLS 1.3 for every other client.

1. Copy `jdk.tls.disabledAlgorithms` from your JDK's `conf/security/java.security` into a new file and put `TLSv1.3,` at the front of the list. Keep the rest, so nothing else is weakened.
2. Start Studio with `JDK_JAVA_OPTIONS=-Djava.security.properties=/path/to/that/file`.
3. Check: the server's log shows `tls_proto=TLSv1.2` for Studio's connections.

`-Djdk.tls.client.protocols=TLSv1.2` does not work: Studio sets its own protocol list and overrides it. TLS 1.2 with the ECDHE and AES-GCM ciphers OpenLDAP offers is still a secure protocol. Remove the setting once a Studio release with the fix is out.

### An account to log in with

Studio binds with a DN and a password (or Kerberos). It cannot use SASL EXTERNAL over the local socket, the way `sudo ldapmodify -Y EXTERNAL -H ldapi:///` does. If your database's root DN is a peercred identity such as `gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth`, it has no password: create a separate account with write access for Studio, and set its password as root with `ldappasswd -Y EXTERNAL -H ldapi:/// -S <its DN>`.

## The window

On a new workspace a Welcome tab fills the window, and on Linux it may be blank. Close it with the x on its tab. Under it is the LDAP perspective, the layout for working with a directory:

| Where | View | What it is for |
| --- | --- | --- |
| Top left | LDAP Browser | the tree (DIT) of the selected connection, plus Searches and Bookmarks |
| Bottom left | Connections | your saved connections; its tab is narrow and may read "Conne" |
| Middle | editor area | the Entry editor, Search Result editor, Schema Browser and LDIF editor open here |
| Bottom middle | Modification Logs, Search Logs, Error Log | every change and search Studio sent, and its errors |
| Right | Outline, Progress | the open editor's outline; running jobs such as Open Connection |

If another layout shows, open this one with Window > Open Perspective > Other... > LDAP.

Studio keeps its settings and connections in a workspace, `~/.ApacheDirectoryStudio` by default. The connections live in `.metadata/.plugins/org.apache.directory.studio.connection.core/connections.xml`.

## Making a connection

A connection is made with the New Connection wizard: the New Connection... button, first in the Connections view's toolbar. Finish becomes available on the second page; the last two pages are optional.

1. **Network Parameter**
   - Connection name: any name; it is how the connection is listed.
   - Hostname: a name the server listens on and its certificate carries. For a server on the same machine that listens only on 127.0.0.1, that is `localhost`.
   - Port: 389 by default. It stays 389 whatever encryption you pick: set 636 yourself for ldaps://.
   - Connection timeout (s): 30.
   - Encryption method: No encryption, Use SSL encryption (ldaps://) or Use StartTLS extension. Use one of the last two for anything that leaves the machine.
   - Read-Only (prevents any add, delete, modify or rename operation): a safe way to look around.
   - Check Network Parameter tests the address and, for TLS, the certificate.
2. **Authentication**
   - Authentication Method: Simple Authentication is preselected. The others are No Authentication (anonymous), DIGEST-MD5 (SASL), CRAM-MD5 (SASL) and GSSAPI (Kerberos).
   - Bind DN or user and Bind password: the account to log in as. Next and Finish stay disabled until a bind DN is entered.
   - Save password is ticked by default and stores the password as plain text in `connections.xml`. Untick it to be asked at each connect.
   - Check Authentication binds once to test the password.
3. **Browser Options** (optional)
   - Get base DNs from Root DSE: on; the server's naming contexts fill the tree. Turn it off to enter a Base DN by hand.
   - Count Limit 1000 caps the entries one view or search returns; 0 means no limit.
   - Referrals Handling, Aliases Dereferencing and Controls can stay as they are.
4. **Edit Options** (optional): Modify Mode and Modify Order; leave them on Default.

After Finish the connection opens. To change it later, right-click it in the Connections view and choose Properties.

## Certificates

Studio checks the server's certificate on every ldaps:// and StartTLS connection. It must chain to a trusted root CA, be unexpired, carry the hostname you entered, and not be self-signed. A server whose certificate comes from your own CA fails the first check, and Studio asks:

> 'localhost' uses an invalid certificate: The issuer certificate is unknown

The Certificate Trust dialog offers three choices and a button:

| Choice | Effect |
| --- | --- |
| Don't trust this certificate | preselected; the connection is refused |
| Trust this certificate for this session | trusted until Studio closes |
| Always trust this certificate | stored in the workspace's `permanent.jks`; never asked again |
| View Certificate... | shows subject, issuer and validity, to check it before trusting |

Pick a choice, then OK. The connection attempt the dialog interrupted fails with `ERR_04120_TLS_HANDSHAKE_ERROR`; the next attempt uses the trust and goes through.

Trusted certificates are listed, and can be removed, on the Certificate Validation preference page. The Network Parameter page links to it.

## Browsing and searching

Select a connection in the Connections view and its tree appears in the LDAP Browser view, under DIT.

### The tree

- The first level holds the base entries (each by its full DN), the Root DSE and the schema entry. Expand an entry, or double-click it, to fetch its children.
- An entry with children shows their number in brackets, such as `(12)`. A `+` after it means the server stopped early at a count or time limit, so there are more.
- A tree showing only the Root DSE means the login may read nothing else - typical for an anonymous connection.
- cn=config and cn=Monitor are looked up too, and shown only when the login may read them.

### An entry

Select an entry to open it in the Entry editor in the middle: one row per attribute value.

- Click a column header to sort; objectClass and required attributes come first, operational ones last.
- Ctrl+F shows the Quick Filter: type part of an attribute name or value to narrow the list.
- Operational attributes such as `createTimestamp` and `modifyTimestamp` are not fetched by default. Right-click > Fetch Operational Attributes shows them for this entry.
- On a value that is a DN, such as a group's `member`, F3 (Locate DN in DIT) jumps to that entry.
- Attributes with more than 10 values are folded to one line; double-click to expand.

### A search

Ctrl+H, or the Search button in the toolbar, opens the LDAP Search page. Select an entry first and it is filled in for you.

| Field | What to enter |
| --- | --- |
| Search Name | any name; the search is kept under Searches in the LDAP Browser |
| Connection, Search Base | where to search; Browse... picks a DN |
| Filter | an LDAP filter such as `(&(objectClass=inetOrgPerson)(uid=j*))`; Ctrl+Space completes attribute names |
| Returning Attributes | a comma-separated list, such as `cn, mail, memberOf` |
| Scope | Object (the base only), One Level (its children) or Subtree (everything under it) |
| Count Limit, Time Limit | caps for this search; the connection's are the default |

Press Search. The results open in the Search Result editor, one row per entry and one column per returned attribute. Select a row to see the whole entry in the Entry editor. Saved searches stay under Searches and can be run again.

## Editing

Every change is sent to the server at once and listed in the Modification Logs view; the server's access rules decide whether it is allowed. A connection marked Read-Only refuses all of them.

| To | Do |
| --- | --- |
| Create an entry | right-click the parent in the LDAP Browser > New > New Entry... |
| Change a value | double-click it in the Entry editor, type, press Enter |
| Add a value to an attribute | select the attribute, Ctrl++ (New Value) |
| Add an attribute | right-click in the Entry editor > New Attribute... (Shift+Ctrl++) |
| Delete a value or attribute | select it, press Delete |
| Delete an entry | select it in the LDAP Browser, press Delete |
| Rename an entry | select it, F2 (Rename...) |
| Move an entry to another parent | select it, right-click > Move..., pick the new Parent |

### The New Entry wizard

1. **Creation method**: Create entry from scratch, or Use existing entry as template to copy another entry's object classes and attributes.
2. **Object classes**: move them from Available object classes to Selected object classes with Add, or by double-clicking.
3. **Distinguished name**: the parent DN (Browse... picks one) and the RDN, such as `uid` = `jdoe`. The DN preview shows the result; Next refuses a DN that already exists.
4. **Attributes**: fill them in as in the Entry editor. Finish becomes available once every required (MUST) attribute has a value.

### Passwords

A `userPassword` value opens Studio's password editor, which hashes the new password on your machine with the method you pick. Its Current Password tab can Verify a password against the stored hash, or Bind with it to test it. If the server is set to hash passwords itself (OpenLDAP's `olcPasswordHash`, such as `{ARGON2}`), set passwords with `ldappasswd` instead: the server then stores them in its own scheme.

### Renaming

Rename changes the entry's RDN with a modrdn operation. Some servers rename only leaf entries; Studio then offers to simulate it by copying the tree and deleting the old one. The Root DSE cannot be renamed.

## LDIF

LDIF is the plain-text form of entries and changes: the way to back up part of a tree, copy it to another server, or apply a prepared change.

### Export

Right-click an entry or a saved search in the LDAP Browser (or a connection in the Connections view) > Export > LDIF Export...

1. **Data to Export**: the same fields as a search - base, filter, scope. Tick Operational attributes to include `entryUUID`, timestamps and the like; user attributes are exported when Returning Attributes is left empty.
2. **LDIF File**: the target path. Overwrite existing LDIF file must be ticked to replace a file.

An export is a read: it contains only what the login may read. For a full backup of a database use `slapcat` on the server.

### Import

Right-click a connection > Import > LDIF Import... It takes both entry records and change records (`changetype: modify` and so on).

| Option | Default | What it does |
| --- | --- | --- |
| LDIF file |  | the file to import |
| Import into | the selected connection | where the records go |
| Enable logging | on | writes every record with `#!RESULT OK` or `#!RESULT ERROR` and the server's message to a log, by default the file name plus `.log` |
| Update existing entries | off | an entry that already exists gets the file's attributes replaced; others stay |
| Continue on error | off | goes on after a failed record instead of stopping |

With Continue on error on, read the log afterwards: it is the only list of what failed.

## Schema

The Schema Browser shows the schema the server publishes: what object classes and attributes exist and what they require. Open it from the Entry editor: right-click a value > Open Schema Browser, then Object Class Definition (on an `objectClass` value) or Attribute Type Definition (on any attribute).

It has five pages - Object Classes, Attribute Types, LDAP Syntaxes, Matching Rules and Matching Rule Use. Each is a list on the left, with a filter field to type a name into, and the details on the right. References to other schema elements are links: from an object class to its MUST and MAY attributes, from an attribute to its syntax and matching rules.

The toolbar's Reload Schema fetches it again after a schema was added to the server. Show Default Schema shows Studio's built-in schema instead of the server's. Changing the server's schema is not done here: on OpenLDAP it is an LDIF added to cn=schema,cn=config as root.

## Troubleshooting

Studio's messages often name the wrong cause. The server's log says what really happened: on OpenLDAP, `journalctl -u openldap` (or `-u slapd`) shows each connection, its `tls_proto`, and every bind with its `err=` result.

| Studio shows | What happened | What to do |
| --- | --- | --- |
| `ERR_04169 The response queue has been emptied`, after a 30 s wait, often with `ERR_04170_TIMEOUT_OCCURED` | the connection used TLS 1.3; the server answered, Studio lost the reply - even when the bind succeeded (`err=0` in the server's log) | disable TLS 1.3 for Studio (Before you start) |
| `ERR_04120_TLS_HANDSHAKE_ERROR The TLS handshake failed` | the Certificate Trust dialog interrupted this attempt, or Don't trust this certificate was chosen | trust the certificate, then connect again |
| `[LDAP result code 49 - invalidCredentials]` | wrong bind DN or password (`err=49` in the server's log) | check both; reset the password as root with `ldappasswd` |
| Only the Root DSE under DIT | the login may read nothing else | bind as an account the access rules let read the tree |
| Check Network Parameter fails at once | nothing listens at that host and port | check the server's listen addresses; a server on 127.0.0.1 only takes `localhost` |

After changing a connection's settings, close it and open it again from the Connections view.

## What Studio cannot do

| Studio cannot | Use instead |
| --- | --- |
| Connect over the local socket (ldapi://) or with SASL EXTERNAL | `ldapsearch`, `ldapmodify` and `ldappasswd` with `-Y EXTERNAL -H ldapi:///`, as root |
| Change cn=config with a root identity that has no password | `sudo ldapmodify -Y EXTERNAL -H ldapi:///` with an LDIF |
| Use TLS 1.3 (2.0.0-M17) | TLS 1.2, as set up in Before you start |
| Make a complete backup | `slapcat` on the server: an export holds only what the login may read |
| Hash a password with the server's own scheme | `ldappasswd`, which lets the server hash it |

## Sources

- Studio's built-in help: Help > Help Contents > Apache Directory Studio LDAP Browser
- [Studio changelog](https://directory.apache.org/studio/changelog.html) (latest release 2.0.0-M17, July 2021)
- [DIRSTUDIO-1287 pull request](https://gh.r-mj.com/apache/directory-studio/pull/102): the TLS 1.3 bug and its fix
- [OpenLDAP list](https://lists.openldap.org/hyperkitty/list/openldap-technical@openldap.org/thread/ZLCOW5HLXWUDB2A6TPU4XQZII2QURZUR/): a maintainer on Studio and TLS 1.3
