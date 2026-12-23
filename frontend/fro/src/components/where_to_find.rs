//! "Where to find it": for a term's modal, where the thing lives - file,
//! directory, command, service - on each kind of system the app is meant
//! for. NixOS paths were checked on this machine (2026-12-12); the Debian/
//! Ubuntu and RHEL/Fedora ones are those distributions' package defaults,
//! not checked here. OpenLDAP has no official Windows build, so the Windows
//! column gives the Active Directory counterpart.
use super::info::{InfoModal, NOTE_CLASS};
use dioxus::prelude::*;

/// Phrases in a table cell that open their own modal, wherever they occur:
/// (the phrase, the modal's title, its text - paragraphs split on a blank
/// line).
const CELL_TERMS: &[(&str, &str, &str)] = &[
    (
        "on PATH through environment.systemPackages",
        "On PATH through environment.systemPackages",
        "environment.systemPackages is the NixOS option that lists the packages installed for every user, set in configuration.nix: environment.systemPackages = [ pkgs.openldap ]; then sudo nixos-rebuild switch. The package itself lands in the read-only /nix/store, under a path such as /nix/store/<hash>-openldap-2.6.13; nothing is copied to /usr/bin, which on NixOS holds only env.\n\nWhat the option does is link every listed package's bin/ into /run/current-system/sw/bin, and that directory is on every user's PATH. So ldapsearch runs by name, and which ldapsearch shows /run/current-system/sw/bin/ldapsearch, a link into the store.\n\nThe same tools can come from elsewhere: users.users.<name>.packages or home-manager's home.packages for one user only, or nix shell nixpkgs#openldap for a single shell. On another distribution the package manager puts them in /usr/bin directly.",
    ),
    (
        "Local Security Authority",
        "Local Security Authority (LSA)",
        "The Windows subsystem that decides who is logging on, running as the process lsass.exe. It takes the credentials the sign-in screen collected, hands them to an authentication package - Kerberos for a domain account, NTLM (MSV1_0) for a local one or as fallback, Negotiate to choose between them - and on success builds the access token every process of the session carries: the user's SID and group SIDs.\n\nIt also enforces the local security policy (who may log on locally, over the network, as a service), keeps cached domain logons so a laptop can sign in away from a domain controller, and holds machine secrets. In PAM terms it is the auth and account stacks in one. Its settings are in Local Security Policy (secpol.msc) or, in a domain, group policy, and under HKLM\\SYSTEM\\CurrentControlSet\\Control\\Lsa.",
    ),
    (
        "credential providers",
        "Credential providers",
        "The components that draw the Windows sign-in screen and collect what the user offers: a password, a PIN or Windows Hello face or fingerprint, a smart card. LogonUI loads each registered provider; every one adds its own tile or option. They replaced GINA, the single replaceable logon DLL of Windows XP and earlier.\n\nA provider only gathers credentials and passes them on - Winlogon hands them to the Local Security Authority, which does the checking. Third parties add their own, for multi-factor logins for instance. They are COM objects registered under HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Authentication\\Credential Providers. In PAM terms they are the conversation: the part that asks.",
    ),
];

/// A table cell's text, any phrase in CELL_TERMS a link to its modal.
#[component]
fn Cell(text: &'static str) -> Element {
    let mut open = use_signal(|| None::<usize>);
    let mut runs: Vec<(&str, Option<usize>)> = Vec::new();
    let mut rest = text;
    loop {
        let next = CELL_TERMS
            .iter()
            .enumerate()
            .filter_map(|(k, t)| rest.find(t.0).map(|at| (at, k)))
            .min();
        let Some((at, k)) = next else {
            runs.push((rest, None));
            break;
        };
        if at > 0 {
            runs.push((&rest[..at], None));
        }
        let len = CELL_TERMS[k].0.len();
        runs.push((&rest[at..at + len], Some(k)));
        rest = &rest[at + len..];
    }
    rsx! {
        for (i , (words , term)) in runs.into_iter().enumerate() {
            match term {
                Some(k) => rsx! {
                    button { key: "{i}", class: "link link-primary font-mono text-left",
                        aria_label: "What \"{words}\" is",
                        onclick: move |_| open.set(Some(k)),
                        "{words}"
                    }
                },
                None => rsx! { span { key: "{i}", "{words}" } },
            }
        }
        if let Some(k) = open() {
            InfoModal {
                title: CELL_TERMS[k].1.to_string(),
                body: CELL_TERMS[k].2.to_string(),
                onclose: move |_| open.set(None),
            }
        }
    }
}

/// One thing to find, on each system. An empty cell is left out as "-".
#[derive(PartialEq)]
pub struct Place {
    pub what: &'static str,
    pub nixos: &'static str,
    pub debian: &'static str,
    pub rhel: &'static str,
    pub windows: &'static str,
}

const fn p(
    what: &'static str,
    nixos: &'static str,
    debian: &'static str,
    rhel: &'static str,
    windows: &'static str,
) -> Place {
    Place {
        what,
        nixos,
        debian,
        rhel,
        windows,
    }
}

const LOG: Place = p(
    "Its log",
    "journalctl -u openldap",
    "journalctl -u slapd",
    "journalctl -u slapd",
    "Event Viewer: Applications and Services Logs > Directory Service",
);

const ACCESS: [Place; 3] = [
    p(
        "Where the rules are set",
        "configuration.nix, services.openldap.settings - here /etc/nixos/openldap.nix; slapd.d is rebuilt from it at every start",
        "/etc/ldap/slapd.d/cn=config/olcDatabase={1}mdb.ldif, changed with ldapmodify, never by hand",
        "/etc/openldap/slapd.d/cn=config/olcDatabase={2}mdb.ldif ({1} is the monitor database), changed with ldapmodify",
        "Not rules but permissions on each object (nTSecurityDescriptor): ADSI Edit > Properties > Security",
    ),
    p(
        "Read them live",
        "sudo ldapsearch -Y EXTERNAL -H ldapi:/// -b cn=config '(olcAccess=*)' olcAccess",
        "the same command",
        "the same command",
        "dsacls \"<dn>\"",
    ),
    p(
        "Test one",
        "sudo slapacl -F /etc/openldap/slapd.d -D <who> -b <entry> <attr>/<level>",
        "sudo slapacl -F /etc/ldap/slapd.d ...",
        "sudo slapacl -F /etc/openldap/slapd.d ...",
        "Advanced Security Settings > Effective Access",
    ),
];

