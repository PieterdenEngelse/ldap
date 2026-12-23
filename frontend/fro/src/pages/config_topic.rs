//! A Config sub-page: one tile per setting of its topic, each with its
//! current value (read with the admin identity), an editor, and the change
//! prepared from the edit. The settings come from the dictionary below - what
//! OpenLDAP offers - not from what one server happens to set.
use super::change::{ldif_add, ldif_modify, nix_assign, nix_entry, ApplyNote, Prepared};
use super::tile::{H4, PRE};
use crate::api::{self, AdminInfo, AdminTree};
use crate::app::Route;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS, LABEL_CLASS, NOTE_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

/// Which entry of cn=config a setting is on.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Global,
    Frontend,
    /// Every database holding data (has a suffix), one tile each.
    DataDb,
    Modules,
    Overlay(&'static str),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Text,
    Number,
    /// Several values, one per line.
    Lines,
    Choice(&'static [&'static str]),
    Choices(&'static [&'static str]),
}

struct SettingDef {
    topic: &'static str,
    attr: &'static str,
    place: Place,
    kind: Kind,
    /// OpenLDAP's own default, when the attribute is not set.
    default: &'static str,
    /// One line: what it controls.
    what: &'static str,
    /// The info modal: how to edit it and why one would.
    how: &'static str,
}

const LOG_LEVELS: &[&str] = &[
    "none", "stats", "stats2", "conns", "acl", "filter", "config", "sync", "trace", "args",
    "packets", "BER", "parse", "shell", "any",
];
const DISALLOWS: &[&str] = &[
    "bind_anon",
    "bind_simple",
    "tls_2_anon",
    "tls_authc",
    "proxy_authz_non_critical",
    "dontusecopy_non_critical",
];
const ALLOWS: &[&str] = &[
    "bind_v2",
    "bind_anon_cred",
    "bind_anon_dn",
    "update_anon",
    "proxy_authz_anon",
];
const REQUIRES: &[&str] = &["none", "bind", "LDAPv3", "authc", "SASL", "strong"];
const TLS_MIN: &[&str] = &["3.1", "3.2", "3.3", "3.4"];
const BOOL: &[&str] = &["TRUE", "FALSE"];
const HASHES: &[&str] = &[
    "{SSHA}",
    "{ARGON2}",
    "{PBKDF2-SHA512}",
    "{SSHA512}",
    "{CRYPT}",
];
const DANGLING: &[&str] = &["ignore", "drop", "error"];
const LOG_FORMATS: &[&str] = &["debug", "syslog-utc", "syslog-localtime"];
const AUTHZ_POLICY: &[&str] = &["none", "from", "to", "any", "all"];
const TLS_VERIFY: &[&str] = &["never", "allow", "try", "demand"];
const TLS_CRL: &[&str] = &["none", "peer", "all"];

