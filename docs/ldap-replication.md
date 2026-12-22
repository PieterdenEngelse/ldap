# LDAP replication

2026-12-22

## What replication is

Replication keeps the same directory tree on two or more LDAP servers, so a lost server loses no data and clients keep working. One server's changes are copied to the others, usually within a second.

It solves three problems:

- **Availability**: clients list several servers and fall over to the next when one is down.
- **Load**: reads are spread over many servers; most directory traffic is reads.
- **Distance**: a branch office reads from a server on its own network.

Replication is not a backup. A deleted entry is deleted on every server within a second, so keep `slapcat` exports (or your server's own backups) as well.

## How syncrepl works

OpenLDAP replicates with syncrepl, the LDAP Content Synchronization operation of [RFC 4533](https://www.rfc-editor.org/rfc/rfc4533). The consumer does the work: it connects to the provider, signs in as a replication user and asks for every change since the last one it has.

Two stamps make that possible:

- **entryCSN**: on every entry, the time and server of its last change, e.g. `20261222101500.123456Z#000000#001#000000`.
- **contextCSN**: on the tree's top entry, the newest change the server holds, one value per server ID.

The consumer keeps its own contextCSN in a cookie. On connect it hands the cookie over and gets only what changed after it. A new consumer has no cookie and gets the whole tree.

| Mode | How changes arrive | Use it for |
| --- | --- | --- |
| refreshAndPersist | The connection stays open; the provider pushes each change at once | Almost always: changes arrive within a second |
| refreshOnly | The consumer reconnects every `interval` and pulls | Links that are up only part of the time, or where a delay is fine |

On the provider, the **syncprov** overlay answers these requests. Its session log keeps recent deletions, so a consumer that was away briefly is caught up without a full compare.

## Topologies

Start with one provider and consumers; add delta-syncrepl when traffic matters, multi-provider when writes must survive a lost server.

```
 Provider and consumers      Delta-syncrepl              Multi-provider
 one server takes writes     sends changed attributes    two or more take writes

      [Provider]                 [Provider]             [Provider]<->[Provider]
       /      \                      |                       \         /
 [Consumer] [Consumer]         (accesslog DB)                [Consumer]
                                     | changes only
                                 [Consumer]
```

Providers take writes; consumers are read-only copies.

| Topology | How it works | Extra setup |
| --- | --- | --- |
| Provider and consumers | Each consumer has one syncrepl line pointing at the provider. Consumers can serve as providers for further consumers (cascading). | None beyond the basic setup below |
| Delta-syncrepl | The provider's accesslog overlay writes every change to a separate `cn=accesslog` database. Consumers read that log and get only the changed attributes, not whole entries. | accesslog overlay and database on the provider; `syncdata=accesslog logbase="cn=accesslog"` on the consumer |
| Multi-provider | Every provider runs syncrepl against every other. Conflicts are settled by the newest entryCSN, so clocks must agree. Mirror mode is the two-server form where clients write to one at a time. | A unique `olcServerID` per server; `olcMultiProvider: TRUE` (OpenLDAP 2.5+; `olcMirrorMode` in 2.4) |

## Setting it up in OpenLDAP

A plain provider and consumer takes four changes, each applied with `ldapmodify -Y EXTERNAL -H ldapi:///` as root. The examples use suffix `dc=example,dc=com` in `olcDatabase={1}mdb`; check yours with `ldapsearch -Y EXTERNAL -H ldapi:/// -b cn=config olcSuffix`.

1. **A replication user** on the provider, which may read every attribute (userPassword too) with no size limit:

```
dn: olcDatabase={1}mdb,cn=config
changetype: modify
add: olcLimits
olcLimits: dn.exact="cn=replicator,dc=example,dc=com" size=unlimited time=unlimited
```

Its ACL needs `by dn.exact="cn=replicator,dc=example,dc=com" read` before any rule that hides attributes.

2. **The syncprov overlay** on the provider (load the `syncprov` module first if your build has it as a module):

```
dn: olcOverlay=syncprov,olcDatabase={1}mdb,cn=config
objectClass: olcOverlayConfig
objectClass: olcSyncProvConfig
olcOverlay: syncprov
olcSpCheckpoint: 100 10
olcSpSessionLog: 100
```

3. **Indexes** on both servers, so a catch-up does not scan the whole database:

```
dn: olcDatabase={1}mdb,cn=config
changetype: modify
add: olcDbIndex
olcDbIndex: entryCSN eq
olcDbIndex: entryUUID eq
```

4. **The syncrepl line** on the consumer:

```
dn: olcDatabase={1}mdb,cn=config
changetype: modify
add: olcSyncrepl
olcSyncrepl: rid=001 provider=ldaps://ldap1.example.com
  bindmethod=simple binddn="cn=replicator,dc=example,dc=com"
  credentials=<password> searchbase="dc=example,dc=com"
  type=refreshAndPersist retry="5 5 60 +" tls_reqcert=demand
-
add: olcUpdateRef
olcUpdateRef: ldaps://ldap1.example.com
```

`olcUpdateRef` sends clients that try to write on the consumer to the provider. Use `ldaps://` or `starttls=critical`: the replication user's password and every password hash cross the wire.

For a large tree, seed the consumer first: `slapcat` on the provider, then `slapadd -w` on the stopped consumer. Syncrepl then copies only what changed since.

## Checking it works

Two servers are in step when their contextCSN values match. Run this against each and compare:

```
ldapsearch -x -H ldaps://ldap1.example.com -s base -b dc=example,dc=com contextCSN
```

Then change a test entry on the provider and read it on the consumer a second later. For detail, set `olcLogLevel: stats sync` on the consumer and watch its log.

| Symptom | Usual cause | Fix |
| --- | --- | --- |
| Consumer stays empty | Replication user cannot bind or read | Test its bind with `ldapsearch -D`; check ACLs and the password |
| Only 500 entries arrive | Default size limit | `olcLimits ... size=unlimited` for the replication user |
| Entries arrive without passwords | ACL hides userPassword | Give the replication user read on userPassword |
| Connection refused or TLS errors | Certificate not trusted on the consumer | Point `tls_cacert` at the CA, check the name matches |
| Multi-provider servers overwrite each other | Duplicate or missing serverID, or clocks apart | A unique `olcServerID` per server; run NTP |
| Catch-up is very slow | No entryCSN / entryUUID index | Add both indexes on every server |

A consumer that drifted too far can be reset: stop it, empty its database, and start it. It reloads the whole tree from the provider.

## Other servers

The ideas carry over; the words and tools differ.

|  | OpenLDAP | 389 DS / Red Hat Directory Server | Active Directory |
| --- | --- | --- | --- |
| Writable server | Provider | Supplier | Every domain controller |
| Read-only copy | Consumer | Consumer (hub = passes changes on) | Read-only DC (RODC) |
| Who starts the copy | The consumer pulls | The supplier pushes, per replication agreement | Pull, after a change notification |
| Change tracking | entryCSN, contextCSN | Changelog + CSNs | USNs + up-to-dateness vector |
| Set up with | cn=config LDIF | `dsconf ... replication enable`, `repl-agmt create`, or Cockpit | Automatic: the KCC builds the links; sites and site links steer them |
| Check with | contextCSN, `sync` log | `dsconf ... repl-agmt status`, Cockpit | `repadmin /replsummary`, `repadmin /showrepl` |

In Active Directory, replication inside a site follows within seconds of a change. Between sites it runs on the site link's schedule, by default every 180 minutes.