const MAN: Place = p(
    "The manual page",
    "man <name>",
    "man <name>",
    "man <name>",
    "no manual pages: the online copy linked above",
);

/// MAN without "linked above": the Commands modals have no online link.
const COMMAND_MAN: Place = p(
    "The manual page",
    "man <name>",
    "man <name>",
    "man <name>",
    "no manual pages: the same pages are online at openldap.org/software/man.cgi",
);

const SASL_LIB: Place = p(
    "Mechanism plugins",
    "the cyrus-sasl package's lib/sasl2 in the Nix store",
    "/usr/lib/x86_64-linux-gnu/sasl2",
    "/usr/lib64/sasl2",
    "built into Active Directory",
);

/// Where to find the things a term is about; empty when it is pure concept.
pub fn places(key: &str) -> &'static [Place] {
    match key {
        "bind" => {
            const P: [Place; 2] = [
                p(
                    "Try one",
                    "ldapwhoami -x -D <dn> -W (-ZZ for StartTLS)",
                    "the same command (package ldap-utils)",
                    "the same command (package openldap-clients)",
                    "ldp.exe: Connection > Bind",
                ),
                LOG,
            ];
            &P
        }
        "dse" => {
            const P: [Place; 2] = [
                p(
                    "Read it",
                    "ldapsearch -x -H ldap://<host> -s base -b \"\" +",
                    "the same command",
                    "the same command",
                    "ldp.exe: Connection > Connect shows it",
                ),
                p(
                    "Stored in",
                    "no file: slapd builds it from its configuration",
                    "the same",
                    "the same",
                    "no file: each domain controller builds its own",
                ),
            ];
            &P
        }
        "socket" => {
            const P: [Place; 2] = [
                p(
                    "The socket file",
                    "/run/openldap/ldapi",
                    "/run/slapd/ldapi",
                    "/run/ldapi",
                    "none: Active Directory has no local socket; local tools use port 389 with the Windows login",
                ),
                p(
                    "Switched on by",
                    "ldapi:/// in services.openldap.urlList",
                    "SLAPD_SERVICES in /etc/default/slapd",
                    "SLAPD_URLS in /etc/sysconfig/slapd",
                    "-",
                ),
            ];
            &P
        }
        "scram" => {
            const P: [Place; 2] = [
                SASL_LIB,
                p(
                    "Its secrets",
                    "a sasldb file (/etc/sasldb2, made with saslpasswd2) or a password stored in clear",
                    "the same",
                    "the same",
                    "Active Directory offers no SCRAM",
                ),
            ];
            &P
        }
        "gssapi" => {
            const P: [Place; 3] = [
                p(
                    "Kerberos settings",
                    "/etc/krb5.conf, from security.krb5 in configuration.nix",
                    "/etc/krb5.conf",
                    "/etc/krb5.conf",
                    "none needed: a joined machine finds the domain controllers, which are the KDCs, through DNS",
                ),
                p(
                    "slapd's keytab",
                    "/etc/krb5.keytab, or the file KRB5_KTNAME names in systemd.services.openldap.environment",
                    "/etc/krb5.keytab, or KRB5_KTNAME in /etc/default/slapd",
                    "/etc/krb5.keytab, or KRB5_KTNAME in /etc/sysconfig/slapd",
                    "made on a domain controller with ktpass, for a service that is not Windows",
                ),
                p(
                    "Your tickets",
                    "klist; kept in /tmp/krb5cc_<uid>",
                    "klist; kept in /tmp/krb5cc_<uid>",
                    "klist; kept in the kernel keyring",
                    "klist in a command prompt; given at Windows login",
                ),
            ];
            &P
        }
        "argon2" => {
            const P: [Place; 3] = [
                p(
                    "The module",
                    "argon2.so in the openldap package's lib/modules",
                    "/usr/lib/ldap/argon2.so",
                    "/usr/lib64/openldap/argon2.so, if the package is built with it",
                    "Active Directory has no Argon2",
                ),
                p(
                    "Switched on by",
                    "olcModuleLoad and olcPasswordHash - here in /etc/nixos/openldap.nix",
                    "olcModuleLoad on cn=module{0},cn=config, olcPasswordHash on olcDatabase={-1}frontend",
                    "the same",
                    "-",
                ),
                p(
                    "The hashes",
                    "userPassword of each entry",
                    "the same",
                    "the same",
                    "unicodePwd, an NT hash that is never readable over LDAP",
                ),
            ];
            &P
        }
        "slapd" => {
            const P: [Place; 5] = [
                p(
                    "The program",
                    "the openldap package's libexec/slapd",
                    "/usr/sbin/slapd",
                    "/usr/sbin/slapd",
                    "Active Directory runs inside lsass.exe on each domain controller",
                ),
                p(
                    "The service",
                    "openldap.service",
                    "slapd.service",
                    "slapd.service",
                    "Active Directory Domain Services (NTDS)",
                ),
                p(
                    "Its configuration",
                    "/etc/openldap/slapd.d, rebuilt from configuration.nix at every start",
                    "/etc/ldap/slapd.d",
                    "/etc/openldap/slapd.d",
                    "the directory itself: CN=Configuration,DC=...",
                ),
                p(
                    "The data",
                    "olcDbDirectory - here /var/lib/openldap/data",
                    "/var/lib/ldap",
                    "/var/lib/ldap",
                    "C:\\Windows\\NTDS\\ntds.dit",
                ),
                LOG,
            ];
            &P
        }
        "access" | "olcaccess" => &ACCESS,
        "rootdn" => {
            const P: [Place; 1] = [p(
                "Where it is set",
                "olcRootDN on the database entry - here in /etc/nixos/openldap.nix",
                "olcRootDN in /etc/ldap/slapd.d/cn=config/olcDatabase={1}mdb.ldif; the installer sets cn=admin,<suffix>",
                "olcRootDN in /etc/openldap/slapd.d/cn=config/olcDatabase={2}mdb.ldif",
                "no such account: Domain Admins and Enterprise Admins have full control",
            )];
            &P
        }
        "authzregexp" => {
            const P: [Place; 1] = [p(
                "Where it is set",
                "olcAuthzRegexp in services.openldap.settings.attrs - here none",
                "/etc/ldap/slapd.d/cn=config.ldif",
                "/etc/openldap/slapd.d/cn=config.ldif",
                "not needed: Kerberos and Windows logins map to accounts directly",
            )];
            &P
        }
        "ppolicy" => {
            const P: [Place; 2] = [
                p(
                    "The overlay",
                    "built into slapd",
                    "/usr/lib/ldap/ppolicy.so, loaded with olcModuleLoad",
                    "/usr/lib64/openldap/ppolicy.so, loaded with olcModuleLoad",
                    "Group Policy: Default Domain Policy > Account Policies",
                ),
                p(
                    "The policy",
                    "an entry in the data tree, named by olcPPolicyDefault",
                    "the same",
                    "the same",
                    "per group: Password Settings Objects in CN=Password Settings Container,CN=System,DC=...",
                ),
            ];
            &P
        }
        "sasl" => {
            const P: [Place; 3] = [
                SASL_LIB,
                p(
                    "slapd's SASL settings",
                    "olcSasl* attributes on cn=config",
                    "olcSasl* on cn=config, and /etc/ldap/sasl2/slapd.conf",
                    "olcSasl* on cn=config, and /etc/sasl2/slapd.conf",
                    "built in",
                ),
                p(
                    "What is offered",
                    "supportedSASLMechanisms in the root DSE",
                    "the same",
                    "the same",
                    "the same attribute: GSSAPI, GSS-SPNEGO, EXTERNAL, DIGEST-MD5",
                ),
            ];
            &P
        }
        "schema" => {
            const P: [Place; 3] = [
                p(
                    "The file",
                    "<name>.ldif in the openldap package's etc/schema",
                    "/etc/ldap/schema/<name>.ldif",
                    "/etc/openldap/schema/<name>.ldif",
                    "no files: the schema lives in the directory, CN=Schema,CN=Configuration,DC=...; msuser is OpenLDAP's copy of part of it",
                ),
                p(
                    "Load it",
                    "add the file to cn=schema's includes in services.openldap.settings - here /etc/nixos/openldap.nix - and rebuild",
                    "sudo ldapadd -Y EXTERNAL -H ldapi:/// -f /etc/ldap/schema/<name>.ldif",
                    "sudo ldapadd -Y EXTERNAL -H ldapi:/// -f /etc/openldap/schema/<name>.ldif",
                    "ldifde -i -f <file>.ldf, as a member of Schema Admins; there is no unloading",
                ),
                p(
                    "Once loaded",
                    "/etc/openldap/slapd.d/cn=config/cn=schema/",
                    "/etc/ldap/slapd.d/cn=config/cn=schema/cn={n}<name>.ldif",
                    "/etc/openldap/slapd.d/cn=config/cn=schema/cn={n}<name>.ldif",
                    "Active Directory Schema snap-in (schmmgmt.msc)",
                ),
            ];
            &P
        }
        "ldap-tools" => {
            const P: [Place; 2] = [
                p(
                    "The program",
                    "the openldap package's bin, on the PATH once openldap is in environment.systemPackages",
                    "/usr/bin, package ldap-utils",
                    "/usr/bin, package openldap-clients",
                    "no official build: ldp.exe (Remote Server Administration Tools) does the same from menus, ldifde imports and exports",
                ),
                MAN,
            ];
            &P
        }
        "slapcat" => {
            const P: [Place; 3] = [
                p(
                    "The program",
                    "the openldap package's sbin; run as root, it reads the database files directly",
                    "/usr/sbin/slapcat, package slapd",
                    "/usr/sbin/slapcat, package openldap-servers",
                    "ldifde -f <file> exports over LDAP; ntdsutil makes snapshots of the database",
                ),
                p(
                    "The configuration it reads",
                    "-F /etc/openldap/slapd.d",
                    "-F /etc/ldap/slapd.d",
                    "-F /etc/openldap/slapd.d",
                    "-",
                ),
                MAN,
            ];
            &P
        }
        "ldif" => {
            const P: [Place; 1] = [p(
                "The manual page",
                "man 5 ldif",
                "man 5 ldif",
                "man 5 ldif",
                "no manual pages: the online copy above; ldifde reads and writes LDIF as .ldf files",
            )];
            &P
        }
        "referral" => {
            const P: [Place; 3] = [
                p(
                    "Default referral",
                    "olcReferral in services.openldap.settings.attrs - here none",
                    "olcReferral in /etc/ldap/slapd.d/cn=config.ldif, set with ldapmodify",
                    "olcReferral in /etc/openldap/slapd.d/cn=config.ldif, set with ldapmodify",
                    "built in: each domain knows the others through crossRef objects in CN=Partitions,CN=Configuration,DC=...",
                ),
                p(
                    "Referral entries",
                    "entries with objectClass referral in the data; see them with ldapsearch -M",
                    "the same",
                    "the same",
                    "returned automatically for other domains and forests",
                ),
                p(
                    "Follow one",
                    "ldapsearch -C",
                    "ldapsearch -C",
                    "ldapsearch -C",
                    "ldp.exe: Options > Connection options > chase referrals",
                ),
            ];
            &P
        }
        "replication" => {
            const P: [Place; 3] = [
                p(
                    "Provider side",
                    "the syncprov overlay, built into slapd: a child olcOverlay={n}syncprov of the database in services.openldap.settings",
                    "/usr/lib/ldap/syncprov.so, loaded with olcModuleLoad, then olcOverlay=syncprov under the database",
                    "/usr/lib64/openldap/syncprov.so, loaded with olcModuleLoad, then olcOverlay=syncprov under the database",
                    "built in: every domain controller replicates with the others, all of them writable",
                ),
                p(
                    "Consumer side",
                    "olcSyncrepl and olcUpdateRef on the database in services.openldap.settings",
                    "olcSyncrepl on olcDatabase={1}mdb,cn=config, with ldapmodify",
                    "olcSyncrepl on olcDatabase={2}mdb,cn=config, with ldapmodify",
                    "Active Directory Sites and Services: sites, site links, connection objects",
                ),
                p(
                    "Is it in step?",
                    "ldapsearch -s base -b <suffix> contextCSN on both servers",
                    "the same",
                    "the same",
                    "repadmin /showrepl, repadmin /replsummary",
                ),
            ];
            &P
        }
        "performance" => {
            const P: [Place; 4] = [
                p(
                    "Indexes",
                    "olcDbIndex on the database in services.openldap.settings - here /etc/nixos/openldap.nix",
                    "olcDbIndex on olcDatabase={1}mdb,cn=config, with ldapmodify",
                    "olcDbIndex on olcDatabase={2}mdb,cn=config, with ldapmodify",
                    "the attribute's searchFlags in the schema (Active Directory Schema snap-in: Index this attribute)",
                ),
                p(
                    "Timings",
                    "journalctl -u openldap: qtime= and etime= on each RESULT line",
                    "journalctl -u slapd (olcLogLevel stats)",
                    "journalctl -u slapd (olcLogLevel stats)",
                    "registry NTDS\\Diagnostics, 15 Field Engineering = 5: event 1644 for each expensive search",
                ),
                p(
                    "Live counters",
                    "ldapsearch -b cn=Monitor (the monitor database must be set up)",
                    "the same",
                    "the same",
                    "Performance Monitor: the NTDS counters",
                ),
                p(
                    "The database file",
                    "olcDbDirectory/data.mdb - here /var/lib/openldap/data",
                    "/var/lib/ldap/data.mdb",
                    "/var/lib/ldap/data.mdb",
                    "C:\\Windows\\NTDS\\ntds.dit",
                ),
            ];
            &P
        }
        "openldap" => {
            const P: [Place; 3] = [
                p(
                    "Install the server",
                    "services.openldap.enable = true; in configuration.nix",
                    "apt install slapd ldap-utils",
                    "Fedora: dnf install openldap-servers openldap-clients. RHEL 8 and later ship only the clients: Symas's packages, under /opt/symas",
                    "no official build: Windows Server's directory is Active Directory (the AD DS role)",
                ),
                p(
                    "Install the client tools",
                    "pkgs.openldap in environment.systemPackages",
                    "apt install ldap-utils",
                    "dnf install openldap-clients",
                    "ldp.exe and ldifde, with the AD DS tools (RSAT)",
                ),
                p(
                    "Which version",
                    "slapd -V (the openldap package's libexec/slapd)",
                    "/usr/sbin/slapd -V",
                    "/usr/sbin/slapd -V",
                    "-",
                ),
            ];
            &P
        }
        "openldap-parts" => {
            const P: [Place; 4] = [
                p(
                    "Client tools",
                    "the openldap package's bin",
                    "/usr/bin (ldap-utils)",
                    "/usr/bin (openldap-clients)",
                    "ldp.exe, ldifde, dsquery (RSAT)",
                ),
                p(
                    "slapd and the slap* tools",
                    "the openldap package's libexec and sbin",
                    "/usr/sbin (slapd)",
                    "/usr/sbin (openldap-servers)",
                    "-",
                ),
                p(
                    "Backend and overlay modules",
                    "built into slapd; argon2 and the pw-* modules in lib/modules",
                    "/usr/lib/ldap",
                    "/usr/lib64/openldap",
                    "-",
                ),
                p(
                    "Manual pages",
                    "man slapd, man slapd-<backend>, man slapo-<overlay>",
                    "the same",
                    "the same",
                    "the online copies at openldap.org",
                ),
            ];
            &P
        }
        "installation" => {
            const P: [Place; 7] = [
                p(
                    "Packages",
                    "services.openldap.enable = true; pkgs.openldap for the tools",
                    "slapd, ldap-utils",
                    "openldap-servers, openldap-clients (Fedora); RHEL 8+: Symas's packages",
                    "the Active Directory Domain Services role",
                ),
                p(
                    "Service",
                    "openldap.service",
                    "slapd.service",
                    "slapd.service",
                    "Active Directory Domain Services (NTDS)",
                ),
                p(
                    "Configuration",
                    "/etc/openldap/slapd.d, rebuilt from configuration.nix at every start",
                    "/etc/ldap/slapd.d",
                    "/etc/openldap/slapd.d (Symas: /opt/symas/etc/openldap/slapd.d)",
                    "the directory itself: CN=Configuration,DC=...",
                ),
                p(
                    "Data",
                    "olcDbDirectory - here /var/lib/openldap/data",
                    "/var/lib/ldap",
                    "/var/lib/ldap",
                    "C:\\Windows\\NTDS",
                ),
                p(
                    "Listens on",
                    "services.openldap.urlList",
                    "SLAPD_SERVICES in /etc/default/slapd",
                    "SLAPD_URLS in /etc/sysconfig/slapd",
                    "ports 389 and 636, and 3268/3269 for the global catalog",
                ),
                p(
                    "Local socket",
                    "/run/openldap/ldapi",
                    "/run/slapd/ldapi",
                    "/run/ldapi",
                    "none",
                ),
                p(
                    "Client settings (ldap.conf)",
                    "/etc/ldap.conf, as nixpkgs builds the library",
                    "/etc/ldap/ldap.conf",
                    "/etc/openldap/ldap.conf",
                    "none: clients find domain controllers through DNS",
                ),
            ];
            &P
        }
        "lmdb" => {
            const P: [Place; 4] = [
                p(
                    "The files",
                    "data.mdb and lock.mdb in olcDbDirectory - here /var/lib/openldap/data",
                    "/var/lib/ldap/data.mdb, lock.mdb",
                    "/var/lib/ldap/data.mdb, lock.mdb",
                    "Active Directory uses ESE instead: C:\\Windows\\NTDS\\ntds.dit, with its edb*.log files",
                ),
                p(
                    "Look inside",
                    "sudo mdb_stat -e <dir> (package lmdb)",
                    "sudo mdb_stat -e /var/lib/ldap (package lmdb-utils)",
                    "sudo mdb_stat -e /var/lib/ldap (package lmdb)",
                    "ntdsutil: activate instance ntds, files, info",
                ),
                p(
                    "Its ceiling",
                    "olcDbMaxSize on the database in services.openldap.settings",
                    "olcDbMaxSize on olcDatabase={1}mdb,cn=config",
                    "olcDbMaxSize on olcDatabase={2}mdb,cn=config",
                    "none to set: ntds.dit grows as needed",
                ),
                p(
                    "Back it up",
                    "slapcat (LDIF, any time) or mdb_copy <dir> <copy>",
                    "the same",
                    "the same",
                    "Windows Server Backup of the system state, or ntdsutil ifm",
                ),
            ];
            &P
        }
        "threads" => {
            const P: [Place; 2] = [
                p(
                    "The pool's size",
                    "olcThreads in services.openldap.settings.attrs - here not set, so 16",
                    "olcThreads on cn=config, with ldapmodify",
                    "olcThreads on cn=config, with ldapmodify",
                    "the LDAP policy MaxPoolThreads (per processor), set with ntdsutil: ldap policies",
                ),
                p(
                    "Watch it",
                    "ldapsearch -b cn=Threads,cn=Monitor monitoredInfo (needs the monitor database)",
                    "the same",
                    "the same",
                    "Performance Monitor: NTDS > LDAP Active Threads",
                ),
            ];
            &P
        }
        // The Searches page's copy of client-commands, without the manual page.
        "search" => {
            const P: [Place; 2] = [
                p(
                    "The programs",
                    "the openldap package's bin/, on PATH through environment.systemPackages",
                    "/usr/bin, package ldap-utils",
                    "/usr/bin, package openldap-clients",
                    "no ldap* tools: ldp.exe, dsquery, dsmod and the ActiveDirectory PowerShell module (Get-ADObject) do the same work",
                ),
                p(
                    "Defaults they read",
                    "/etc/openldap/ldap.conf, then ~/.ldaprc",
                    "/etc/ldap/ldap.conf, then ~/.ldaprc",
                    "/etc/openldap/ldap.conf, then ~/.ldaprc",
                    "the domain the machine is joined to",
                ),
            ];
            &P
        }
        "client-commands" => {
            const P: [Place; 3] = [
                p(
                    "The programs",
                    "the openldap package's bin/, on PATH through environment.systemPackages",
                    "/usr/bin, package ldap-utils",
                    "/usr/bin, package openldap-clients",
                    "no ldap* tools: ldp.exe, dsquery, dsmod and the ActiveDirectory PowerShell module (Get-ADObject) do the same work",
                ),
                p(
                    "Defaults they read",
                    "/etc/openldap/ldap.conf, then ~/.ldaprc",
                    "/etc/ldap/ldap.conf, then ~/.ldaprc",
                    "/etc/openldap/ldap.conf, then ~/.ldaprc",
                    "the domain the machine is joined to",
                ),
                COMMAND_MAN,
            ];
            &P
        }
        "server-commands" => {
            const P: [Place; 3] = [
                p(
                    "The programs",
                    "the openldap package's bin/ (slap* tools) and libexec/slapd",
                    "/usr/sbin, package slapd",
                    "/usr/sbin, package openldap-servers",
                    "ntdsutil, dsdbutil, repadmin and dcdiag on a domain controller",
                ),
                p(
                    "The configuration they open",
                    "-F /etc/openldap/slapd.d",
                    "-F /etc/ldap/slapd.d",
                    "-F /etc/openldap/slapd.d",
                    "the directory itself: CN=Configuration,DC=...",
                ),
                COMMAND_MAN,
            ];
            &P
        }
        "pam" => {
            const P: [Place; 2] = [
                p(
                    "Its configuration",
                    "security.pam.services.<name> in configuration.nix; /etc/pam.d is generated from it",
                    "/etc/pam.d/common-auth and the other common-* files, written by pam-auth-update",
                    "/etc/pam.d/system-auth and password-auth, written by authselect",
                    "no PAM: the Local Security Authority and credential providers do this job",
                ),
                p(
                    "The SSSD module",
                    "pam_sss.so, from the sssd package",
                    "pam_sss.so, package libpam-sss",
                    "pam_sss.so, package sssd-client",
                    "",
                ),
            ];
            &P
        }
        "pam-modules" => {
            const P: [Place; 3] = [
                p(
                    "The module files",
                    "the pam package's lib/security in /nix/store; /etc/pam.d names each module by its full store path",
                    "/usr/lib/x86_64-linux-gnu/security",
                    "/usr/lib64/security",
                    "no PAM modules: LSA loads authentication packages (msv1_0.dll for local accounts, kerberos.dll for the domain) from C:\\Windows\\System32",
                ),
                p(
                    "The stacks that list them",
                    "security.pam.services.<name> in configuration.nix, written to /etc/pam.d",
                    "/etc/pam.d/common-auth, common-account, common-password, common-session",
                    "/etc/pam.d/system-auth and password-auth",
                    "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Lsa, value Authentication Packages",
                ),
                p(
                    "What a module does",
                    "man pam_unix, man pam_sss; man pam.d for the line format",
                    "the same",
                    "the same",
                    "",
                ),
            ];
            &P
        }
        "shadow" => {
            const P: [Place; 3] = [
                p(
                    "The file",
                    "/etc/shadow; with users.mutableUsers = false it is written from users.users.<name>.hashedPassword at every switch",
                    "/etc/shadow, owner root, group shadow, mode 640",
                    "/etc/shadow, owner root, mode 000",
                    "the SAM database, C:\\Windows\\System32\\config\\SAM, for local accounts; ntds.dit on a domain controller",
                ),
                p(
                    "Read an account's line",
                    "sudo getent shadow <user>; sudo chage -l <user> for the dates",
                    "the same",
                    "the same",
                    "net user <user>",
                ),
                p(
                    "Change it",
                    "passwd <user>, or hashedPassword (mkpasswd) in configuration.nix",
                    "passwd, chage, usermod -L to lock",
                    "passwd, chage, usermod -L to lock",
                    "net user <user> *, or lusrmgr.msc",
                ),
            ];
            &P
        }
        "keycloak" => {
            const P: [Place; 4] = [
                p(
                    "Install it",
                    "services.keycloak in configuration.nix",
                    "no Debian package: the zip from keycloak.org, or the container quay.io/keycloak/keycloak",
                    "the Red Hat build of Keycloak (RHEL subscription), the keycloak.org zip, or the container",
                    "the keycloak.org zip, with a Java 21 runtime; bin\\kc.bat start",
                ),
                p(
                    "Its configuration",
                    "services.keycloak.settings; the database in services.keycloak.database",
                    "conf/keycloak.conf in its directory, or KC_* environment variables for the container",
                    "conf/keycloak.conf in its directory, or KC_* environment variables",
                    "conf\\keycloak.conf in its directory",
                ),
                p(
                    "Its LDAP connection",
                    "Admin console > realm > User federation > Add LDAP providers",
                    "the same",
                    "the same",
                    "the same, with vendor Active Directory: sAMAccountName and objectGUID",
                ),
                p(
                    "Its log",
                    "journalctl -u keycloak",
                    "the console of kc.sh, or docker logs keycloak",
                    "journalctl -u keycloak for the Red Hat build, or podman logs keycloak",
                    "the console of kc.bat, or the service wrapper's log",
                ),
            ];
            &P
        }
        "sso-server" => {
            const P: [Place; 3] = [
                p(
                    "The choices",
                    "services.keycloak, services.authelia.instances.<name>, services.dex",
                    "Keycloak, Authentik and Authelia as containers; the lemonldap-ng package",
                    "the Red Hat build of Keycloak; Keycloak, Authentik, Authelia as containers; LemonLDAP::NG RPMs",
                    "AD FS: Install-WindowsFeature ADFS-Federation; or Keycloak on Java",
                ),
                p(
                    "Where it is told about LDAP",
                    "Keycloak: User federation; Authelia: authentication_backend.ldap; Dex: a connector of type ldap",
                    "the same",
                    "the same",
                    "AD FS reads Active Directory only, with no LDAP settings; Keycloak as on Linux",
                ),
                p(
                    "Check it answers",
                    "curl -s https://<host>/.well-known/openid-configuration (Keycloak: /realms/<realm>/.well-known/...)",
                    "the same",
                    "the same",
                    "Invoke-RestMethod https://<host>/adfs/.well-known/openid-configuration",
                ),
            ];
            &P
        }
        "middleman" => {
            const P: [Place; 2] = [
                p(
                    "Linux logins",
                    "services.sssd.config, written to /etc/sssd/sssd.conf",
                    "/etc/sssd/sssd.conf, or /etc/nslcd.conf",
                    "/etc/sssd/sssd.conf",
                    "the domain controller: nltest /dsgetdc:<domain>",
                ),
                p(
                    "Who connects",
                    "journalctl -u openldap: each BIND dn=... line is one middleman",
                    "journalctl -u slapd",
                    "journalctl -u dirsrv@<instance>, or slapd for OpenLDAP",
                    "Event Viewer > Directory Service: event 2889 names clients that bind in plain text",
                ),
            ];
            &P
        }
        "nslcd" => {
            const P: [Place; 2] = [
                p(
                    "Configuration",
                    "users.ldap.enable and users.ldap.daemon.enable, written to /etc/nslcd.conf",
                    "/etc/nslcd.conf (package nslcd)",
                    "/etc/nslcd.conf (package nss-pam-ldapd)",
                    "no counterpart: Windows asks a domain controller",
                ),
                p(
                    "Service",
                    "systemctl status nslcd",
                    "systemctl status nslcd",
                    "systemctl status nslcd",
                    "no counterpart",
                ),
            ];
            &P
        }
        "nss" => {
            const P: [Place; 2] = [
                p(
                    "Its configuration",
                    "/etc/nsswitch.conf, generated from system.nssDatabases",
                    "/etc/nsswitch.conf",
                    "/etc/nsswitch.conf, written by authselect",
                    "no NSS: names are looked up in the domain",
                ),
                p(
                    "Try a lookup",
                    "getent passwd <user>; id <user>",
                    "the same",
                    "the same",
                    "whoami /all, for the user logged in",
                ),
            ];
            &P
        }
        "primary-group" => {
            const P: [Place; 2] = [
                p(
                    "See it",
                    "id -gn <user>; getent passwd <user>, the fourth field",
                    "the same",
                    "the same",
                    "Get-ADUser <user> -Properties PrimaryGroup",
                ),
                p(
                    "Stored in",
                    "users.users.<name>.group for a local account; gidNumber in the directory",
                    "/etc/passwd for a local account; gidNumber in the directory",
                    "/etc/passwd for a local account; gidNumber in the directory",
                    "primaryGroupID on the user object: Domain Users (513) unless changed",
                ),
            ];
            &P
        }
        "sssd" => {
            const P: [Place; 3] = [
                p(
                    "Its configuration",
                    "services.sssd.enable and services.sssd.config, written to /etc/sssd/sssd.conf",
                    "/etc/sssd/sssd.conf (mode 600), packages sssd-ldap libnss-sss libpam-sss",
                    "/etc/sssd/sssd.conf (mode 600), package sssd-ldap; authselect select sssd",
                    "no SSSD: a domain member does this itself",
                ),
                p(
                    "Its log",
                    "journalctl -u sssd",
                    "/var/log/sssd/",
                    "/var/log/sssd/",
                    "",
                ),
                p(
                    "Empty its cache",
                    "sss_cache -E",
                    "the same",
                    "the same",
                    "",
                ),
            ];
            &P
        }
        "kerberos" => {
            const P: [Place; 2] = [
                p(
                    "Tickets",
                    "klist; kinit <user>",
                    "the same, package krb5-user",
                    "the same, package krb5-workstation",
                    "klist",
                ),
                p(
                    "Its configuration",
                    "/etc/krb5.conf, from security.krb5.settings",
                    "/etc/krb5.conf",
                    "/etc/krb5.conf",
                    "none: the domain's DNS records name the KDCs",
                ),
            ];
            &P
        }
        "group-policy" => {
            const P: [Place; 3] = [
                p("Apply it now", "", "", "", "gpupdate /force"),
                p("See what applies", "", "", "", "gpresult /r"),
                p("Edit it", "", "", "", "gpmc.msc, on a server or with RSAT"),
            ];
            &P
        }
        "domain-joined" => {
            const P: [Place; 2] = [
                p(
                    "Join a domain",
                    "SSSD's ad provider, configured by hand",
                    "realm join <domain>, packages realmd sssd adcli",
                    "realm join <domain>, packages realmd sssd adcli",
                    "Settings > Accounts > Access work or school, or Add-Computer -DomainName <domain>",
                ),
                p(
                    "See whether it is joined",
                    "",
                    "realm list",
                    "realm list",
                    "System Properties (sysdm.cpl): the Domain line",
                ),
            ];
            &P
        }
        "login" => {
            const P: [Place; 2] = [
                p(
                    "Its PAM stack",
                    "security.pam.services.login; /etc/pam.d/login is generated",
                    "/etc/pam.d/login, which includes common-auth",
                    "/etc/pam.d/login, which includes system-auth",
                    "no login program: the sign-in screen and the Local Security Authority",
                ),
                p(
                    "Is the user known?",
                    "getent passwd <user>",
                    "the same",
                    "the same",
                    "",
                ),
            ];
            &P
        }
        "ssh" => {
            const P: [Place; 2] = [
                p(
                    "The server's configuration",
                    "services.openssh.settings; /etc/ssh/sshd_config is generated",
                    "/etc/ssh/sshd_config and sshd_config.d/",
                    "/etc/ssh/sshd_config and sshd_config.d/",
                    "C:\\ProgramData\\ssh\\sshd_config, with the OpenSSH Server feature",
                ),
                p(
                    "Keys from the directory",
                    "AuthorizedKeysCommand sss_ssh_authorizedkeys",
                    "the same, package sssd",
                    "the same, package sssd-common",
                    "",
                ),
            ];
            &P
        }
        "sudo" => {
            const P: [Place; 2] = [
                p(
                    "Its rules",
                    "security.sudo.extraRules; /etc/sudoers is generated",
                    "/etc/sudoers and /etc/sudoers.d/, edited with visudo",
                    "/etc/sudoers and /etc/sudoers.d/, edited with visudo",
                    "no sudo by default: Run as administrator, or sudo for Windows (Windows 11 24H2)",
                ),
                p(
                    "Rules from the directory",
                    "sudoers: files sss in nsswitch, sudo_provider in sssd.conf",
                    "the same, package libsss-sudo",
                    "the same",
                    "",
                ),
            ];
            &P
        }
        "plugins" => {
            const P: [Place; 4] = [
                p(
                    "Built into slapd",
                    "most backends and overlays: listed under cn=Backends and cn=Overlays,cn=Monitor, or by slapd -VVV",
                    "few: most are modules",
                    "few: most are modules",
                    "Active Directory has no plug-in modules: it is extended through its schema",
                ),
                p(
                    "Module files",
                    "the openldap package's lib/modules: argon2, pw-pbkdf2, pw-sha2, pw-totp",
                    "/usr/lib/ldap; contrib modules in package slapd-contrib",
                    "/usr/lib64/openldap",
                    "-",
                ),
                p(
                    "Load one",
                    "olcModuleLoad on cn=module{0} in services.openldap.settings - here /etc/nixos/openldap.nix",
                    "olcModuleLoad on cn=module{0},cn=config, with ldapmodify",
                    "olcModuleLoad on cn=module{0},cn=config, with ldapmodify",
                    "-",
                ),
                p(
                    "SASL mechanisms",
                    "the cyrus-sasl package's lib/sasl2",
                    "/usr/lib/x86_64-linux-gnu/sasl2 (packages libsasl2-modules*)",
                    "/usr/lib64/sasl2 (packages cyrus-sasl-*)",
                    "built in: GSSAPI, GSS-SPNEGO, EXTERNAL, DIGEST-MD5",
                ),
            ];
            &P
        }
        "olc" => {
            const P: [Place; 3] = [
                p(
                    "The olc entries on disk",
                    "/etc/openldap/slapd.d: cn=config.ldif and the cn=config folder, written from services.openldap.settings",
                    "/etc/ldap/slapd.d/cn=config.ldif and cn=config/",
                    "/etc/openldap/slapd.d/cn=config.ldif and cn=config/",
                    "no olc: AD keeps its settings in CN=Configuration,DC=... and in the registry (NTDS\\Parameters)",
                ),
                p(
                    "Every olc attribute explained",
                    "man slapd-config; man slapd-mdb and man slapo-<overlay> for their own",
                    "the same",
                    "the same",
                    "-",
                ),
                p(
                    "Set one",
                    "services.openldap.settings.attrs.olcLogLevel and the like, then nixos-rebuild switch",
                    "ldapmodify -Y EXTERNAL -H ldapi:/// as root",
                    "ldapmodify -Y EXTERNAL -H ldapi:/// as root",
                    "ntdsutil, or the registry under HKLM\\SYSTEM\\CurrentControlSet\\Services\\NTDS\\Parameters",
                ),
            ];
            &P
        }
        "slapd-conf" => {
            const P: [Place; 3] = [
                p(
                    "Which one slapd uses",
                    "systemctl cat openldap: -F /etc/openldap/slapd.d, so cn=config",
                    "SLAPD_CONF in /etc/default/slapd; empty means /etc/ldap/slapd.d",
                    "systemctl cat slapd: -f <file> or -F <directory>",
                    "no configuration file: Active Directory keeps its settings in the directory",
                ),
                p(
                    "The file, if used",
                    "none: the NixOS module writes only cn=config",
                    "/etc/ldap/slapd.conf",
                    "/etc/openldap/slapd.conf",
                    "-",
                ),
                p(
                    "An example to start from",
                    "the openldap package's etc/slapd.conf.default",
                    "dpkg -L slapd | grep slapd.conf",
                    "rpm -ql openldap-servers | grep slapd.conf",
                    "-",
                ),
            ];
            &P
        }
        "config-security" => {
            const P: [Place; 3] = [
                p(
                    "Where they are set",
                    "services.openldap.settings in configuration.nix - here /etc/nixos/openldap.nix",
                    "/etc/ldap/slapd.d/cn=config.ldif and the database entries, changed with ldapmodify",
                    "/etc/openldap/slapd.d/cn=config.ldif and the database entries, changed with ldapmodify",
                    "Group Policy: Domain controller: LDAP server signing requirements, and LDAP server channel binding token requirements",
                ),
                p(
                    "Read them live",
                    "sudo ldapsearch -Y EXTERNAL -H ldapi:/// -b cn=config -s base",
                    "the same",
                    "the same",
                    "ntdsutil: ldap policies, show values (limits); dsHeuristics for anonymous access",
                ),
                p(
                    "slapd.conf, if used",
                    "-",
                    "the same names without olc: security, require, disallow, TLSProtocolMin ...",
                    "the same",
                    "-",
                ),
            ];
            &P
        }
        "slapd-start" => {
            const P: [Place; 4] = [
                p(
                    "Startup settings",
                    "services.openldap: urlList, user, group, configDir, package - in configuration.nix",
                    "/etc/default/slapd: SLAPD_CONF, SLAPD_USER, SLAPD_GROUP, SLAPD_SERVICES, SLAPD_OPTIONS",
                    "/etc/sysconfig/slapd: SLAPD_URLS, SLAPD_OPTIONS",
                    "the Active Directory Domain Services service (NTDS), in Services",
                ),
                p(
                    "The service",
                    "systemctl status openldap; systemctl cat openldap for the command line",
                    "systemctl status slapd",
                    "systemctl status slapd",
                    "Get-Service NTDS",
                ),
                p(
                    "Restart it",
                    "sudo systemctl restart openldap (after nixos-rebuild switch for a changed option)",
                    "sudo systemctl restart slapd",
                    "sudo systemctl restart slapd",
                    "Restart-Service NTDS (the domain controller keeps running)",
                ),
                p(
                    "The program",
                    "the openldap package's libexec/slapd",
                    "/usr/sbin/slapd",
                    "/usr/sbin/slapd",
                    "inside lsass.exe",
                ),
            ];
            &P
        }
        _ => &[],
    }
}