const SETTINGS: &[SettingDef] = &[
    // --- cn=config: the server as a whole
    SettingDef { topic: "cn-config", attr: "olcLogLevel", place: Place::Global, kind: Kind::Choices(LOG_LEVELS), default: "stats",
        what: "what slapd writes to its log",
        how: "Tick the kinds of message slapd should log. stats - one line per connection, operation and result - is what you want day to day: enough to see who did what and how it ended. Add acl to see which access rule decided each request while you debug the rules, stats2 to see every entry a search returns; both are loud, so take them out again. none logs only what must always be logged.\n\nThe log goes to syslog, on systemd machines the journal." },
    SettingDef { topic: "cn-config", attr: "olcIdleTimeout", place: Place::Global, kind: Kind::Number, default: "0",
        what: "seconds before an idle client connection is closed; 0 never",
        how: "A number of seconds. Clients that open a connection and forget it - a crashed program, a pool that keeps connections forever - hold a file descriptor and a little memory each. A timeout of a few minutes (300) frees them; clients that keep a connection on purpose reconnect. 0, the default, never closes one." },
    SettingDef { topic: "cn-config", attr: "olcThreads", place: Place::Global, kind: Kind::Number, default: "16",
        what: "worker threads handling requests at the same time",
        how: "The number of threads slapd uses for operations. The default of 16 suits most servers; raise it only for many clients making slow requests at once, on a machine with the cores for it. More threads than the database can use only add contention." },
    SettingDef { topic: "cn-config", attr: "olcTLSProtocolMin", place: Place::Global, kind: Kind::Choice(TLS_MIN), default: "none (whatever the TLS library allows)",
        what: "the oldest TLS version slapd accepts: 3.3 is TLS 1.2, 3.4 TLS 1.3",
        how: "The version as SSL numbers it: 3.1 TLS 1.0, 3.2 TLS 1.1, 3.3 TLS 1.2, 3.4 TLS 1.3. TLS 1.0 and 1.1 are broken and switched off by current browsers; 3.3 keeps every client from the last ten years working. 3.4 only once every client speaks TLS 1.3." },
    SettingDef { topic: "cn-config", attr: "olcTLSCipherSuite", place: Place::Global, kind: Kind::Text, default: "the TLS library's own list",
        what: "which ciphers TLS may use",
        how: "A cipher string in the TLS library's syntax - OpenSSL's, for an OpenLDAP built with it, such as HIGH:!aNULL:!MD5. Usually best left unset, so the library's maintained defaults apply; set it only to meet a policy that names ciphers." },
    SettingDef { topic: "cn-config", attr: "olcSecurity", place: Place::Global, kind: Kind::Text, default: "none",
        what: "minimum encryption strength (ssf) for binds, updates or everything",
        how: "Space-separated conditions, each a kind and a strength in bits: simple_bind=128 refuses a password bind on a connection weaker than 128-bit TLS, update_ssf=128 the same for changes, ssf=128 for every operation. The local socket counts as olcLocalSSF. simple_bind=128 is the one to set before a server listens on a network: no password then ever crosses in plain text." },
    SettingDef { topic: "cn-config", attr: "olcDisallows", place: Place::Global, kind: Kind::Choices(DISALLOWS), default: "none",
        what: "features to switch off",
        how: "bind_anon refuses anonymous binds, so every client must log in (pair it with olcRequires authc to stop anonymous operations entirely). bind_simple refuses password binds altogether - only SASL then. tls_2_anon drops a logged-in identity back to anonymous on StartTLS; tls_authc refuses StartTLS after a bind. The two *_non_critical items refuse those controls unless marked critical." },
    SettingDef { topic: "cn-config", attr: "olcAllows", place: Place::Global, kind: Kind::Choices(ALLOWS), default: "none",
        what: "features off by default to switch on",
        how: "Each loosens something on purpose: bind_v2 accepts LDAPv2 clients, bind_anon_cred a bind with credentials but no dn, bind_anon_dn a dn without a password (an unauthenticated bind), update_anon changes by anonymous clients, proxy_authz_anon proxied authorisation for anonymous. Leave them off unless an old client needs one." },
    SettingDef { topic: "cn-config", attr: "olcRequires", place: Place::Global, kind: Kind::Choices(REQUIRES), default: "none",
        what: "conditions every operation must meet",
        how: "authc requires a logged-in identity for every operation - no more anonymous reading; bind requires a bind first; LDAPv3 refuses version 2; SASL a SASL bind; strong a strong login. Mind that a requirement also stops monitoring that reads anonymously, such as this app's status light without an admin identity." },
    SettingDef { topic: "cn-config", attr: "olcLocalSSF", place: Place::Global, kind: Kind::Number, default: "71",
        what: "how strong slapd counts the local socket, in bits",
        how: "The local socket never crosses a network, so slapd treats it as encrypted; this is the strength it assumes. Keep it at or above any olcSecurity requirement, or local tools on the socket get refused." },
    // --- databases
    SettingDef { topic: "databases", attr: "olcPasswordHash", place: Place::Frontend, kind: Kind::Choice(HASHES), default: "{SSHA}",
        what: "how a password set through LDAP (ldappasswd) is stored",
        how: "The hash scheme slapd uses when a password is changed with the Password Modify operation. {SSHA} - salted SHA-1 - is the default and fast to guess on modern hardware; {ARGON2} is slow and memory-hard on purpose, and needs the argon2 module loaded; {PBKDF2-SHA512} needs pw-pbkdf2. Existing hashes stay as they are until each password is changed." },
    SettingDef { topic: "databases", attr: "olcDbMaxSize", place: Place::DataDb, kind: Kind::Number, default: "10485760 (10 MiB)",
        what: "the LMDB file's ceiling, in bytes",
        how: "LMDB maps its whole file into memory and needs its ceiling set in advance. When the data reaches it, every write fails until it is raised. Set it far above what you expect - 1073741824 is 1 GiB - since the file only grows as data comes in. Raising it is safe at any time; lowering it below the data is not possible." },
    SettingDef { topic: "databases", attr: "olcSizeLimit", place: Place::DataDb, kind: Kind::Text, default: "500",
        what: "most entries one search may return",
        how: "A number, unlimited, or separate soft and hard limits (size.soft=500 size.hard=5000). It stops a careless (objectClass=*) from pulling the whole tree; a client that needs more pages through the results with the paged-results control. olcLimits can give one identity - a sync job - more than everyone else." },
    SettingDef { topic: "databases", attr: "olcTimeLimit", place: Place::DataDb, kind: Kind::Text, default: "3600",
        what: "most seconds one search may run",
        how: "A number of seconds, or unlimited. A guard against searches that would run long on an unindexed filter; with sensible indexes it is never reached." },
    SettingDef { topic: "databases", attr: "olcReadOnly", place: Place::DataDb, kind: Kind::Choice(BOOL), default: "FALSE",
        what: "refuse every change to this database",
        how: "TRUE makes the database answer every add, modify and delete with unwilling to perform, while reads go on. Useful during a migration or a backup you want consistent, then set back to FALSE." },
    SettingDef { topic: "databases", attr: "olcDbMaxReaders", place: Place::DataDb, kind: Kind::Number, default: "126",
        what: "LMDB reader slots: threads reading at the same time",
        how: "Each thread reading the database takes a slot. The default is plenty unless olcThreads is raised far; it takes effect only when slapd restarts." },
    SettingDef { topic: "databases", attr: "olcDbNoSync", place: Place::DataDb, kind: Kind::Choice(BOOL), default: "FALSE",
        what: "skip flushing writes to disk",
        how: "TRUE makes writes much faster by not waiting for the disk - and a power cut can then lose the last changes. Only for bulk loads you can redo; keep FALSE otherwise." },
    SettingDef { topic: "databases", attr: "olcRootDN", place: Place::DataDb, kind: Kind::Text, default: "none",
        what: "the identity that passes every access rule of this database",
        how: "A dn - or, as on a server administered over the socket, root's peercred name gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth. Overlays such as refint make their fixes as this identity. With olcRootPW it can log in with a password; without, only a SASL identity equal to it reaches it." },
    SettingDef { topic: "databases", attr: "olcLimits", place: Place::DataDb, kind: Kind::Lines, default: "none",
        what: "size and time limits for particular identities",
        how: "One rule per line: who, then limits - dn.exact=\"cn=svc-glpi,ou=services,dc=example,dc=local\" size=unlimited lets one service account read everything while olcSizeLimit holds for the rest. Rules are tried in order, first match wins." },
    SettingDef { topic: "databases", attr: "olcAccess", place: Place::DataDb, kind: Kind::Lines, default: "none - and with no rule at all, OpenLDAP lets everyone read everything",
        what: "the access rules: who may do what with which entries",
        how: "One rule per line, each starting with its order number in braces: {0}to * by ... . The first rule whose to matches decides, so specific rules go above general ones. A mistake can lock everyone out but the root dn, which passes regardless - test a new list with slapacl before applying it. The Security page's Authorisation tile explains the syntax." },
    // --- modules and overlays
    SettingDef { topic: "modules", attr: "olcModuleLoad", place: Place::Modules, kind: Kind::Lines, default: "none",
        what: "modules slapd loads from olcModulePath",
        how: "One module per line, by file name without .so: argon2, pw-pbkdf2, a backend or an overlay built as a module. Loading takes effect at once; unloading needs a restart. What a module adds - a hash scheme, an overlay - is used through its own setting afterwards." },
    SettingDef { topic: "modules", attr: "olcMemberOfRefInt", place: Place::Overlay("memberof"), kind: Kind::Choice(BOOL), default: "FALSE",
        what: "memberof: fix memberOf when a group is renamed or deleted",
        how: "TRUE makes memberof update the memberOf values on users when a group's dn changes or the group goes. It does not remove a deleted user from groups' member lists - that is refint's job." },
    SettingDef { topic: "modules", attr: "olcMemberOfGroupOC", place: Place::Overlay("memberof"), kind: Kind::Text, default: "groupOfNames",
        what: "memberof: the object class of groups",
        how: "Only entries of this class count as groups. groupOfNames is the usual one; groupOfUniqueNames needs olcMemberOfMemberAD set to uniqueMember as well." },
    SettingDef { topic: "modules", attr: "olcMemberOfMemberAD", place: Place::Overlay("memberof"), kind: Kind::Text, default: "member",
        what: "memberof: the group's attribute listing its members",
        how: "The attribute on groups whose values are the members' dns: member for groupOfNames, uniqueMember for groupOfUniqueNames." },
    SettingDef { topic: "modules", attr: "olcMemberOfMemberOfAD", place: Place::Overlay("memberof"), kind: Kind::Text, default: "memberOf",
        what: "memberof: the attribute written on members",
        how: "The attribute memberof writes on each member, naming its groups. memberOf is what clients such as GLPI filter on; change it only to fit a schema that names it differently." },
    SettingDef { topic: "modules", attr: "olcMemberOfDangling", place: Place::Overlay("memberof"), kind: Kind::Choice(DANGLING), default: "ignore",
        what: "memberof: what to do with a member dn that does not exist",
        how: "ignore accepts it, drop removes it silently, error refuses the change. error keeps groups clean but makes adding a group before its members fail." },
    SettingDef { topic: "modules", attr: "olcRefintAttribute", place: Place::Overlay("refint"), kind: Kind::Lines, default: "none",
        what: "refint: attributes whose dns are kept pointing at live entries",
        how: "One attribute per line, such as member or manager. When an entry is renamed, every such value naming it is changed; when it is deleted, removed. Each listed attribute should be indexed (eq), or every delete searches the whole tree." },
    SettingDef { topic: "modules", attr: "olcRefintNothing", place: Place::Overlay("refint"), kind: Kind::Text, default: "none",
        what: "refint: the value put in when the last one is removed",
        how: "groupOfNames must have at least one member, so removing a group's last member would fail. With a placeholder dn here - cn=nobody,... - refint writes that instead." },
    // --- log
    SettingDef { topic: "log", attr: "olcLogLevel", place: Place::Global, kind: Kind::Choices(LOG_LEVELS), default: "stats",
        what: "what slapd writes to its log",
        how: "Tick the kinds of message slapd should log. stats - one line per connection, operation and result - is the everyday choice. Add acl while debugging access rules, stats2 to see every entry a search returns; both are loud, so take them out again. none logs only what must always be logged. A change takes effect at once." },
    SettingDef { topic: "log", attr: "olcLogFile", place: Place::Global, kind: Kind::Text, default: "none - syslog only",
        what: "a file slapd writes its log to, besides syslog",
        how: "A full path, writable by the user slapd runs as - /var/log/slapd/slapd.log, say. Without it, slapd logs only to syslog (on systemd machines the journal). A file is handy where no syslog collects slapd's messages, or to keep the directory's log apart; slapd rotates it itself with olcLogFileRotate." },
    SettingDef { topic: "log", attr: "olcLogFileOnly", place: Place::Global, kind: Kind::Choice(BOOL), default: "FALSE",
        what: "log to the file only, not to syslog as well",
        how: "TRUE stops slapd sending its log to syslog once olcLogFile is set, so messages are not kept twice. Leave FALSE while the journal is where you read the log." },
    SettingDef { topic: "log", attr: "olcLogFileRotate", place: Place::Global, kind: Kind::Text, default: "none - the file only grows",
        what: "when slapd starts a new log file, and how many it keeps",
        how: "Three numbers: how many old files to keep, the size in megabytes at which to rotate, and the age in hours at which to rotate - 7 100 24 keeps seven files and starts a new one at 100 MB or every day. 0 switches that limit off. Only used with olcLogFile; syslog and the journal rotate their own." },
    SettingDef { topic: "log", attr: "olcLogFileFormat", place: Place::Global, kind: Kind::Choice(LOG_FORMATS), default: "debug",
        what: "how each line in the log file starts",
        how: "debug writes slapd's own prefix - a hexadecimal timestamp and thread id; syslog-utc and syslog-localtime write the timestamp syslog would, in UTC or local time, so the file reads like the system log and tools that parse it understand it." },
    // --- SASL
    SettingDef { topic: "sasl", attr: "olcSaslSecProps", place: Place::Global, kind: Kind::Text, default: "noanonymous,noplain",
        what: "which SASL mechanisms are allowed, and how strong a session must be",
        how: "Comma-separated properties: noplain refuses mechanisms that send the password in clear (PLAIN, LOGIN), noanonymous the ANONYMOUS mechanism, noactive and nodictionary mechanisms open to those attacks, minssf=128 asks for at least 128-bit protection - from TLS or the mechanism's own layer. The default keeps clear-text passwords out of SASL; to allow PLAIN over TLS, drop noplain and set minssf instead." },
    SettingDef { topic: "sasl", attr: "olcAuthzRegexp", place: Place::Global, kind: Kind::Lines, default: "none",
        what: "maps the name a SASL login produces onto an entry in the tree",
        how: "One rule per line: a regular expression for the SASL name, then what it becomes - {0}uid=([^,]*),cn=scram,cn=auth uid=$1,ou=people,dc=example,dc=local. Rules are tried in order, first match wins; the result may also be an LDAP URL, a search whose one result is the entry. Unmapped, the SASL name itself is the identity - which is how root's peercred name works as olcRootDN on a socket-administered server." },
    SettingDef { topic: "sasl", attr: "olcAuthzPolicy", place: Place::Global, kind: Kind::Choice(AUTHZ_POLICY), default: "none",
        what: "whether one identity may act as another",
        how: "Proxied authorisation lets a service log in as itself and then act as a user, so the user's access rules apply. none allows it to nobody; to checks authzTo on the service's entry, from checks authzFrom on the user's, any accepts either, all needs both. Leave none unless a service needs it." },
    SettingDef { topic: "sasl", attr: "olcSaslHost", place: Place::Global, kind: Kind::Text, default: "this machine's host name",
        what: "the host name mechanisms such as GSSAPI use",
        how: "The fully qualified name clients reach slapd by. GSSAPI looks up the service principal ldap/<this name> in the keytab, so it must match. Set it only when the machine's own name is not the one clients use." },
    SettingDef { topic: "sasl", attr: "olcSaslRealm", place: Place::Global, kind: Kind::Text, default: "none",
        what: "the realm added to SASL user names",
        how: "For mechanisms that use realms - DIGEST-MD5, SCRAM through sasldb - the realm a name without one is taken to be in. It appears in the SASL name (uid=jdoe,cn=EXAMPLE.LOCAL,cn=scram,cn=auth), so olcAuthzRegexp rules must expect it." },
    SettingDef { topic: "sasl", attr: "olcSaslAuxprops", place: Place::Global, kind: Kind::Text, default: "the SASL library's own (sasldb)",
        what: "where password mechanisms look up their secrets",
        how: "The Cyrus SASL auxprop plugin used to find a user's secret: sasldb (the library's own file, filled with saslpasswd2), or slapd, which reads userPassword from the directory - only usable for mechanisms that can work with what is stored there, which Argon2 hashes are not." },
    // --- security: the page's own copies of every setting guarding the
    // server - the same settings also stay on their own topic pages - then
    // the TLS files and client certificates, which are only here.
    SettingDef { topic: "security", attr: "olcSecurity", place: Place::Global, kind: Kind::Text, default: "none",
        what: "minimum encryption strength (ssf) for binds, updates or everything",
        how: "Space-separated conditions, each a kind and a strength in bits: simple_bind=128 refuses a password bind on a connection weaker than 128-bit TLS, update_ssf=128 the same for changes, ssf=128 for every operation. The local socket counts as olcLocalSSF. simple_bind=128 is the one to set before a server listens on a network: no password then ever crosses in plain text." },
    SettingDef { topic: "security", attr: "olcRequires", place: Place::Global, kind: Kind::Choices(REQUIRES), default: "none",
        what: "conditions every operation must meet",
        how: "authc requires a logged-in identity for every operation - no more anonymous reading; bind requires a bind first; LDAPv3 refuses version 2; SASL a SASL bind; strong a strong login. Mind that a requirement also stops monitoring that reads anonymously, such as this app's status light without an admin identity." },
    SettingDef { topic: "security", attr: "olcDisallows", place: Place::Global, kind: Kind::Choices(DISALLOWS), default: "none",
        what: "features to switch off",
        how: "bind_anon refuses anonymous binds, so every client must log in (pair it with olcRequires authc to stop anonymous operations entirely). bind_simple refuses password binds altogether - only SASL then. tls_2_anon drops a logged-in identity back to anonymous on StartTLS; tls_authc refuses StartTLS after a bind. The two *_non_critical items refuse those controls unless marked critical." },
    SettingDef { topic: "security", attr: "olcAllows", place: Place::Global, kind: Kind::Choices(ALLOWS), default: "none",
        what: "features off by default to switch on",
        how: "Each loosens something on purpose: bind_v2 accepts LDAPv2 clients, bind_anon_cred a bind with credentials but no dn, bind_anon_dn a dn without a password (an unauthenticated bind), update_anon changes by anonymous clients, proxy_authz_anon proxied authorisation for anonymous. Leave them off unless an old client needs one." },
    SettingDef { topic: "security", attr: "olcLocalSSF", place: Place::Global, kind: Kind::Number, default: "71",
        what: "how strong slapd counts the local socket, in bits",
        how: "The local socket never crosses a network, so slapd treats it as encrypted; this is the strength it assumes. Keep it at or above any olcSecurity requirement, or local tools on the socket get refused." },
    SettingDef { topic: "security", attr: "olcTLSProtocolMin", place: Place::Global, kind: Kind::Choice(TLS_MIN), default: "none (whatever the TLS library allows)",
        what: "the oldest TLS version slapd accepts: 3.3 is TLS 1.2, 3.4 TLS 1.3",
        how: "The version as SSL numbers it: 3.1 TLS 1.0, 3.2 TLS 1.1, 3.3 TLS 1.2, 3.4 TLS 1.3. TLS 1.0 and 1.1 are broken and switched off by current browsers; 3.3 keeps every client from the last ten years working. 3.4 only once every client speaks TLS 1.3." },
    SettingDef { topic: "security", attr: "olcTLSCipherSuite", place: Place::Global, kind: Kind::Text, default: "the TLS library's own list",
        what: "which ciphers TLS may use",
        how: "A cipher string in the TLS library's syntax - OpenSSL's, for an OpenLDAP built with it, such as HIGH:!aNULL:!MD5. Usually best left unset, so the library's maintained defaults apply; set it only to meet a policy that names ciphers." },
    SettingDef { topic: "security", attr: "olcPasswordHash", place: Place::Frontend, kind: Kind::Choice(HASHES), default: "{SSHA}",
        what: "how a password set through LDAP (ldappasswd) is stored",
        how: "The hash scheme slapd uses when a password is changed with the Password Modify operation. {SSHA} - salted SHA-1 - is the default and fast to guess on modern hardware; {ARGON2} is slow and memory-hard on purpose, and needs the argon2 module loaded; {PBKDF2-SHA512} needs pw-pbkdf2. Existing hashes stay as they are until each password is changed." },
    SettingDef { topic: "security", attr: "olcRootDN", place: Place::DataDb, kind: Kind::Text, default: "none",
        what: "the identity that passes every access rule of this database",
        how: "A dn - or, as on a server administered over the socket, root's peercred name gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth. Overlays such as refint make their fixes as this identity. With olcRootPW it can log in with a password; without, only a SASL identity equal to it reaches it." },
    SettingDef { topic: "security", attr: "olcSaslSecProps", place: Place::Global, kind: Kind::Text, default: "noanonymous,noplain",
        what: "which SASL mechanisms are allowed, and how strong a session must be",
        how: "Comma-separated properties: noplain refuses mechanisms that send the password in clear (PLAIN, LOGIN), noanonymous the ANONYMOUS mechanism, noactive and nodictionary mechanisms open to those attacks, minssf=128 asks for at least 128-bit protection - from TLS or the mechanism's own layer. The default keeps clear-text passwords out of SASL; to allow PLAIN over TLS, drop noplain and set minssf instead." },
    SettingDef { topic: "security", attr: "olcAuthzPolicy", place: Place::Global, kind: Kind::Choice(AUTHZ_POLICY), default: "none",
        what: "whether one identity may act as another",
        how: "Proxied authorisation lets a service log in as itself and then act as a user, so the user's access rules apply. none allows it to nobody; to checks authzTo on the service's entry, from checks authzFrom on the user's, any accepts either, all needs both. Leave none unless a service needs it." },
    SettingDef { topic: "security", attr: "olcIdleTimeout", place: Place::Global, kind: Kind::Number, default: "0",
        what: "seconds before an idle client connection is closed; 0 never",
        how: "A number of seconds. Clients that open a connection and forget it - a crashed program, a pool that keeps connections forever - hold a file descriptor and a little memory each. A timeout of a few minutes (300) frees them; clients that keep a connection on purpose reconnect. 0, the default, never closes one." },
    SettingDef { topic: "security", attr: "olcSizeLimit", place: Place::DataDb, kind: Kind::Text, default: "500",
        what: "most entries one search may return",
        how: "A number, unlimited, or separate soft and hard limits (size.soft=500 size.hard=5000). It stops a careless (objectClass=*) from pulling the whole tree; a client that needs more pages through the results with the paged-results control. olcLimits can give one identity - a sync job - more than everyone else." },
    SettingDef { topic: "security", attr: "olcTimeLimit", place: Place::DataDb, kind: Kind::Text, default: "3600",
        what: "most seconds one search may run",
        how: "A number of seconds, or unlimited. A guard against searches that would run long on an unindexed filter; with sensible indexes it is never reached." },
    SettingDef { topic: "security", attr: "olcTLSCertificateFile", place: Place::Global, kind: Kind::Text, default: "none - no TLS",
        what: "the server's certificate, a PEM file",
        how: "The path of slapd's certificate in PEM form. With it and its key set, slapd offers StartTLS on 389 and, if it listens on ldaps:///, TLS on 636. It should be signed by a CA the clients trust and name the host they connect to (subjectAltName). The file must be readable by slapd's user." },
    SettingDef { topic: "security", attr: "olcTLSCertificateKeyFile", place: Place::Global, kind: Kind::Text, default: "none",
        what: "the private key of that certificate",
        how: "The path of the key, PEM, unencrypted - slapd cannot ask for a pass phrase. Readable by slapd's user and nobody else (mode 0640, group of slapd), since whoever has it can pose as the server." },
    SettingDef { topic: "security", attr: "olcTLSCACertificateFile", place: Place::Global, kind: Kind::Text, default: "none",
        what: "the CA certificates slapd trusts, a PEM file",
        how: "One or more CA certificates. slapd uses them to check client certificates (see olcTLSVerifyClient) and to send the chain to clients. On this machine it is the local CA, /var/lib/local-ca/ca.pem." },
    SettingDef { topic: "security", attr: "olcTLSVerifyClient", place: Place::Global, kind: Kind::Choice(TLS_VERIFY), default: "never",
        what: "whether clients must show a certificate",
        how: "never asks for none. allow asks, and goes on if the client has none or a bad one; try asks and refuses a bad one but accepts none; demand refuses a client without a valid certificate. try or demand is what SASL EXTERNAL over TLS needs, so machines can log in with their certificate instead of a password." },
    SettingDef { topic: "security", attr: "olcTLSCRLCheck", place: Place::Global, kind: Kind::Choice(TLS_CRL), default: "none",
        what: "whether revoked client certificates are refused",
        how: "none checks nothing; peer checks the client's own certificate against the CA's revocation list, all every certificate in its chain. Needs the CRL in olcTLSCRLFile (or in the CA directory), kept current - an expired list makes every check fail." },
    // --- indexes
    SettingDef { topic: "indexes", attr: "olcDbIndex", place: Place::DataDb, kind: Kind::Lines, default: "none",
        what: "which attributes are indexed, and for which filters",
        how: "One line per index: attributes, then index types - uid eq, cn eq,sub, mail pres,eq. Index what searches filter on: objectClass, the login attribute, group membership. An added index is built in the background while slapd keeps answering; until it is done, searches on it are slow. slapd logs not indexed for filters that would need one." },
];

