//! Security: how the directory is protected - who may read and change what,
//! and how connections and passwords are kept safe. Topics to follow.
//!
//! The Encryption tile describes this server as it is set up - the local CA
//! and openldap.nix - so change it together with those.
use super::authentication_diagram::AuthenticationDiagram;
use super::authorisation::AuthorisationTile;
use super::security_diagram::SecurityDiagram;
use crate::api::{self, Health, Status};
use crate::components::{places, InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;

const PRE_CLASS: &str =
    "mt-2 overflow-x-auto rounded-box bg-base-200 p-3 font-mono text-xs leading-relaxed";

const APP_SETTINGS: &str = "LDAP_APP_URL=ldaps://ldap.example.org   TLS from the start, port 636
LDAP_APP_STARTTLS=1                    upgrade an ldap:// connection
LDAP_APP_CA_FILE=/var/lib/local-ca/ca.pem
                                       trust this CA as well as the system's
LDAP_APP_TLS_NO_VERIFY=1               accept any certificate (lab only)";

const SERVER_CONFIG: &str = "olcTLSCertificateFile: /var/lib/openldap-tls/cert.pem
olcTLSCertificateKeyFile: /var/lib/openldap-tls/key.pem
olcTLSCACertificateFile: /var/lib/local-ca/ca.pem";

#[component]
pub fn Security() -> Element {
    rsx! {
        div { class: "mb-2 flex items-baseline gap-4",
            h1 { class: "text-2xl font-semibold", "Security" }
            SecurityDiagram {}
        }
        p { class: "mb-4 text-sm text-base-content/80",
            "How the directory is protected: who may read and change which entries, how connections are encrypted, and how passwords are stored."
        }
        div { class: "flex flex-wrap items-stretch gap-4",
            EncryptionTile {}
            AuthenticationTile {}
            AuthorisationTile {}
        }
    }
}

/// How identities are bound, as openldap.nix sets them up. Static: the app
/// binds anonymously and cannot read cn=config to check them live.
const BIND_ACCOUNTS: [(&str, &str); 4] = [
    (
        "root over the local socket",
        "SASL EXTERNAL on ldapi:///: the kernel tells slapd the caller is uid 0, no password at all. Mapped to manage on cn=config and the data. Cannot be used over the network.",
    ),
    (
        "cn=admin,ou=services",
        "password bind, for GUI tools such as Apache Directory Studio: write access to the data tree, not to cn=config.",
    ),
    (
        "cn=svc-glpi,ou=services",
        "password bind, GLPI's service account: reads the tree to find and check users.",
    ),
    (
        "every user (uid=...)",
        "password bind on their own entry: may read it and change their own password.",
    ),
];

/// The data tree's olcAccess rules as openldap.nix sets them, each with what
/// it means. Static for the same reason as BIND_ACCOUNTS.
pub(super) const ACCESS_RULES: [(&str, &str); 3] = [
    (
        "{0} to * by root manage by cn=admin write by * break",
        "root over the socket controls everything; the admin reads and writes everything, passwords included; everyone else falls through to the next rules",
    ),
    (
        "{1} to attrs=userPassword by self write by anonymous auth by * none",
        "a user changes their own password; an anonymous connection may only use a password to bind; nobody reads one",
    ),
    (
        "{2} to * by svc-glpi read by self read by * none",
        "GLPI's account reads everything; each user reads their own entry; nothing else",
    ),
];

/// Worked examples of the rules in ACCESS_RULES: who, rule 0, rule 1,
/// rule 2, result.
pub(super) const LEVEL_EXAMPLES: [[&str; 5]; 5] = [
    [
        "jdoe reads another user's mail",
        "not root or admin: by * break",
        "other attribute, skipped",
        "not svc-glpi, not self: by * none",
        "entry left out",
    ],
    [
        "jdoe changes their own password",
        "break",
        "by self write",
        "-",
        "allowed",
    ],
    [
        "anonymous, binding as jdoe",
        "break",
        "by anonymous auth",
        "-",
        "password checked",
    ],
    [
        "svc-glpi reads jdoe's mail",
        "break",
        "skipped",
        "by svc-glpi read",
        "allowed",
    ],
    [
        "cn=admin resets jdoe's password",
        "by admin write",
        "-",
        "-",
        "allowed",
    ],
];

const TIGHTEN: &str = "olcSecurity: simple_bind=128   no password bind without TLS
olcDisallows: bind_anon         no anonymous bind at all
olcRequires: authc              every operation needs a login";

/// A term in the Authentication modal: key, title, body, link, link text.
type TermDef = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

/// Every term the Authentication modal links, each opening its own modal.
const TERMS: [TermDef; 17] = [
    (
        "bind",
        "Bind",
        "A bind is the LDAP operation that logs a connection in. The client sends a BindRequest with a name and credentials - a dn and a password, or a SASL mechanism and its data - and the server answers with a result code: success, or why not (invalidCredentials, for one).\n\nOn success the identity is attached to the connection, and every later request runs as it. A new bind replaces it; an empty bind makes the connection anonymous again. The connection itself, and its TLS, stay as they were.",
        "https://www.rfc-editor.org/rfc/rfc4511#section-4.2",
        "RFC 4511 §4.2: the Bind operation",
    ),
    (
        "dse",
        "DSE",
        "DSA-specific entry: an entry a server (a DSA, directory system agent, in X.500 terms) holds about itself rather than about the directory.\n\nThe root DSE is the one with the empty name. Anyone may read it, anonymous clients too, and it says what the server offers: its naming contexts, the LDAP versions, controls, extended operations, features and SASL mechanisms it supports, and where its schema is. Clients read it first to learn what they can ask for.",
        "https://www.rfc-editor.org/rfc/rfc4512#section-5.1",
        "RFC 4512 §5.1: the root DSE",
    ),
    (
        "socket",
        "Local socket (ldapi)",
        "A Unix domain socket: a special file - here /run/openldap/ldapi - through which two programs on the same machine talk directly, through the kernel, with no TCP/IP and no network. Clients reach it with the URL ldapi:///.\n\nNothing on it crosses a wire, so nothing can be overheard and it needs no TLS: slapd counts it as encrypted (olcLocalSSF, 71 by default), so rules that demand encryption are met.\n\nThe kernel also tells slapd who is calling - the user and group IDs of the client process (SO_PEERCRED). SASL EXTERNAL takes that as the identity: root, uid 0, becomes gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth, with no password at all. Anyone on the machine may connect; what they get depends on who the kernel says they are.",
        "https://www.openldap.org/doc/admin26/sasl.html#EXTERNAL",
        "OpenLDAP Admin Guide: SASL EXTERNAL",
    ),
    (
        "scram",
        "SCRAM",
        "Salted Challenge Response Authentication Mechanism - SCRAM-SHA-1 and SCRAM-SHA-256. Client and server each prove they know the password without it crossing the connection: the server sends a salt and a random nonce, the client answers with a proof computed from them and the password, and the server answers with a proof of its own, so the client knows it is not talking to an impostor.\n\nThe server needs the password stored in SCRAM's own salted form. An Argon2 hash in userPassword is not that form, which is why SCRAM is offered here but has no accounts behind it.",
        "https://www.rfc-editor.org/rfc/rfc5802",
        "RFC 5802: SCRAM",
    ),
    (
        "gssapi",
        "GSSAPI",
        "Generic Security Service API: the SASL mechanism for Kerberos. A user logs in once to the Kerberos realm and gets a ticket; the LDAP client then shows a service ticket for ldap/<host> instead of a password, so no password reaches the directory server at all. Active Directory logs every domain user in this way.\n\nkinit is the command that does that one login: kinit jdoe@EXAMPLE.LOCAL asks for the password once, sends proof of it to the Kerberos server (the KDC) and gets back a ticket-granting ticket, kept in a credential cache such as /tmp/krb5cc_1000 and valid for some hours. klist shows it, kdestroy throws it away. A desktop login can run it for you. From then on every program - ldapsearch -Y GSSAPI among them - uses that ticket to ask the KDC for a service ticket, without asking for the password again.\n\nA keytab is how slapd proves its own side. Every service has its own Kerberos name, a principal - here ldap/nixos.local@EXAMPLE.LOCAL - with a secret key the KDC also knows. The keytab is a file holding that key, for example /etc/krb5.keytab or one only slapd can read; with it slapd decrypts the service tickets clients bring, which proves the KDC issued them and says who the client is, with no password typed. Whoever has the keytab can pose as the service, so it is guarded like a private key.\n\nIt also needs the machines' clocks in step, within five minutes by default, because tickets carry timestamps. None of this is set up here: there is no Kerberos realm on this machine.",
        "https://www.rfc-editor.org/rfc/rfc4752",
        "RFC 4752: the Kerberos V5 GSSAPI SASL mechanism",
    ),
    (
        "argon2",
        "Argon2",
        "A password-hashing function, winner of the Password Hashing Competition in 2015. It is slow and memory-hard on purpose: every guess costs time and many megabytes of memory, which takes away the edge graphics cards and custom chips have against fast hashes such as SHA.\n\nEach hash gets its own random salt, so two equal passwords look different. OpenLDAP loads it as the argon2 module (olcModuleLoad) and, with olcPasswordHash {ARGON2}, writes userPassword as {ARGON2}$argon2id$v=19$m=…,t=…,p=…$salt$hash. At a bind it hashes the password given with the same salt and settings and compares the two.\n\nThe slowness costs a real user little: one hash per login. With the module's defaults - 2 passes over 64 MB (m=65536,t=2,p=1) - that is about 0.1 s on this machine, too short to notice. An attacker with a stolen hash pays the same for every guess, billions of times over. It does cost the server: each bind needs the memory while it runs, so many logins at once, or a flood of wrong passwords, weigh on it - which the ppolicy overlay's lockout limits. Only the bind is slow: later requests on the same connection run at full speed.\n\nThe cost can be tuned by giving the module parameters where it is loaded, as in olcModuleLoad: argon2 m=32768 t=2 (memory in KiB, passes). New hashes use the new values; existing ones keep theirs, since each hash carries its own settings.",
        "https://www.rfc-editor.org/rfc/rfc9106",
        "RFC 9106: Argon2",
    ),
    (
        "slapd",
        "How slapd decides",
        "slapd - the stand-alone LDAP daemon - is the OpenLDAP server program itself.\n\nIt runs its access check for every entry and every attribute an operation touches, not once per request: a search returning 100 entries of 5 attributes each means hundreds of checks. That is why the order of the rules matters for speed as well as meaning, and why a level can differ from one attribute of an entry to the next.\n\nThe identity it checks is the connection's authorization identity: the dn from the bind, after any olcAuthzRegexp mapping.",
        "https://www.openldap.org/software/man.cgi?query=slapd.access",
        "slapd.access(5): how access is checked",
    ),
    (
        "search",
        "What a search needs",
        "A search is checked in steps. The search base needs search on its entry. Every attribute the filter tests needs search too, so a filter like (mail=*@example.org) cannot be used to find out values one may not see. Each entry found needs read on the entry, and each attribute returned needs read; attributes that fail are dropped silently, and an entry with nothing readable is left out.\n\nSearch is a level of its own, below read, so a client can be allowed to find entries by an attribute without being shown its value.",
        "https://www.openldap.org/doc/admin26/access-control.html",
        "OpenLDAP Admin Guide: access control",
    ),
    (
        "disclose",
        "Disclose",
        "The access level just above none. It lets nothing be read; it only lets the server admit that an entry exists.\n\nWithout it, a refused request is answered as if the entry were not there (noSuchObject), so nobody can map the tree by trying names and watching which ones come back with insufficient access. With it, the honest error is returned. Every higher level includes disclose.",
        "https://www.openldap.org/software/man.cgi?query=slapd.access",
        "slapd.access(5): access levels",
    ),
    (
        "level",
        "Access level",
        "How much one identity may do with one entry or attribute, as the by clause of an access rule grants it. From least to most, each including those before it: none, disclose, auth, compare, search, read, write, manage.\n\nnone hides even that the entry exists; disclose admits it exists; auth lets a password be checked in a bind; compare answers yes or no to a value; search lets the attribute be used in a filter; read shows the values; write changes them; manage also allows what normal checks forbid, such as operational attributes.\n\nA level is not stored on the user: slapd works it out on every request, for each entry and attribute, and compares it with what the operation needs - read for a value returned, write for a change, auth for a bind.",
        "https://www.openldap.org/software/man.cgi?query=slapd.access",
        "slapd.access(5): access levels",
    ),
    (
        "access",
        "Access rules",
        "The rules that decide what each identity may do with each entry and attribute - access control lists. In OpenLDAP they are the olcAccess values of each database in cn=config, plus the frontend's as defaults for every database.\n\nLDAP has no standard for them: OpenLDAP, Active Directory and 389-ds each write their own, so rules do not move from one product to another.",
        "https://www.openldap.org/doc/admin26/access-control.html",
        "OpenLDAP Admin Guide: access control",
    ),
    (
        "sasl",
        "SASL",
        "Simple Authentication and Security Layer: one framework for plugging in ways to log in, shared by LDAP, IMAP, SMTP and XMPP. The protocol only says 'mechanism X, here is its data'; each mechanism - EXTERNAL, SCRAM, GSSAPI, PLAIN - defines the rest, and may take several round trips. Some can also add a security layer that signs or encrypts the connection.\n\nOpenLDAP hands SASL to the Cyrus SASL library: the mechanisms in supportedSASLMechanisms are the ones that library has plugins for.",
        "https://www.rfc-editor.org/rfc/rfc4422",
        "RFC 4422: SASL",
    ),
    (
        "authzregexp",
        "olcAuthzRegexp",
        "A cn=config setting that turns the name a SASL bind produces into a dn in the tree. SASL gives slapd names such as uid=jdoe,cn=scram,cn=auth or gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth, which belong to no real entry.\n\nEach olcAuthzRegexp value is a regular expression and a replacement, tried in order, first match wins: uid=([^,]*),cn=scram,cn=auth becomes uid=$1,ou=people,dc=example,dc=local. The replacement may also be an LDAP URL, a search whose one result is the entry.\n\nThis server has none: root's peercred name is used as it is, as the olcRootDN.",
        "https://www.openldap.org/doc/admin26/sasl.html#Mapping%20Authentication%20Identities",
        "OpenLDAP Admin Guide: mapping authentication identities",
    ),
    (
        "olcaccess",
        "olcAccess",
        "A multi-valued attribute on a database's entry in cn=config, one value per access rule:\n\n{n}to <what> by <who> <level> [control] by …\n\nThe {n} prefix fixes the order, which matters because the first matching rule wins. A change made with ldapmodify takes effect at once, for every connection, without a restart.",
        "https://www.openldap.org/software/man.cgi?query=slapd.access",
        "slapd.access(5): the olcAccess syntax",
    ),
    (
        "rootdn",
        "olcRootDN",
        "The database's root dn: one identity that passes every access rule of that database and every size and time limit.\n\nWith olcRootPW it is a password account, the classic cn=Manager. Without one, as here, it can only be reached by a SASL identity that equals it - root over the local socket. It is meant for administration and recovery, so a mistake in olcAccess can always be undone.",
        "https://www.openldap.org/software/man.cgi?query=slapd-config",
        "slapd-config(5): olcRootDN",
    ),
    (
        "ppolicy",
        "ppolicy",
        "The password policy overlay (slapo-ppolicy). A policy is an entry of class pwdPolicy, with settings such as pwdMaxFailure and pwdLockout (lock after n wrong passwords), pwdMaxAge (expiry), pwdInHistory (no reuse), pwdMinLength, and pwdMustChange (change after an admin reset).\n\nIt keeps each user's state in operational attributes on their entry: pwdFailureTime, pwdAccountLockedTime, pwdChangedTime. It is not configured on this server.",
        "https://www.openldap.org/software/man.cgi?query=slapo-ppolicy",
        "slapo-ppolicy(5)",
    ),
    (
        "ppcontrol",
        "Password policy control",
        "The LDAP control 1.3.6.1.4.1.42.2.27.8.5.1, which carries ppolicy's answers. A client attaches it to a bind; the reply then says why a bind failed - account locked, password expired, must change - or warns before it does: expires in n seconds, n grace logins left.\n\nWithout the control, a locked account looks like any wrong password. This server lists it in supportedControl, but with no policy configured it has nothing to say.",
        "https://datatracker.ietf.org/doc/html/draft-behera-ldap-password-policy-11",
        "draft-behera-ldap-password-policy: the control and its answers",
    ),
];

/// A word in running text that opens its term's modal. A term with a
/// technical detail section (see `detail`) gets a full-window modal, its
/// text flowing in columns so it never scrolls.
///
/// A term with places (see `places`) gets the full-window modal as well,
/// with a "Where to find it" table under the text. `trigger` replaces the
/// link text with any element, as the diagram does over its drawing.
#[component]
pub(super) fn Term(
    term: &'static str,
    label: &'static str,
    #[props(default)] trigger: Option<Element>,
) -> Element {
    let Some((_, title, body, href, link)) = TERMS.iter().find(|t| t.0 == term) else {
        return rsx! { "{label}" };
    };
    let source = rsx! {
        p { class: INFO_PARA_CLASS,
            a {
                class: "link link-primary",
                href: *href,
                target: "_blank",
                rel: "noopener noreferrer",
                "{link}"
            }
        }
    };
    let extra = detail(term);
    let trigger_title = trigger.as_ref().map(|_| format!("What {title} is"));
    match (extra, places(term).is_empty()) {
        (None, true) => rsx! {
            InfoButton { title: title.to_string(), body: body.to_string(), label: label.to_string(), trigger, trigger_title, {source} }
        },
        (extra, _) => rsx! {
            InfoButton { title: title.to_string(), label: label.to_string(), wide: true, trigger, trigger_title,
                div { class: "gap-x-8 lg:columns-3 [&_h4]:break-after-avoid [&_pre]:break-inside-avoid [&_p]:break-inside-avoid",
                    for (i , para) in body.split("\n\n").enumerate() {
                        p { key: "{i}", class: if i == 0 { "text-sm leading-relaxed text-base-content/80" } else { INFO_PARA_CLASS }, "{para}" }
                    }
                    {extra}
                    {source}
                }
                WhereToFind { topic: term }
            }
        },
    }
}

/// The technical section some terms carry beyond their plain description.
fn detail(term: &str) -> Option<Element> {
    match term {
        "bind" => Some(rsx! { BindDetail {} }),
        "dse" => Some(rsx! { DseDetail {} }),
        "scram" => Some(rsx! { ScramDetail {} }),
        "olcaccess" => Some(rsx! { OlcAccessDetail {} }),
        _ => None,
    }
}

const ACCESS_WHAT: &str = "to *                           every entry and attribute
to dn.base=\"ou=people,...\"     that one entry
to dn.one=\"ou=people,...\"      its direct children
to dn.subtree=\"ou=people,...\"  it and everything below
to dn.children=\"ou=people,...\" everything below, not it
to filter=(objectClass=posixAccount)
to attrs=userPassword,mail     those attributes
to attrs=@inetOrgPerson        every attribute of a class
to attrs=member val.dn=\"...\"   one value only";

const ACCESS_WHO: &str = "by *                           everyone
by anonymous                   not logged in
by users                       any logged-in identity
by self                        the entry's own identity
by dn.exact=\"cn=admin,...\"     one identity
by dn.subtree=\"ou=services,...\" all identities below
by group=\"cn=admins,...\"       members of a groupOfNames
by dnattr=owner                those the entry's owner names
by peername.ip=127.0.0.1       by the client's address
by ssf=128                     only over strong TLS";

/// A worked change: an address book for logged-in users, inserted as {2}.
const ACCESS_ADD: &str = "dn: olcDatabase={1}mdb,cn=config
changetype: modify
add: olcAccess
olcAccess: {2}to attrs=entry,objectClass,cn,sn,mail
  by users read by * none";

/// Reading the live rules: root over the socket is the only identity that
/// may read cn=config.
const ACCESS_READ: &str = "$ sudo ldapsearch -Y EXTERNAL -H ldapi:/// -LLL \\
    -b cn=config '(olcAccess=*)' olcAccess";

const ACCESS_TEST: &str = "$ sudo slapacl -F /etc/openldap/slapd.d \\
    -D uid=jdoe,ou=people,dc=example,dc=local \\
    -b uid=jdoe,ou=people,dc=example,dc=local \\
    userPassword/write
write access to userPassword: ALLOWED";

/// olcAccess beyond its syntax: where rules live, what they can name, how a
/// change is made and tested - on this server, where openldap.nix rebuilds
/// cn=config at every start.
#[component]
fn OlcAccessDetail() -> Element {
    rsx! {
        h4 { class: "mt-3 text-sm font-semibold", "Where the rules live" }
        p { class: INFO_PARA_CLASS,
            "Each database has its own list. Here olcDatabase={{0}}config has one rule - root manages, nobody else sees anything - and olcDatabase={{1}}mdb, the data tree, has the three listed in the Authorisation modal, under On NixOS. Rules on olcDatabase={{-1}}frontend would be appended to every database's; this server has none."
        }
        p { class: INFO_PARA_CLASS,
            "A database with no olcAccess at all is not closed but open: the built-in default lets anyone read everything, and only olcRootDN write. So the first rule written is the one that starts restricting."
        }
        h4 { class: "mt-4 text-sm font-semibold", "Finding them" }
        p { class: INFO_PARA_CLASS,
            span { class: "font-medium", "Where they are set: " }
            "/etc/nixos/openldap.nix, in the olcAccess lists of olcDatabase={{0}}config and olcDatabase={{1}}mdb, each rule with a comment. That file is the one that counts."
        }
        p { class: INFO_PARA_CLASS,
            span { class: "font-medium", "What the running server has: " }
            "only root over the local socket may read cn=config, so:"
        }
        pre { class: PRE_CLASS, "{ACCESS_READ}" }
        p { class: INFO_PARA_CLASS,
            "It lists every database that has rules, each value with its {{n}}."
        }
        p { class: INFO_PARA_CLASS,
            span { class: "font-medium", "On disk: " }
            "/etc/openldap/slapd.d/cn=config/olcDatabase={{1}}mdb.ldif and olcDatabase={{0}}config.ldif, which slapd reads at start (-F /etc/openldap/slapd.d). Generated, and guarded by a checksum in each file - never edit them by hand."
        }
        p { class: INFO_PARA_CLASS,
            span { class: "font-medium", "In this app: " }
            "the Authorisation modal, under On NixOS, as a table copied from openldap.nix - not read live, because the app connects anonymously and cannot read cn=config."
        }
        h4 { class: "mt-4 text-sm font-semibold", "What a rule can apply to" }
        pre { class: PRE_CLASS, "{ACCESS_WHAT}" }
        p { class: INFO_PARA_CLASS,
            "Two pseudo-attributes matter more than any real one. entry is the entry itself: a search returns an entry only with read on its entry, whatever the rules say about its attributes, and needs search on the entry of the search base to start at all. children is the right to add or delete below an entry: an add needs write (or just add, =a) on the parent's children and on the new entry's entry."
        }
        h4 { class: "mt-4 text-sm font-semibold", "Who a by can name" }
        pre { class: PRE_CLASS, "{ACCESS_WHO}" }
        p { class: INFO_PARA_CLASS,
            "Levels can also be given as exact privileges: =rsc grants read, search and compare and nothing else, +w adds write to what earlier clauses gave, -w takes it away."
        }
        h4 { class: "mt-4 text-sm font-semibold", "A change, worked through" }
        p { class: INFO_PARA_CLASS,
            "To let logged-in users look each other up, as an address book, insert a rule as {{2}}; the old {{2}} becomes {{3}}:"
        }
        pre { class: PRE_CLASS, "{ACCESS_ADD}" }
        p { class: INFO_PARA_CLASS,
            "entry is in the list so the entries can be found at all, objectClass so a filter such as (objectClass=person) can match. The second line starts with two spaces: one marks the continuation, the other is the space between the words. Passwords stay safe because rule {{1}} comes first."
        }
        p { class: INFO_PARA_CLASS,
            "On a usual server that LDIF goes in with ldapmodify -Y EXTERNAL -H ldapi:/// as root, and applies at once. Not here: NixOS deletes /etc/openldap/slapd.d at every start, rebuilds it from openldap.nix and makes it read-only, so a rule changed over LDAP would be gone at the next restart or rebuild. That is because services.openldap.mutableConfig is off. Here the rule is one more string in the olcAccess list in openldap.nix, applied with nixos-rebuild switch."
        }
        h4 { class: "mt-4 text-sm font-semibold", "Testing a rule" }
        p { class: INFO_PARA_CLASS,
            "slapacl asks the rules a question without any client connecting - who, which entry, which attribute and level:"
        }
        pre { class: PRE_CLASS, "{ACCESS_TEST}" }
        p { class: INFO_PARA_CLASS,
            "For live traffic, olcLogLevel acl logs every decision: which rule matched, which by, and the level that came out. It is loud, so only while looking; this server logs stats."
        }
    }
}

/// The four SCRAM messages as two LDAP bind round trips (RFC 5802 §5,
/// RFC 4513 §5.2.1). Placeholders, not captured values.
const SCRAM_FLOW: &str = "1 client  BindRequest, mechanism SCRAM-SHA-256
            n,,n=jdoe,r=<client nonce>
2 server  saslBindInProgress (14)
            r=<client nonce><server nonce>,s=<salt>,i=4096
3 client  BindRequest, same mechanism
            c=biws,r=<both nonces>,p=<client proof>
4 server  success (0)
            v=<server signature>";

/// SCRAM as a handshake: the messages, what each side proves, and how it
/// differs from the TLS handshake.
#[component]
fn ScramDetail() -> Element {
    rsx! {
        h4 { class: "mt-3 text-sm font-semibold", "A handshake" }
        p { class: INFO_PARA_CLASS,
            "SCRAM is a challenge-response handshake: a fixed exchange of four messages in which both sides prove something before the bind succeeds. In LDAP they travel as two bind round trips - the server answers the first with saslBindInProgress, meaning send the next step:"
        }
        pre { class: PRE_CLASS, "{SCRAM_FLOW}" }
        p { class: INFO_PARA_CLASS,
            "n is the user, r the nonces - random values, fresh for every bind, so a recorded handshake cannot be replayed - s the salt and i the iteration count of that user's stored secret. c=biws is \"n,,\" in base64: no channel binding. p is the client's proof, v the server's."
        }
        h4 { class: "mt-4 text-sm font-semibold", "What each side proves" }
        p { class: INFO_PARA_CLASS,
            "The server stores, for each user, not the password but two keys derived from it with the salt and iterations: StoredKey and ServerKey. The client derives the same keys from the password it was given and signs everything said so far - both nonces included - with them. The server checks the client's proof against StoredKey; the client checks the server's signature, which only a holder of ServerKey can make. So the client learns it reached the real server, not one that just accepts any login."
        }
        h4 { class: "mt-4 text-sm font-semibold", "Not like the TLS handshake" }
        p { class: INFO_PARA_CLASS,
            "TLS's handshake agrees on keys and then encrypts everything after it. SCRAM only settles who you are: the connection afterwards is exactly as encrypted, or not, as before, so it still belongs on TLS. Without TLS an eavesdropper sees no password, but does see the salt, nonces and proofs - enough to try guesses offline - and everything read after the bind."
        }
        p { class: INFO_PARA_CLASS,
            "The -PLUS variants (SCRAM-SHA-256-PLUS) close the remaining gap with channel binding: c= then carries a value taken from the TLS session itself, so a man in the middle running two TLS connections cannot pass the handshake through. This server offers no -PLUS mechanism."
        }
    }
}

/// This server's root DSE, read anonymously and shortened (the full answer
/// has 14 controls and 12 SASL mechanisms). Checked against the server on
/// 2026-12-12; re-read it if the server's modules or TLS change.
const DSE_EXAMPLE: &str = "$ ldapsearch -x -LLL -H ldap://127.0.0.1 -s base -b \"\" +
dn:                                           <- the empty name
namingContexts: dc=example,dc=local           <- the one tree held
supportedLDAPVersion: 3
supportedExtension: 1.3.6.1.4.1.1466.20037    <- StartTLS
supportedExtension: 1.3.6.1.4.1.4203.1.11.3   <- Who am I
supportedControl: 1.2.840.113556.1.4.319      <- paged results
supportedSASLMechanisms: SCRAM-SHA-256
supportedSASLMechanisms: GSSAPI
subschemaSubentry: cn=Subschema               <- where the schema is
configContext: cn=config                      <- where the configuration is";

/// The DSE term's example: what reading the root DSE looks like here.
#[component]
fn DseDetail() -> Element {
    rsx! {
        h4 { class: "mt-3 text-sm font-semibold", "An example: this server's root DSE" }
        p { class: INFO_PARA_CLASS,
            "Read anonymously with a base search (-s base) on the empty name (-b \"\"). The + asks for the operational attributes, where everything useful is; without it the answer is only the dn and objectClass: top, OpenLDAProotDSE. Shortened, with notes after the arrows:"
        }
        pre { class: PRE_CLASS, "{DSE_EXAMPLE}" }
        p { class: INFO_PARA_CLASS,
            "The OIDs are what the OID tile on the Text format page names. This app reads the same entry for its status light and its OID lists."
        }
    }
}

const BIND_ASN1: &str = "BindRequest ::= [APPLICATION 0] SEQUENCE {
    version         INTEGER (1 .. 127),   -- 3
    name            LDAPDN,               -- empty: anonymous, SASL
    authentication  AuthenticationChoice }

