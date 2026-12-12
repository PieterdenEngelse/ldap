//! "Where to find it": for a term's modal, where the thing lives - file,
//! directory, command, service - on each kind of system the app is meant
//! for. NixOS paths were checked on this machine (2026-12-12); the Debian/
//! Ubuntu and RHEL/Fedora ones are those distributions' package defaults,
//! not checked here. OpenLDAP has no official Windows build, so the Windows
//! column gives the Active Directory counterpart.
use dioxus::prelude::*;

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
                                    if c.is_empty() { "-" } else { "{c}" }
                                }
                            }
                        }
                    }
                }
            }
        }
        p { class: "mt-1 text-xs text-base-content/60",
            "NixOS as checked on this machine; Debian, Ubuntu, RHEL and Fedora as their packages set it up. OpenLDAP has no official Windows build, so the Windows column gives the counterpart in Active Directory, the directory Windows networks run."
        }
    }
}