/// Known schema files shipped with OpenLDAP: name, what it adds.
const SCHEMA_FILES: [(&str, &str); 12] = [
    (
        "core",
        "the basics: person, organizationalUnit, the X.500 attributes",
    ),
    (
        "cosine",
        "uid, mail and others from the COSINE pilot; needs core",
    ),
    (
        "inetorgperson",
        "inetOrgPerson, the usual class for people; needs cosine",
    ),
    ("nis", "posixAccount, posixGroup: Unix logins from LDAP"),
    ("misc", "mail routing: inetLocalMailRecipient"),
    ("dyngroup", "groups by URL: groupOfURLs"),
    (
        "ppolicy",
        "the password policy classes (built in since 2.5)",
    ),
    ("collective", "collective attributes shared down a subtree"),
    ("duaconf", "client configuration profiles"),
    ("java", "Java objects in the directory"),
    ("openldap", "OpenLDAP's own example classes"),
    ("pmi", "X.509 privilege management"),
];

/// Overlays that can be added: name, what it does, the object class of its
/// configuration entry.
const ADDABLE_OVERLAYS: [(&str, &str, &str); 8] = [
    (
        "ppolicy",
        "password policy: lockout, expiry, history",
        "olcPPolicyConfig",
    ),
    (
        "unique",
        "refuse a value another entry already has",
        "olcUniqueConfig",
    ),
    (
        "syncprov",
        "let other servers replicate from this one",
        "olcSyncProvConfig",
    ),
    (
        "accesslog",
        "log every change as an entry",
        "olcAccessLogConfig",
    ),
    (
        "auditlog",
        "log every change as LDIF to a file",
        "olcAuditlogConfig",
    ),
    (
        "dynlist",
        "groups whose members are a search",
        "olcDynListConfig",
    ),
    (
        "memberof",
        "memberOf on members of groups",
        "olcMemberOfConfig",
    ),
    (
        "refint",
        "keep dn values pointing at live entries",
        "olcRefintConfig",
    ),
];