AuthenticationChoice ::= CHOICE {
    simple  [0] OCTET STRING,             -- the password as it is
    sasl    [3] SaslCredentials }

SaslCredentials ::= SEQUENCE {
    mechanism    LDAPString,              -- EXTERNAL, GSSAPI, ...
    credentials  OCTET STRING OPTIONAL }

BindResponse ::= [APPLICATION 1] SEQUENCE {
    COMPONENTS OF LDAPResult,             -- code, matchedDN, message
    serverSaslCreds  [7] OCTET STRING OPTIONAL }";

const BIND_RESULTS: &str = " 0  success
 7  authMethodNotSupported   SASL mechanism unknown here
13  confidentialityRequired  simple bind without TLS, when
                             olcSecurity demands it
14  saslBindInProgress       SASL: send the next step
48  inappropriateAuthentication
                             anonymous bind, when disallowed
49  invalidCredentials       wrong password - or no such dn
53  unwillingToPerform       dn with an empty password";

const BIND_SEE: &str = "$ ldapwhoami -x -ZZ -H ldap://localhost \\
    -D uid=jdoe,ou=people,dc=example,dc=local -W
dn:uid=jdoe,ou=people,dc=example,dc=local

# as root, over the socket
$ ldapwhoami -Y EXTERNAL -H ldapi:///
dn:gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth

# slapd's log, at olcLogLevel stats
conn=1001 op=0 BIND dn=\"uid=jdoe,...\" method=128
conn=1001 op=0 RESULT tag=97 err=0 text=";

/// The bind on the wire and inside slapd.
#[component]
fn BindDetail() -> Element {
    rsx! {
        h4 { class: "mt-4 text-sm font-semibold", "On the wire" }
        p { class: INFO_PARA_CLASS,
            "A bind is one LDAPMessage like any other: a message ID chosen by the client, then the request, encoded in ASN.1 BER. Its shape, from RFC 4511:"
        }
        pre { class: PRE_CLASS, "{BIND_ASN1}" }
        p { class: INFO_PARA_CLASS,
            "A simple bind is one round trip. A SASL bind may take several: the server answers saslBindInProgress with its challenge in serverSaslCreds, and the client sends another BindRequest with the same mechanism and its answer, until success or failure. EXTERNAL needs one round, SCRAM two."
        }
        h4 { class: "mt-4 text-sm font-semibold", "The rules around it" }
        p { class: INFO_PARA_CLASS,
            "Before a bind is processed, every operation still running on the connection is finished or abandoned, and while a SASL bind is in progress the client may send nothing else. A failed bind leaves the connection anonymous - not as it was before."
        }
        p { class: INFO_PARA_CLASS,
            "LDAPv3 needs no bind at all: a client may start with a search and is anonymous. This app does exactly that."
        }
        h4 { class: "mt-4 text-sm font-semibold", "How slapd checks a simple bind" }
        p { class: INFO_PARA_CLASS,
            "A dn with an empty password is an unauthenticated bind, refused unless olcAllows has bind_anon_dn. A dn equal to olcRootDN is checked against olcRootPW, without looking for an entry. Otherwise slapd finds the entry in the database, needs auth access to its userPassword - rule {{1}}, by anonymous auth - hashes the password it was sent with the stored scheme, salt and settings ({{ARGON2}}), and compares."
        }
        p { class: INFO_PARA_CLASS,
            "An unknown dn and a wrong password give the same answer, invalidCredentials, so a bind cannot be used to find out which accounts exist. With olcSecurity simple_bind=128, a simple bind over an unencrypted connection is refused before the password is looked at."
        }
        h4 { class: "mt-4 text-sm font-semibold", "Result codes" }
        pre { class: PRE_CLASS, "{BIND_RESULTS}" }
        h4 { class: "mt-4 text-sm font-semibold", "Seeing it" }
        p { class: INFO_PARA_CLASS,
            "ldapwhoami binds, then asks the Who am I? extended operation (RFC 4532) which identity the connection has. In the log, method=128 is a simple bind (163 a SASL one) and tag=97 the BindResponse."
        }
        pre { class: PRE_CLASS, "{BIND_SEE}" }
    }
}