const SYSTEMS: [&str; 4] = [
    "NixOS",
    "Debian, Ubuntu",
    "RHEL, Fedora",
    "Windows (Active Directory)",
];

/// The table, under its own heading, full width; nothing when the key has
/// no places.
#[component]
pub fn WhereToFind(topic: &'static str) -> Element {
    let rows = places(topic);
    if rows.is_empty() {
        return rsx! {};
    }
    rsx! {
        h4 { class: "mt-5 text-sm font-semibold", "Where to find it" }
        div { class: "mt-1 overflow-x-auto",
            table { class: "table table-xs w-full table-fixed text-xs",
                thead {
                    tr {
                        th { class: "w-36" }
                        for s in SYSTEMS {
                            th { key: "{s}", "{s}" }
                        }
                    }
                }
                tbody {
                    for r in rows {
                        tr { key: "{r.what}",
                            td { class: "align-top font-medium", "{r.what}" }
                            for (i , c) in [r.nixos, r.debian, r.rhel, r.windows].into_iter().enumerate() {
                                td { key: "{i}", class: "align-top break-words font-mono text-base-content/80",
                                    if c.is_empty() { "-" } else { Cell { text: c } }
                                }
                            }
                        }
                    }
                }
            }
        }
        p { class: "mt-1 {NOTE_CLASS}",
            "NixOS as its openldap module sets it up; Debian, Ubuntu and Fedora as their packages set it up. RHEL 8 and later have no OpenLDAP server package - Red Hat moved to 389 Directory Server - so the RHEL column is Fedora's layout; Symas's packages for RHEL install under /opt/symas. OpenLDAP has no official Windows build, so the Windows column gives the counterpart in Active Directory, the directory Windows networks run."
        }
    }
}