/// Topic slug: title, intro.
pub(super) const TOPICS: [(&str, &str, &str); 14] = [
    ("cn-config", "cn=config", "Settings on cn=config itself: the server as a whole - logging, connections, TLS, and the security conditions every client must meet."),
    ("nixos", "NixOS", "Whether this server's cn=config is declared in a NixOS file, and how a prepared change reaches it."),
    ("databases", "Databases", "Settings of each database holding data, and the frontend's defaults for all of them."),
    ("modules", "Modules and overlays", "The modules slapd loads, and the settings of each overlay on the data."),
    ("indexes", "Indexes", "Which attributes each database indexes."),
    ("listeners", "Listeners", "Where slapd accepts connections."),
    ("schema", "Schema", "The schema loaded into cn=schema, and loading another file."),
    ("database-section", "Database Section", "This server's database sections, one tile each, every setting read live from cn=config."),
    ("log", "Log", "What slapd logs and where to: the log level, and a log file of its own with its rotation and format."),
    ("security", "Security", "The security settings of cn=config: encryption, binds and the conditions every client must meet."),
    ("acl", "ACL", "The access rules: who may do what with which entries."),
    ("sasl", "SASL", "How SASL logins are configured: which mechanisms are allowed, how their names become identities, and who may act as whom."),
    ("slapd-conf", "slapd.conf", "The old configuration file, replaced by cn=config."),
    ("core-schema", "core.schema", "The core schema file and what it defines."),
];

/// The entries a setting applies to: (dn, read from the server). Without a
/// readable cn=config, the usual dn, marked not read.
fn targets(place: Place, tree: &AdminTree) -> Vec<(String, bool)> {
    let read = !tree.entries.is_empty();
    let found: Vec<String> = match place {
        Place::Global => tree
            .entry("cn=config")
            .map(|e| e.dn())
            .into_iter()
            .collect(),
        Place::Frontend => tree
            .entries
            .iter()
            .filter(|e| {
                e.dn()
                    .to_ascii_lowercase()
                    .starts_with("olcdatabase={-1}frontend,")
            })
            .map(|e| e.dn())
            .collect(),
        Place::DataDb => tree
            .entries
            .iter()
            .filter(|e| e.first("olcSuffix").is_some() && e.dn().starts_with("olcDatabase="))
            .map(|e| e.dn())
            .collect(),
        Place::Modules => tree
            .entries
            .iter()
            .filter(|e| {
                e.values("objectClass")
                    .iter()
                    .any(|c| c.eq_ignore_ascii_case("olcModuleList"))
            })
            .map(|e| e.dn())
            .collect(),
        Place::Overlay(name) => tree
            .entries
            .iter()
            .filter(|e| {
                e.first("olcOverlay")
                    .is_some_and(|o| o.rsplit('}').next() == Some(name))
            })
            .map(|e| e.dn())
            .collect(),
    };
    if read {
        return found.into_iter().map(|d| (d, true)).collect();
    }
    let usual = match place {
        Place::Global => "cn=config".to_string(),
        Place::Frontend => "olcDatabase={-1}frontend,cn=config".to_string(),
        Place::DataDb => "olcDatabase={1}mdb,cn=config".to_string(),
        Place::Modules => "cn=module{0},cn=config".to_string(),
        Place::Overlay(n) => format!("olcOverlay={{0}}{n},olcDatabase={{1}}mdb,cn=config"),
    };
    vec![(usual, false)]
}