/// One status check's detail by name, from the live /api/status.
pub(super) fn check_detail(s: &Option<Result<Status, String>>, name: &str) -> Option<String> {
    match s {
        Some(Ok(s)) => s
            .checks
            .iter()
            .find(|c| c.name.as_deref() == Some(name))
            .and_then(|c| c.detail.clone()),
        _ => None,
    }
}

/// How connections between this app and the directory are encrypted: what
/// the server offers and how the app is set to connect, both read live.
#[component]
fn EncryptionTile() -> Element {
    let status = use_resource(api::status);
    let health = use_resource(api::health);
    let s = status.read().clone();
    let h: Option<Health> = match &*health.read() {
        Some(Ok(h)) => Some(h.clone()),
        _ => None,
    };
    let unreadable = match (&s, &*health.read()) {
        (Some(Err(e)), _) | (_, Some(Err(e))) => Some(e.clone()),
        _ => None,
    };
    let starttls = check_detail(&s, "StartTLS");
    let ldaps = check_detail(&s, "LDAPS (port 636)");
    let offers_starttls = starttls.as_deref().map(|d| d.starts_with("offered"));
    let mode = h.as_ref().and_then(|h| h.connection.clone());
    let verify = h.as_ref().and_then(|h| h.tls_verify);
    let mode_text = match mode.as_deref() {
        Some("ldaps") => "LDAPS: TLS from the first byte",
        Some("starttls") => "StartTLS: upgraded to TLS before anything else is sent",
        Some("ldapi") => "the local socket: nothing crosses a network",
        Some("plain") => "unencrypted",
        _ => "…",
    };
    // The tile's own line: the state right now, in one sentence.
    let summary = match (mode.as_deref(), offers_starttls) {
        (Some("plain"), Some(false)) => {
            "Unencrypted right now: the server offers no TLS, and the app connects in plain text."
        }
        (Some("plain"), Some(true)) => {
            "The server offers StartTLS, but the app still connects in plain text."
        }
        (Some("starttls" | "ldaps"), _) => "The app's connection to the directory is encrypted.",
        (Some("ldapi"), _) => {
            "The app reaches the directory over the local socket, which never crosses a network."
        }
        _ => "Whether the connection between the app and the directory is encrypted.",
    };

    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    h2 { class: "card-title", "Encryption" }
                    InfoButton { title: "Encryption", wide: true,
                        if let Some(e) = unreadable {
                            p { class: "mb-2 text-sm text-error", "The live state below could not be read: {e}" }
                        }
                        div { class: "grid gap-x-8 lg:grid-cols-3",
                            div {
                                h4 { class: "text-sm font-semibold", "Two ways to encrypt" }
                                p { class: INFO_PARA_CLASS,
                                    "Without TLS everything between client and server crosses the network as plain text: the entries, the searches, and the password of every bind. Anyone who can see the traffic can read them."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "StartTLS" }
                                    " starts as a plain connection on port 389, then asks the server to switch to TLS with an extended operation (OID 1.3.6.1.4.1.1466.20037). Everything after the switch is encrypted. The server lists it in supportedExtension once it has a certificate."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "LDAPS" }
                                    " is TLS from the first byte on its own port, 636, with ldaps:// URLs. Not in the LDAP standard, but supported nearly everywhere."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Either way the client checks the server's certificate: it must be signed by a CA the client trusts and name the host it connected to. Skipping that check still encrypts, but no longer proves who is on the other end."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4513#section-3",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4513 §3: how StartTLS upgrades an LDAP connection to TLS"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "The server, right now" }
                                table { class: "table table-sm mt-2 text-sm",
                                    tbody {
                                        tr {
                                            td { class: "align-top font-medium whitespace-nowrap", "StartTLS" }
                                            td { class: "align-top text-base-content/80", {starttls.unwrap_or_else(|| "…".into())} }
                                        }
                                        tr {
                                            td { class: "align-top font-medium whitespace-nowrap", "LDAPS" }
                                            td { class: "align-top text-base-content/80", {ldaps.unwrap_or_else(|| "…".into())} }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Both need a certificate on the server. In cn=config it is three attributes on cn=config itself - on this server:"
                                }
                                pre { class: PRE_CLASS, "{SERVER_CONFIG}" }
                                p { class: INFO_PARA_CLASS,
                                    "With those set, StartTLS appears on port 389 by itself. LDAPS also needs ldaps:/// in the addresses slapd listens on. The status light reports both, so the change shows in this app as soon as the server makes it."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Here the certificate is not self-signed: a small certificate authority on this machine (/var/lib/local-ca) signs it, and the same CA signs GLPI's. A client then trusts one file, ca.pem, and the server certificate can be renewed without touching any client. On NixOS it is all declared in openldap.nix and local-ca.nix and re-issued automatically before it expires. TLS is offered, not required, so a client that connects in plain text still can - until the server is given olcSecurity: tls=1."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.openldap.org/doc/admin26/tls.html",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "OpenLDAP Admin Guide: giving the server a certificate for TLS"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "How this app connects" }
                                p { class: INFO_PARA_CLASS,
                                    "Right now: "
                                    span { class: "font-medium", "{mode_text}" }
                                    if mode.as_deref().is_some_and(|m| m != "plain") {
                                        if verify == Some(false) { ", accepting any certificate." } else { ", checking the certificate." }
                                    } else { "." }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The backend can use either kind of TLS. It is set in the backend's environment, ~/.config/ldap/env:"
                                }
                                pre { class: PRE_CLASS, "{APP_SETTINGS}" }
                                p { class: INFO_PARA_CLASS,
                                    "With StartTLS set and a server that cannot do it, the app fails with the server's reason rather than quietly falling back to plain text. The health check, the schema reads and the status light all connect the same way."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The certificate must chain to a CA the app trusts: the system's, plus the ones in LDAP_APP_CA_FILE - here /var/lib/local-ca/ca.pem. A CA file and LDAP_APP_TLS_NO_VERIFY=1 contradict each other, and the app refuses to start with both."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "The status light watches this: an unencrypted connection turns it red, and encryption without a certificate check turns it yellow. The local socket (ldapi://) counts as safe, since it never leaves the machine."
                                }
                            }
                        }
                    }
                }
                p { class: "text-sm text-base-content/80", "{summary}" }
            }
        }
    }
}