/// What cn=Monitor says slapd is running with for a setting on `dn`, for
/// the few settings it reports: olcThreads, olcLogLevel, and an mdb
/// database's olcDbMaxSize and olcDbMaxReaders (matched by suffix).
fn in_force(attr: &str, dn: &str, config: &AdminTree, monitor: &AdminTree) -> Option<String> {
    let first = |dn: &str, a: &str| monitor.entry(dn).and_then(|e| e.first(a));
    match attr {
        "olcThreads" => first("cn=Max,cn=Threads,cn=Monitor", "monitoredInfo"),
        "olcLogLevel" => monitor
            .entry("cn=Log,cn=Monitor")
            .map(|e| e.values("monitorLogLevel").join(" "))
            .filter(|v| !v.is_empty()),
        "olcDbMaxSize" | "olcDbMaxReaders" => {
            let suffix = config.entry(dn)?.first("olcSuffix")?;
            let db = monitor.entries.iter().find(|e| {
                e.first("olmMDBPagesMax").is_some()
                    && e.values("namingContexts")
                        .iter()
                        .any(|n| n.eq_ignore_ascii_case(&suffix))
            })?;
            if attr == "olcDbMaxReaders" {
                db.first("olmMDBReadersMax")
            } else {
                // Pages times LMDB's page size, the OS page: 4 KiB.
                let pages: u64 = db.first("olmMDBPagesMax")?.parse().ok()?;
                Some((pages * 4096).to_string())
            }
        }
        _ => None,
    }
}

/// A topic's settings in groups, (topic, what the group covers, its
/// attributes): links on top of the page that show one group's tiles.
/// A topic without an entry shows all its settings, ungrouped.
const GROUPS: &[(&str, &str, &[&str])] = &[
    (
        "security",
        "Who may connect, and how",
        &[
            "olcSecurity",
            "olcRequires",
            "olcDisallows",
            "olcAllows",
            "olcLocalSSF",
        ],
    ),
    (
        "security",
        "Encryption strength",
        &["olcTLSProtocolMin", "olcTLSCipherSuite"],
    ),
    (
        "security",
        "Passwords and the root account",
        &["olcPasswordHash", "olcRootDN"],
    ),
    (
        "security",
        "SASL logins",
        &["olcSaslSecProps", "olcAuthzPolicy"],
    ),
    (
        "security",
        "Limits against abuse",
        &["olcIdleTimeout", "olcSizeLimit", "olcTimeLimit"],
    ),
    (
        "security",
        "TLS certificates and keys",
        &[
            "olcTLSCertificateFile",
            "olcTLSCertificateKeyFile",
            "olcTLSCACertificateFile",
            "olcTLSVerifyClient",
            "olcTLSCRLCheck",
        ],
    ),
];

/// The group links: the one shown is plain text, the others are links.
#[component]
fn GroupLinks(slug: &'static str, total: usize, shown: Signal<Option<usize>>) -> Element {
    let mut shown = shown;
    let groups: Vec<(usize, &str, usize)> = GROUPS
        .iter()
        .enumerate()
        .filter(|(_, g)| g.0 == slug)
        .map(|(i, g)| (i, g.1, g.2.len()))
        .collect();
    if groups.is_empty() {
        return rsx! {};
    }
    rsx! {
        nav { class: "mb-4 flex flex-wrap items-baseline gap-x-5 gap-y-1 text-sm",
            if shown().is_none() {
                span { class: "font-semibold", "All {total} settings" }
            } else {
                button { class: "link link-primary", onclick: move |_| shown.set(None), "All {total} settings" }
            }
            for (i , label , n) in groups {
                if shown() == Some(i) {
                    span { key: "{i}", class: "font-semibold", "{label} ({n})" }
                } else {
                    button { key: "{i}", class: "link link-primary", onclick: move |_| shown.set(Some(i)), "{label} ({n})" }
                }
            }
        }
    }
}

/// The olc link's modal on the cn=config page: what the prefix is, how
/// slapd.conf's directives became olc attributes, and the entries they sit
/// on.
const OLC_1: &str = "olc stands for OpenLDAP configuration. Every attribute and object class of slapd's configuration schema starts with it - olcLogLevel, olcSuffix, olcDatabaseConfig - so the configuration can live in a directory tree, cn=config, without its names clashing with any schema the data uses. They are built into slapd; no schema file defines them.";
const OLC_MAP: [(&str, &str); 10] = [
    ("loglevel stats", "olcLogLevel: stats, on cn=config"),
    ("threads 16", "olcThreads: 16, on cn=config"),
    (
        "TLSCertificateFile /path",
        "olcTLSCertificateFile: /path, on cn=config",
    ),
    (
        "moduleload memberof",
        "olcModuleLoad: memberof, on cn=module{0},cn=config",
    ),
    (
        "include core.schema",
        "an entry cn={0}core,cn=schema,cn=config with olcAttributeTypes and olcObjectClasses",
    ),
    ("database mdb", "an entry olcDatabase={1}mdb,cn=config"),
    (
        "suffix dc=example,dc=org",
        "olcSuffix, on the database entry",
    ),
    ("rootdn cn=admin,...", "olcRootDN, on the database entry"),
    (
        "access to ... by ...",
        "olcAccess: {0}to ... by ..., on the database entry",
    ),
    (
        "overlay memberof",
        "an entry olcOverlay={0}memberof under the database",
    ),
];
const OLC_ENTRIES: &str = "cn=config                          olcGlobal: the server as a whole
cn=module{0},cn=config             olcModuleList: modules to load
cn=schema,cn=config                olcSchemaConfig: the schema, one child per file
olcDatabase={-1}frontend,cn=config olcDatabaseConfig: defaults for every database
olcDatabase={0}config,cn=config    olcDatabaseConfig: cn=config itself
olcDatabase={1}mdb,cn=config       olcDatabaseConfig + olcMdbConfig: your data
olcOverlay={0}memberof,olcDatabase={1}mdb,cn=config
                                   olcOverlayConfig + olcMemberOf";
const OLC_2: &str = "The {N} in a name or value is its place in an ordered list - databases, schema files, olcAccess rules - because LDAP itself keeps no order. A change made with ldapmodify takes effect at once, with no restart, and slapd writes it to the files in slapd.d; never edit those files by hand, as each carries a checksum.";
const OLC_EXAMPLE: &str =
    "ldapsearch -Y EXTERNAL -H ldapi:/// -LLL -b cn=config -s base olcLogLevel

ldapmodify -Y EXTERNAL -H ldapi:/// <<EOF
dn: cn=config
changetype: modify
replace: olcLogLevel
olcLogLevel: stats
EOF";

#[component]
fn OlcModal() -> Element {
    rsx! {
        div { class: "grid gap-x-8 lg:grid-cols-2",
            div {
                p { class: "text-sm leading-relaxed text-base-content/80", "{OLC_1}" }
                h4 { class: "{H4} mt-4", "From slapd.conf to olc" }
                table { class: "table table-xs mt-1 text-xs",
                    thead { tr { th { "slapd.conf" } th { "cn=config" } } }
                    tbody {
                        for (old , new) in OLC_MAP {
                            tr { key: "{old}",
                                td { class: "align-top font-mono", "{old}" }
                                td { class: "align-top font-mono", "{new}" }
                            }
                        }
                    }
                }
                p { class: INFO_PARA_CLASS, "slaptest -f slapd.conf -F slapd.d converts a whole file." }
            }
            div {
                h4 { class: H4, "The entries and their object classes" }
                pre { class: PRE, "{OLC_ENTRIES}" }
                p { class: INFO_PARA_CLASS, "{OLC_2}" }
                h4 { class: "{H4} mt-4", "Read and change one" }
                pre { class: PRE, "{OLC_EXAMPLE}" }
            }
        }
        WhereToFind { topic: "olc" }
    }
}

#[component]
pub fn ConfigTopic(topic: String) -> Element {
    let tree = use_resource(api::admin_config);
    // Which of the topic's groups is shown; None for all.
    let mut shown = use_signal(|| None::<usize>);
    let topic_now = topic.clone();
    use_effect(use_reactive!(|topic_now| {
        let _ = topic_now;
        shown.set(None);
    }));
    // cn=Monitor reports some values slapd is running with, defaults
    // included - the only way to read a default from the server.
    let monitor = use_resource(api::admin_monitor);
    let Some((slug, title, intro)) = TOPICS.iter().find(|t| t.0 == topic).copied() else {
        return rsx! { p { "No such config topic: {topic}" } };
    };
    let t = match &*tree.read() {
        None => return rsx! { p { class: "opacity-70", "Reading cn=config…" } },
        Some(Err(e)) => return rsx! { p { class: "text-error", "Backend unreachable: {e}" } },
        Some(Ok(t)) => t.clone(),
    };
    let m = match &*monitor.read() {
        Some(Ok(m)) => m.clone(),
        _ => AdminTree::default(),
    };

    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::Config {}, "Config" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{title}" }
        }
        p { class: "mb-4 text-sm text-base-content/80", "{intro}" }
        if slug == "cn-config" {
            p { class: "-mt-2 mb-4 text-sm text-base-content/80",
                "Every setting's name here starts with "
                InfoButton { title: "olc: OpenLDAP configuration", label: "olc", wide: true, OlcModal {} }
                "."
            }
        }
        AdminState { admin: t.admin.clone(), what: "cn=config" }
        GroupLinks { slug, total: SETTINGS.iter().filter(|d| d.topic == slug).count(), shown }
        div { class: "flex flex-wrap items-start gap-4",
            match slug {
                "nixos" => rsx! { NixosTiles { tree: t.clone() } },
                "listeners" => rsx! { ListenerTiles { nixos: t.nixos_config.clone() } },
                "schema" => rsx! {
                    SchemaTiles { tree: t.clone() }
                    super::config_schema::SchemaEditor { nixos: t.nixos_config.clone(), looks_nixos: t.looks_nixos }
                },
                "database-section" => rsx! { super::config_dbsection::DatabaseSections { tree: t.clone() } },
                _ => rsx! {},
            }
            for (i , def) in SETTINGS
                .iter()
                .enumerate()
                .filter(|(_, d)| d.topic == slug)
                .filter(|(_, d)| shown().is_none_or(|g| GROUPS[g].2.contains(&d.attr)))
            {
                for (dn , read) in targets(def.place, &t) {
                    SettingTile {
                        key: "{i}-{dn}",
                        index: i,
                        dn: dn.clone(),
                        current: if read { Some(t.entry(&dn).map(|e| e.values(def.attr)).unwrap_or_default()) } else { None },
                        in_force: in_force(def.attr, &dn, &t, &m),
                        nixos: t.nixos_config.clone(),
                        looks_nixos: t.looks_nixos,
                    }
                }
            }
            if slug == "modules" {
                AddOverlay { nixos: t.nixos_config.clone(), looks_nixos: t.looks_nixos }
            }
        }
    }
}

/// Whether the current values could be read, and if not, why.
#[component]
pub(super) fn AdminState(admin: AdminInfo, what: &'static str) -> Element {
    if admin.configured && admin.error.is_none() {
        let identity = admin.identity.clone().unwrap_or_default();
        let url = admin.url.clone().unwrap_or_default();
        return rsx! {
            div { class: "mb-4 flex items-center gap-2",
                p { class: NOTE_CLASS,
                    "Current values read from {what} as {identity}, over "
                    if url.starts_with("ldapi:") {
                        InfoButton { title: "ldapi:/// - what the three slashes mean", label: url.clone(), wide: true,
                            LdapiModal {}
                        }
                    } else {
                        "{url}"
                    }
                    "."
                }
                InfoButton { title: "The app's admin connection", wide: true,
                    AdminConnection { identity, url, what }
                }
            }
        };
    }
    let (head, body) = if !admin.configured {
        (
            "Current values unknown".to_string(),
            format!("The app has no admin identity, so it cannot read {what}; the tiles show OpenLDAP's defaults. Set LDAP_APP_ADMIN_URL in the backend's environment - ldapi:/// for the local socket with no password, or a URL with LDAP_APP_ADMIN_BIND_DN - and give that identity read access to {what}."),
        )
    } else {
        (
            format!("{what} could not be read"),
            format!(
                "{} - as {}. If the server answers no such object, its access rules do not let this identity read {what}.",
                admin.error.clone().unwrap_or_default(),
                admin.identity.clone().unwrap_or_else(|| "no identity".into())
            ),
        )
    };
    rsx! {
        div { class: "mb-4 max-w-3xl rounded-box border border-warning/50 p-3 text-sm",
            div { class: "font-medium text-warning", "{head}" }
            div { class: "mt-1 text-base-content/80", "{body}" }
        }
    }
}

/// The ldapi:/// link's modal: an LDAP URL taken apart, slash by slash.
const LDAPI_1: &str = "An LDAP URL has the form scheme://host/DN?attributes?scope?filter. ldapi:/// is that form with the host and the DN left empty, which is why the slashes pile up.";
const LDAPI_PARTS: &str = "ldapi:///
|    |||'-- 3rd slash: ends the host part, which is empty; the DN would follow, also empty
|    ||'--- 2nd slash \\  together //: a host part follows - none here,
|    |'---- 1st slash /  so the default socket
|    '----- the colon: ends the scheme
'---------- the scheme: LDAP over a Unix socket, not the network";
const LDAPI_2: &str = "For ldapi the host part is not a host name but the socket's path, with each / written %2F so it does not end the host part: ldapi://%2Frun%2Fopenldap%2Fldapi is the same socket spelled out. Left empty, it means the socket path built into OpenLDAP on this system (see the table below), which is why ldapi:/// is what everyone writes.";
const LDAPI_3: &str = "The same rule makes ldap:/// on a server mean every address on port 389, and on a client localhost. ldap://127.0.0.1/ has a host and an empty DN; ldap://ldap.example.org/dc=example,dc=org?uid?sub?(uid=jdoe) uses every part. Over the socket there is no TLS and no password to send: with -Y EXTERNAL the kernel tells slapd which Unix user connected.";

#[component]
fn LdapiModal() -> Element {
    rsx! {
        div { class: "max-w-3xl",
            p { class: "text-sm leading-relaxed text-base-content/80", "{LDAPI_1}" }
            pre { class: PRE, "{LDAPI_PARTS}" }
            p { class: INFO_PARA_CLASS, "{LDAPI_2}" }
            p { class: INFO_PARA_CLASS, "{LDAPI_3}" }
        }
        WhereToFind { topic: "socket" }
    }
}