/// How clients prove who they are to the directory: the kinds of bind, which
/// accounts this server has, and what the server offers right now.
#[component]
fn AuthenticationTile() -> Element {
    let status = use_resource(api::status);
    let s = status.read().clone();
    let unreadable = match &s {
        Some(Err(e)) => Some(e.clone()),
        _ => None,
    };
    let whoami = check_detail(&s, "Who am I");
    let sasl = check_detail(&s, "SASL mechanisms");
    let anonymous = whoami.as_deref().map(|w| w.contains("anonymous"));
    let summary = match anonymous {
        Some(true) => "The app reads the directory anonymously; people and services log in with a password, stored as an Argon2 hash.",
        Some(false) => "The app logs in to the directory with an identity of its own; people and services log in with a password, stored as an Argon2 hash.",
        None => "How people, services and this app prove who they are to the directory.",
    };

    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    h2 { class: "card-title", "Authentication" }
                    InfoButton { title: "Authentication", wide: true,
                        if let Some(e) = unreadable {
                            p { class: "mb-2 text-sm text-error", "The live state below could not be read: {e}" }
                        }
                        div { class: "grid gap-x-8 lg:grid-cols-4",
                            div {
                                h4 { class: "text-sm font-semibold", "Ways to bind" }
                                p { class: INFO_PARA_CLASS,
                                    "In LDAP, logging in is a " Term { term: "bind", label: "bind" } ": the client says who it is, and every later request on that connection runs as that identity, with the rights the access rules give it."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "Anonymous" }
                                    " - no name, no password. The server decides what an anonymous client may see; here that is the root " Term { term: "dse", label: "DSE" } " and the schema, not the tree."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "Simple bind" }
                                    " - a dn and its password. The password crosses the connection as it is, so it belongs only on an encrypted one. A dn with an empty password is an unauthenticated bind, which OpenLDAP refuses unless told otherwise, because careless clients turn a forgotten password into an anonymous login."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "SASL" }
                                    " - a named mechanism instead of a bare password. EXTERNAL takes the identity from outside LDAP: the operating system user on the " Term { term: "socket", label: "local socket" } ", or a client certificate on TLS. " Term { term: "scram", label: "SCRAM" } " proves the password without sending it; " Term { term: "gssapi", label: "GSSAPI" } " uses a Kerberos ticket for single sign-on."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Passwords are stored in userPassword as a hash, never as text: here " Term { term: "argon2", label: "Argon2" } " (olcPasswordHash {{ARGON2}}), which is slow on purpose so a stolen hash is expensive to guess."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.rfc-editor.org/rfc/rfc4513#section-5",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "RFC 4513 §5: anonymous, unauthenticated, simple and SASL binds"
                                    }
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "From login to rights" }
                                p { class: INFO_PARA_CLASS,
                                    "A login decides who you are, not what you may do: the " Term { term: "access", label: "access rules" } " decide that, freshly on every request. So a change to the rules reaches clients already logged in at their next request, without a new login."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "1. The bind sets who you are. " }
                                    "A new connection is anonymous. A bind proves an identity, and the connection keeps it as a dn until it binds again or closes. A simple bind gives the dn that was typed, once the password matches its userPassword hash. A " Term { term: "sasl", label: "SASL" } " bind gives a name the server builds, which " Term { term: "authzregexp", label: "olcAuthzRegexp" } " can map to an entry: root on the " Term { term: "socket", label: "local socket" } " becomes gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth, from its uid and gid."
                                }
                                p { class: INFO_PARA_CLASS,
                                    span { class: "font-medium text-red-orange", "2. The access rules decide what it may do. " }
                                    "Each request is checked against the database's " Term { term: "olcaccess", label: "olcAccess" } " rules, entry by entry and attribute by attribute - how, step by step, and this server's rules, are in the Authorisation tile. The database's " Term { term: "rootdn", label: "olcRootDN" } " skips the rules altogether."
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "On NixOS" }
                                table { class: "table table-sm mt-2 text-sm",
                                    tbody {
                                        tr {
                                            td { class: "align-top font-medium whitespace-nowrap", "This app" }
                                            td { class: "align-top text-base-content/80", {whoami.unwrap_or_else(|| "…".into())} }
                                        }
                                        tr {
                                            td { class: "align-top font-medium whitespace-nowrap", "SASL offered" }
                                            td { class: "align-top break-words text-base-content/80", {sasl.unwrap_or_else(|| "…".into())} }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Offered is not the same as usable: the list is what the SASL library on the server can do. A mechanism works only once it has accounts behind it - SCRAM a password database, GSSAPI a Kerberos realm. EXTERNAL is missing from it because it is offered only where an outside identity exists, on the " Term { term: "socket", label: "local socket" } " or with a client certificate."
                                }
                                p { class: INFO_PARA_CLASS, "Who can bind, as openldap.nix sets it up:" }
                                table { class: "table table-sm mt-1 text-sm",
                                    tbody {
                                        for (who , how) in BIND_ACCOUNTS {
                                            tr { key: "{who}",
                                                td { class: "align-top font-medium", "{who}" }
                                                td { class: "align-top text-base-content/80", "{how}" }
                                            }
                                        }
                                    }
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Nobody can read a password hash: the access rules let anonymous use userPassword only to check a bind, and its owner only to change it."
                                }
                            }
                            div {
                                h4 { class: "text-sm font-semibold", "What can be tightened" }
                                p { class: INFO_PARA_CLASS,
                                    "Today the server is reachable only from this machine, so these are off. Before it listens on the network, three lines on cn=config close the obvious gaps:"
                                }
                                pre { class: PRE_CLASS, "{TIGHTEN}" }
                                p { class: INFO_PARA_CLASS,
                                    "The first is the one that matters most: with it a password can never cross in plain text, whatever the client does. The other two end anonymous reading - this app's status light would then need an account of its own."
                                }
                                p { class: INFO_PARA_CLASS,
                                    "Beyond that: the " Term { term: "ppolicy", label: "ppolicy" } " overlay locks an account after repeated wrong passwords, expires passwords and keeps a history of old ones (its answers travel in the " Term { term: "ppcontrol", label: "Password policy control" } "); client certificates log machines in with SASL EXTERNAL over TLS, signed by the same local CA; and a Kerberos realm brings GSSAPI single sign-on."
                                }
                                p { class: INFO_PARA_CLASS,
                                    a {
                                        class: "link link-primary",
                                        href: "https://www.openldap.org/doc/admin26/security.html",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "OpenLDAP Admin Guide: security considerations"
                                    }
                                }
                            }
                        }
                    }
                    AuthenticationDiagram {}
                }
                p { class: "text-sm text-base-content/80", "{summary}" }
            }
        }
    }
}