/// The admin connection explained from what the backend reports, so it reads
/// right for any server: a peercred identity is taken apart, a bind DN is not.
#[component]
fn AdminConnection(identity: String, url: String, what: &'static str) -> Element {
    // gidNumber=G+uidNumber=U,cn=peercred,cn=external,cn=auth
    let peercred = identity.ends_with("cn=peercred,cn=external,cn=auth");
    let num = |key: &str| {
        identity
            .split([',', '+'])
            .find_map(|p| p.strip_prefix(key))
            .unwrap_or("?")
            .to_string()
    };
    let (uid, gid) = (num("uidNumber="), num("gidNumber="));
    let address = if url.starts_with("ldapi:") {
        "the server's Unix socket: no network, so the app runs on the same machine as slapd"
    } else if url.starts_with("ldaps:") {
        "the network, encrypted with TLS from the first byte"
    } else {
        "the network; encrypted only if StartTLS is used"
    };
    rsx! {
        div { class: "lg:columns-2 lg:gap-8",
            div { class: "break-inside-avoid",
                p { class: "text-sm leading-relaxed text-base-content/80",
                    "The backend opens its own connection to the server, apart from your browser, to read {what}. It only reads: a change made on these pages is prepared as LDIF for you to apply."
                }
                table { class: "table table-xs mt-3",
                    tbody {
                        tr {
                            td { class: "align-top whitespace-nowrap text-base-content/60", "Address" }
                            td { span { class: "font-mono", "{url}" } " - {address}" }
                        }
                        tr {
                            td { class: "align-top whitespace-nowrap text-base-content/60", "Identity" }
                            td { span { class: "font-mono break-all", "{identity}" } " - as the server reports it (the Who am I? operation)" }
                        }
                    }
                }
            }
            if peercred {
                div { class: "break-inside-avoid",
                    h4 { class: "{H4}", "Reading the identity" }
                    p { class: INFO_PARA_CLASS,
                        "No bind DN is set, so the app logs in with SASL EXTERNAL and sends no password. The kernel tells slapd which Unix user opened the socket, and slapd writes that down as a DN:"
                    }
                    ul { class: "mt-1 list-disc space-y-1 pl-5 text-sm leading-relaxed text-base-content/80",
                        li { span { class: "font-mono", "uidNumber={uid}" } " - the user the backend runs as" }
                        li { span { class: "font-mono", "gidNumber={gid}" } " - that user's primary group" }
                        li { span { class: "font-mono", "cn=peercred,cn=external,cn=auth" } " - the fixed tail slapd gives every login over the socket" }
                    }
                    p { class: INFO_PARA_CLASS,
                        "It is not an entry: nothing under cn=auth exists in the directory. The access rules on {what} name this DN (or map it with olcAuthzRegexp) to let it read. The same program run as another user gets another DN, and is refused."
                    }
                }
            } else {
                div { class: "break-inside-avoid",
                    h4 { class: "{H4}", "Reading the identity" }
                    p { class: INFO_PARA_CLASS,
                        "An entry in the directory: the app binds as LDAP_APP_ADMIN_BIND_DN with LDAP_APP_ADMIN_PASSWORD. The access rules on {what} must let this entry read."
                    }
                }
            }
            if what == "cn=config" {
                div { class: "break-inside-avoid",
                    h4 { class: "{H4}", "Why most values say not set" }
                    p { class: INFO_PARA_CLASS,
                        "cn=config stores only what someone set. A setting left alone is not written there with its default: the attribute is absent, slapd uses its built-in value, and the tile shows \"not set - default …\". Most servers set a handful - certificates, log level, a few limits - and leave the rest. On a NixOS-managed server cn=config holds exactly what services.openldap.settings declares, rebuilt at every start."
                    }
                    p { class: INFO_PARA_CLASS,
                        "It is not a failed read: when cn=config cannot be read at all, a warning replaces this line. The one catch is the access rules - if they hide single attributes from this identity, those look not set too."
                    }
                }
            }
            div { class: "break-inside-avoid",
                h4 { class: "{H4}", "Where it is set" }
                p { class: INFO_PARA_CLASS,
                    "In the backend's environment, not in slapd: LDAP_APP_ADMIN_URL for the address, LDAP_APP_ADMIN_BIND_DN and LDAP_APP_ADMIN_PASSWORD for a bind. Unset bind DN means SASL EXTERNAL. Restart the backend after a change."
                }
            }
        }
        if url.starts_with("ldapi:") {
            WhereToFind { topic: "socket" }
        }
    }
}

fn normalise(v: &[String]) -> Vec<String> {
    v.iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[component]
fn SettingTile(
    index: usize,
    dn: String,
    /// None: not read. Some(empty): read, and not set.
    current: Option<Vec<String>>,
    /// The value slapd runs with, from cn=Monitor, where it reports one.
    #[props(default)]
    in_force: Option<String>,
    nixos: Option<String>,
    looks_nixos: bool,
) -> Element {
    let def = &SETTINGS[index];
    let initial = current.clone().unwrap_or_default();
    let mut text = use_signal(|| initial.join("\n"));
    let mut picked = use_signal(|| initial.clone());

    let edited: Vec<String> = match def.kind {
        Kind::Choices(_) => picked(),
        Kind::Lines => normalise(&text().lines().map(str::to_string).collect::<Vec<_>>()),
        _ => normalise(&[text()]),
    };
    let changed = match &current {
        Some(c) => normalise(c) != edited,
        None => !edited.is_empty(),
    };
    let multi = matches!(def.kind, Kind::Lines | Kind::Choices(_));
    let shown = match (&current, &in_force) {
        (Some(c), Some(v)) if c.is_empty() => {
            format!("{v} - in force, read from cn=Monitor; not in cn=config, so OpenLDAP's default")
        }
        (None, Some(v)) => format!("{v} - in force, read from cn=Monitor"),
        (None, None) => "not read".to_string(),
        (Some(c), _) if c.is_empty() => format!("not set - default {}", def.default),
        (Some(c), _) => c.join(if multi { " · " } else { "" }),
    };
    let input_class = "input input-sm input-bordered mt-2 w-full font-mono text-xs";

    rsx! {
        div { class: "card w-full max-w-md bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "font-mono text-sm font-semibold", "{def.attr}" }
                    InfoButton { title: def.attr.to_string(), body: def.how.to_string(),
                        p { class: INFO_PARA_CLASS, "Default when not set: {def.default}." }
                        ApplyNote {}
                    }
                }
                p { class: "text-sm text-base-content/80", "{def.what}" }
                p { class: "break-all font-mono text-xs text-base-content/50", "{dn}" }
                p { class: LABEL_CLASS,
                    span { class: "text-base-content/60", "Now: " }
                    span { class: "font-mono", "{shown}" }
                }
                match def.kind {
                    Kind::Choices(options) => rsx! {
                        div { class: "mt-2 flex flex-wrap gap-x-4 gap-y-1",
                            for o in options.iter() {
                                label { key: "{o}", class: "flex cursor-pointer items-center gap-1.5 text-xs",
                                    input {
                                        r#type: "checkbox",
                                        class: "checkbox checkbox-xs",
                                        checked: picked().iter().any(|p| p.eq_ignore_ascii_case(o)),
                                        onchange: move |e: Event<FormData>| {
                                            let mut v = picked();
                                            v.retain(|p| !p.eq_ignore_ascii_case(o));
                                            if e.checked() { v.push(o.to_string()); }
                                            picked.set(v);
                                        },
                                    }
                                    span { class: "font-mono", "{o}" }
                                }
                            }
                        }
                    },
                    Kind::Choice(options) => rsx! {
                        select {
                            class: "select select-sm select-bordered mt-2 w-full font-mono text-xs",
                            value: "{text}",
                            onchange: move |e: Event<FormData>| text.set(e.value()),
                            // selected per option: a select's value alone is
                            // not applied before its options exist.
                            option { value: "", selected: text().is_empty(), "(not set)" }
                            for o in options.iter() {
                                option { key: "{o}", value: "{o}", selected: text() == *o, "{o}" }
                            }
                        }
                    },
                    Kind::Lines => rsx! {
                        textarea {
                            class: "textarea textarea-bordered mt-2 w-full font-mono text-xs leading-relaxed",
                            rows: "{(text().lines().count() + 1).clamp(2, 8)}",
                            value: "{text}",
                            placeholder: "one value per line",
                            oninput: move |e: Event<FormData>| text.set(e.value()),
                        }
                    },
                    Kind::Number => rsx! {
                        input { class: input_class, r#type: "number", value: "{text}", placeholder: "{def.default}",
                            oninput: move |e: Event<FormData>| text.set(e.value()) }
                    },
                    Kind::Text => rsx! {
                        input { class: input_class, value: "{text}", placeholder: "{def.default}",
                            oninput: move |e: Event<FormData>| text.set(e.value()) }
                    },
                }
                if changed {
                    Prepared {
                        ldif: ldif_modify(&dn, def.attr, &edited),
                        nix: nix_assign(&dn, def.attr, &edited, multi),
                        nixos: nixos.clone(),
                        looks_nixos,
                    }
                }
            }
        }
    }
}

#[component]
fn AddOverlay(nixos: Option<String>, looks_nixos: bool) -> Element {
    let mut pick = use_signal(String::new);
    let chosen = ADDABLE_OVERLAYS.iter().find(|o| o.0 == pick());
    rsx! {
        div { class: "card w-full max-w-md bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "Add an overlay" }
                    InfoButton { title: "Adding an overlay",
                        body: "An overlay is added as a new child entry of the database it works on, named olcOverlay={{n}}name; n fixes its place in the stack, so overlays that depend on others go after them. The entry's object class says which overlay it is, and its settings are attributes on it - add them once the entry exists, from this page.\n\nAll overlays listed here are built into OpenLDAP 2.6; a build that has them as modules needs the module loaded first (olcModuleLoad).",
                        ApplyNote {}
                    }
                }
                p { class: "text-sm text-base-content/80", "Pick one to prepare its entry on the data database." }
                select {
                    class: "select select-sm select-bordered mt-2 w-full text-xs",
                    onchange: move |e: Event<FormData>| pick.set(e.value()),
                    option { value: "", "(choose)" }
                    for (name , what , _) in ADDABLE_OVERLAYS {
                        option { key: "{name}", value: "{name}", "{name} - {what}" }
                    }
                }
                if let Some((name, _, class)) = chosen {
                    {
                        let dn = format!("olcOverlay={{9}}{name},olcDatabase={{1}}mdb,cn=config");
                        let attrs = [("objectClass", "olcOverlayConfig".to_string()), ("objectClass", class.to_string()), ("olcOverlay", format!("{{9}}{name}"))];
                        rsx! {
                            p { class: "mt-2 {NOTE_CLASS}",
                                "{{9}} puts it last in the stack and olcDatabase={{1}}mdb is the usual data database: adjust both to the server."
                            }
                            Prepared {
                                ldif: ldif_add(&dn, &attrs),
                                nix: nix_entry(&dn, &attrs),
                                nixos: nixos.clone(),
                                looks_nixos,
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NixosTiles(tree: AdminTree) -> Element {
    let detected = if tree.entries.is_empty() {
        "unknown - cn=config could not be read".to_string()
    } else if tree.looks_nixos {
        "yes: cn=config names files in /nix/store".to_string()
    } else {
        "no: cn=config names no file in /nix/store".to_string()
    };
    rsx! {
        div { class: "card w-full max-w-md bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "font-mono text-sm font-semibold", "LDAP_APP_NIXOS_CONFIG" }
                    InfoButton { title: "LDAP_APP_NIXOS_CONFIG",
                        body: "A setting of this app, not of slapd: the path of the NixOS file that declares services.openldap. Set it in the backend's environment (~/.config/ldap/env) when the server is NixOS-managed, then restart the backend. Every prepared change then also shows its NixOS form and the rebuild command.\n\nWhy it matters: NixOS rebuilds cn=config read-only from that file at every start, so a change made with ldapmodify does not last. The app only names the file - it never writes it." }
                }
                p { class: LABEL_CLASS,
                    span { class: "text-base-content/60", "Now: " }
                    span { class: "font-mono", {tree.nixos_config.clone().unwrap_or_else(|| "not set".into())} }
                }
            }
        }
        div { class: "card w-full max-w-md bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "Looks NixOS-managed" }
                    InfoButton { title: "Detecting NixOS",
                        body: "When cn=config can be read, the app looks for values naming files in /nix/store - the module path, certificates, schema files. Such paths only exist on NixOS, so a server that has them is almost surely configured by a NixOS module. If LDAP_APP_NIXOS_CONFIG is not set on such a server, every prepared change carries a warning that ldapmodify alone will not last." }
                }
                p { class: LABEL_CLASS,
                    span { class: "text-base-content/60", "Now: " }
                    span { class: "font-mono", "{detected}" }
                }
            }
        }
    }
}

#[component]
fn ListenerTiles(nixos: Option<String>) -> Element {
    let monitor = use_resource(api::admin_monitor);
    let urls: Vec<String> = match &*monitor.read() {
        Some(Ok(t)) => t
            .entries
            .iter()
            .filter(|e| {
                e.dn()
                    .to_ascii_lowercase()
                    .ends_with("cn=listeners,cn=monitor")
            })
            .flat_map(|e| e.values("labeledURI"))
            .collect(),
        _ => vec![],
    };
    let nix = nixos.as_ref().map(|f| {
        format!(
            "# in {f}\nservices.openldap.urlList = [ {} ];",
            if urls.is_empty() {
                "\"ldap:///\" \"ldapi:///\"".to_string()
            } else {
                urls.iter()
                    .map(|u| format!("\"{u}\""))
                    .collect::<Vec<_>>()
                    .join(" ")
            }
        )
    });
    rsx! {
        div { class: "card w-full max-w-md bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "Listening on" }
                    InfoButton { title: "Listeners",
                        body: "Where slapd accepts connections is not in cn=config: it is slapd's -h option, a list of URLs given when it starts - ldap:/// for every address on port 389, ldap://127.0.0.1/ for this machine only, ldaps:/// for TLS on 636, ldapi:/// for the local socket. So it cannot be changed with ldapmodify.\n\nWhere -h is set depends on the system: SLAPD_SERVICES in /etc/default/slapd on Debian and Ubuntu, SLAPD_URLS in /etc/sysconfig/slapd on Red Hat, services.openldap.urlList on NixOS. A change takes effect when slapd restarts. Before listening beyond 127.0.0.1, require TLS for binds (olcSecurity) and decide on anonymous reading." }
                }
                if urls.is_empty() {
                    p { class: NOTE_CLASS, "The live list comes from cn=Monitor, which the admin identity cannot read." }
                } else {
                    for u in urls.iter() {
                        p { key: "{u}", class: "font-mono text-xs", "{u}" }
                    }
                }
                if let Some(n) = nix {
                    p { class: "mt-2 {NOTE_CLASS}", "On NixOS the list is urlList; edit it, then sudo nixos-rebuild switch:" }
                    pre { class: PRE, "{n}" }
                }
            }
        }
    }
}

#[component]
fn SchemaTiles(tree: AdminTree) -> Element {
    let loaded: Vec<(String, String)> = tree
        .entries
        .iter()
        .filter(|e| {
            e.dn()
                .to_ascii_lowercase()
                .ends_with(",cn=schema,cn=config")
        })
        .map(|e| {
            (
                e.first("cn").unwrap_or_default(),
                e.first("olcAttributeTypes;count")
                    .unwrap_or_else(|| "0".into()),
            )
        })
        .collect();
    let mut pick = use_signal(String::new);
    let is_loaded = |name: &str| {
        loaded
            .iter()
            .any(|(cn, _)| cn.rsplit('}').next() == Some(name))
    };
    let choice = SCHEMA_FILES.iter().find(|f| f.0 == pick());
    rsx! {
        div { class: "card w-full max-w-md bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "Loaded" }
                    InfoButton { title: "Loaded schema",
                        body: "Each schema file becomes one child of cn=schema, numbered in load order: {{0}}core, {{1}}cosine and so on. A file that builds on another must come after it. Once loaded, a schema stays in cn=config - removing one is not supported while entries use it." }
                }
                if loaded.is_empty() {
                    p { class: NOTE_CLASS, "cn=schema could not be read." }
                }
                for (cn , count) in loaded.iter() {
                    p { key: "{cn}", class: "text-xs",
                        span { class: "font-mono", "{cn}" }
                        span { class: "text-base-content/60", " - {count} attribute types" }
                    }
                }
            }
        }
        div { class: "card w-full max-w-md bg-base-100 shadow",
            div { class: "card-body gap-1 p-4",
                div { class: "flex items-center gap-2",
                    h2 { class: "text-sm font-semibold", "Load a schema file" }
                    InfoButton { title: "Loading a schema file",
                        body: "OpenLDAP ships its schema files as LDIF, ready to add to cn=schema with ldapadd; where they are depends on the system - /etc/openldap/schema on many, /etc/ldap/schema on Debian, the package's etc/schema on NixOS. Load a file only when entries need its classes or attributes, and after the files it depends on.\n\nOn NixOS a schema file is one more path in services.openldap.settings.children.\"cn=schema\".includes.",
                        ApplyNote {}
                    }
                }
                select {
                    class: "select select-sm select-bordered mt-2 w-full text-xs",
                    onchange: move |e: Event<FormData>| pick.set(e.value()),
                    option { value: "", "(choose)" }
                    for (name , what) in SCHEMA_FILES {
                        option { key: "{name}", value: "{name}", disabled: is_loaded(name),
                            if is_loaded(name) { "{name} - loaded" } else { "{name} - {what}" }
                        }
                    }
                }
                if let Some((name, _)) = choice {
                    div { class: "mt-3 rounded-box border border-base-300 p-3",
                        div { class: "text-sm font-semibold", "Prepared change" }
                        pre { class: PRE, "sudo ldapadd -Y EXTERNAL -H ldapi:/// -f /etc/openldap/schema/{name}.ldif" }
                        if let Some(file) = tree.nixos_config.clone() {
                            p { class: "mt-2 {NOTE_CLASS}", "On NixOS, in {file}, then sudo nixos-rebuild switch:" }
                            pre { class: PRE, "services.openldap.settings.children.\"cn=schema\".includes = [\n  # ...the files already there, then:\n  \"${{pkgs.openldap}}/etc/schema/{name}.ldif\"\n];" }
                        }
                    }
                }
            }
        }
    }
}
