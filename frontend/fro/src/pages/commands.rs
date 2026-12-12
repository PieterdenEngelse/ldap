//! Commands: the programs OpenLDAP installs, split by which side of the
//! connection they work from. Client commands (ldap*) talk LDAP to a
//! running server, from any machine; server commands (slap* and slapd)
//! open the server's own configuration and databases on the server.
//! Synopses and options come from the 2.6.13 manual pages on this machine
//! (2026-12-12); change them with a new OpenLDAP release.
use super::tile::{H4, PRE};
use crate::app::Route;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

const COLS: &str = "gap-x-8 lg:columns-2 [&_h4]:break-after-avoid [&_pre]:break-inside-avoid [&_p]:break-inside-avoid [&_table]:break-inside-avoid";

#[derive(PartialEq)]
struct Command {
    name: &'static str,
    /// One line, beside the link.
    what: &'static str,
    synopsis: &'static str,
    about: &'static str,
    options: &'static [(&'static str, &'static str)],
    /// What it does, the command.
    examples: &'static [(&'static str, &'static str)],
}

/// Options every client command takes; listed once, on the Client page.
const CLIENT_COMMON: [(&str, &str); 8] = [
    (
        "-H ldapuri",
        "the server: ldap://host, ldaps://host or ldapi:/// for the local socket",
    ),
    ("-x", "simple bind (DN and password) instead of SASL"),
    ("-D binddn", "the DN to bind as"),
    (
        "-W / -w pw / -y file",
        "ask for the password / give it / read it from a file",
    ),
    ("-Y mech", "SASL mechanism, such as EXTERNAL or GSSAPI"),
    (
        "-ZZ",
        "StartTLS, and stop if it fails (-Z tries and goes on)",
    ),
    (
        "-n / -v",
        "show what would be done without doing it / say more",
    ),
    ("-d level", "debug output from the library"),
];

/// Options every slap* tool takes.
const SERVER_COMMON: [(&str, &str); 4] = [
    ("-F confdir", "the cn=config directory (slapd.d) to open"),
    ("-f slapd.conf", "an old-style slapd.conf instead"),
    (
        "-b suffix / -n dbnum",
        "which database: by its suffix, or its number in cn=config",
    ),
    ("-d level", "debug output"),
];

const CLIENT: [Command; 11] = [
    Command {
        name: "ldapsearch",
        what: "search for entries and print them as LDIF",
        synopsis: "ldapsearch [options] [-b searchbase] [-s base|one|sub|children] [filter] [attrs...]",
        about: "Sends a search request and prints each entry found as LDIF. The filter defaults to (objectClass=*); with no attributes named, all user attributes come back. Add + for the operational ones.",
        options: &[
            ("-b base", "where the search starts"),
            ("-s scope", "base: that entry only; one: its children; sub: the whole subtree"),
            ("-LLL", "plain LDIF: no comments, no version line"),
            ("-z / -l", "size limit (entries) / time limit (seconds)"),
            ("-E pr=N/noprompt", "paged results, N entries per page"),
            ("-o ldif_wrap=no", "do not fold long lines"),
        ],
        examples: &[
            ("Every person under a base", "ldapsearch -x -H ldap://localhost -b dc=example,dc=org '(objectClass=person)' cn mail"),
            ("The root DSE: what the server supports", "ldapsearch -x -H ldap://localhost -s base -b '' '+'"),
            ("The configuration, as root on the server", "sudo ldapsearch -Y EXTERNAL -H ldapi:/// -b cn=config -LLL"),
        ],
    },
    Command {
        name: "ldapadd",
        what: "add entries from LDIF",
        synopsis: "ldapadd [options] [-c] [-f file]",
        about: "The same program as ldapmodify, with -a: every record in the LDIF is an entry to add. Reads standard input when no file is given.",
        options: &[
            ("-f file", "the LDIF to read"),
            ("-c", "go on after an error"),
            ("-S file", "write the records that failed to this file"),
        ],
        examples: &[
            ("Add the entries in a file", "ldapadd -x -D cn=admin,dc=example,dc=org -W -f people.ldif"),
            ("Load a schema into cn=config", "sudo ldapadd -Y EXTERNAL -H ldapi:/// -f /etc/openldap/schema/cosine.ldif"),
        ],
    },
    Command {
        name: "ldapmodify",
        what: "change entries from LDIF",
        synopsis: "ldapmodify [options] [-a] [-c] [-f file]",
        about: "Applies change records - changetype: add, modify, delete, modrdn - from LDIF. A modify record lists add:, replace: and delete: steps on attributes, separated by lines holding a single -.",
        options: &[
            ("-f file", "the LDIF to read"),
            ("-a", "records without a changetype are adds"),
            ("-c", "go on after an error"),
            ("-S file", "write the records that failed to this file"),
        ],
        examples: &[
            ("Apply a change file", "ldapmodify -x -D cn=admin,dc=example,dc=org -W -f change.ldif"),
            ("Change cn=config live, as root", "sudo ldapmodify -Y EXTERNAL -H ldapi:/// -f loglevel.ldif"),
        ],
    },
    Command {
        name: "ldapdelete",
        what: "delete entries",
        synopsis: "ldapdelete [options] [-r] [-c] [-f file] [dn...]",
        about: "Deletes the entries named on the command line, or one DN per line from a file or standard input. A server refuses to delete an entry that has children unless -r is given.",
        options: &[
            ("-r", "delete the whole subtree, children first"),
            ("-c", "go on after an error"),
            ("-f file", "read the DNs from a file"),
        ],
        examples: &[
            ("Delete one entry", "ldapdelete -x -D cn=admin,dc=example,dc=org -W uid=jdoe,ou=people,dc=example,dc=org"),
            ("Delete a branch", "ldapdelete -x -D cn=admin,dc=example,dc=org -W -r ou=old,dc=example,dc=org"),
        ],
    },
    Command {
        name: "ldapmodrdn",
        what: "rename an entry or move it",
        synopsis: "ldapmodrdn [options] [-r] [-s newsup] [-c] [-f file] [dn rdn]",
        about: "Gives an entry a new RDN, and with -s a new parent. Without -r the old RDN value stays in the entry as an ordinary attribute value.",
        options: &[
            ("-r", "remove the old RDN value from the entry"),
            ("-s newsup", "move the entry under this parent"),
            ("-f file", "read DN and new RDN pairs, one per line each"),
        ],
        examples: &[
            ("Rename", "ldapmodrdn -x -D cn=admin,dc=example,dc=org -W -r uid=jdoe,ou=people,dc=example,dc=org uid=jsmith"),
            ("Move to another branch", "ldapmodrdn -x -D cn=admin,dc=example,dc=org -W -s ou=former,dc=example,dc=org uid=jdoe,ou=people,dc=example,dc=org uid=jdoe"),
        ],
    },
    Command {
        name: "ldapcompare",
        what: "ask whether an entry holds a value",
        synopsis: "ldapcompare [options] [-z] DN {attr:value | attr::b64value}",
        about: "Sends a compare request: the server answers TRUE, FALSE or UNDEFINED without returning the entry. It can check a value the client may compare but not read, such as a password under some access rules.",
        options: &[
            ("-z", "quiet: only the exit status says the answer (6 TRUE, 5 FALSE)"),
            ("attr::b64value", "a value given in base64"),
        ],
        examples: &[
            ("Is jdoe in this group?", "ldapcompare -x cn=admins,ou=groups,dc=example,dc=org member:uid=jdoe,ou=people,dc=example,dc=org"),
        ],
    },
    Command {
        name: "ldappasswd",
        what: "change a password (Password Modify)",
        synopsis: "ldappasswd [options] [-A|-a oldpw|-t file] [-S|-s newpw|-T file] [user]",
        about: "Uses the Password Modify extended operation (RFC 3062), so the server hashes the new password with its own olcPasswordHash and applies its password policy. Without a user it changes the bound identity's own password; without a new one the server makes one up and prints it.",
        options: &[
            ("-S / -s pw / -T file", "ask for the new password / give it / read it from a file"),
            ("-A / -a pw / -t file", "ask for the old password / give it / read it from a file"),
            ("user", "the DN whose password to set; an admin can set anyone's"),
        ],
        examples: &[
            ("Change your own", "ldappasswd -x -D uid=jdoe,ou=people,dc=example,dc=org -W -S"),
            ("Reset someone's as admin", "ldappasswd -x -D cn=admin,dc=example,dc=org -W -S uid=jdoe,ou=people,dc=example,dc=org"),
        ],
    },
    Command {
        name: "ldapwhoami",
        what: "bind and ask who you are",
        synopsis: "ldapwhoami [options]",
        about: "Binds, then sends the Who Am I? extended operation (RFC 4532). The answer is the authorisation identity the server gave the connection: the quickest test that a bind and its identity mapping work.",
        options: &[],
        examples: &[
            ("Test a password", "ldapwhoami -x -D uid=jdoe,ou=people,dc=example,dc=org -W"),
            ("Who root is over the socket", "sudo ldapwhoami -Y EXTERNAL -H ldapi:///"),
        ],
    },
    Command {
        name: "ldapexop",
        what: "send any extended operation",
        synopsis: "ldapexop [options] {oid | oid:data | oid::b64data | whoami | cancel id | refresh DN [ttl]}",
        about: "Sends an extended operation by OID, with or without data, and prints what comes back. whoami, cancel and refresh are shorthand for the common ones.",
        options: &[
            ("oid:data", "the operation's OID and its value"),
            ("refresh DN ttl", "keep a dynamic (dds) entry alive for ttl more seconds"),
        ],
        examples: &[
            ("Who Am I? by OID", "ldapexop -x -H ldap://localhost 1.3.6.1.4.1.4203.1.11.3"),
        ],
    },
    Command {
        name: "ldapurl",
        what: "build or take apart an LDAP URL",
        synopsis: "ldapurl [-a attrs] [-b base] [-f filter] [-s scope] [-S scheme] [-h host] [-p port] | -H ldapuri",
        about: "Works offline: from its parts it writes an LDAP URL (RFC 4516), escaped correctly; given one with -H it prints the parts. Useful for referrals, memberURL and labeledURI values.",
        options: &[
            ("-H ldapuri", "take this URL apart"),
            ("-a / -b / -f / -s", "attributes, base, filter and scope of the URL to build"),
        ],
        examples: &[
            ("Build one", "ldapurl -h ldap.example.org -b ou=people,dc=example,dc=org -s one -f '(uid=j*)'"),
            ("Take one apart", "ldapurl -H 'ldap://ldap.example.org/dc=example,dc=org??sub?(uid=jdoe)'"),
        ],
    },
    Command {
        name: "ldapvc",
        what: "verify credentials without binding",
        synopsis: "ldapvc [options] [-a] [-b] DN [credentials]",
        about: "Sends the Verify Credentials extended operation: the server checks a DN and password and answers, while the connection keeps the identity it had. Needs the vc overlay or a server that offers the operation.",
        options: &[
            ("-a", "ask for the authorisation identity in the answer"),
            ("-b", "ask for the password policy state too"),
        ],
        examples: &[
            ("Check jdoe's password", "ldapvc -x -D cn=admin,dc=example,dc=org -W uid=jdoe,ou=people,dc=example,dc=org"),
        ],
    },
];

const SERVER: [Command; 11] = [
    Command {
        name: "slapd",
        what: "the server itself",
        synopsis: "slapd [-4|-6] [-T tool] [-d level] [-f slapd.conf] [-F confdir] [-h URLs] [-n service] [-s level] [-l facility] [-u user] [-g group] [-r dir]",
        about: "The directory server: reads its configuration, opens its databases and answers LDAP on the URLs given with -h. Normally run by the service manager, not by hand. Started as slapcat, slapadd and so on - or with -T - it becomes that tool.",
        options: &[
            ("-h URLs", "where to listen, such as 'ldap:/// ldaps:/// ldapi:///'"),
            ("-u / -g", "drop to this user and group after start"),
            ("-d level", "stay in the foreground and log to the terminal"),
            ("-T tool", "run as a slap* tool: cat, add, index, test..."),
        ],
        examples: &[
            ("Run in the foreground to see why it will not start", "sudo slapd -d 256 -F /etc/openldap/slapd.d -h ldapi:///"),
        ],
    },
    Command {
        name: "slapcat",
        what: "export a database as LDIF",
        synopsis: "slapcat [-a filter] [-b suffix | -n dbnum] [-F confdir] [-g] [-H URI] [-l ldif-file] [-o option] [-s subtree]",
        about: "Reads a database's files directly and writes every entry, operational attributes included, as LDIF: the backup. With mdb it can run while slapd is up. -n 0 exports cn=config itself.",
        options: &[
            ("-l file", "write to this file instead of standard output"),
            ("-n 0", "the configuration database"),
            ("-a filter / -s dn", "only matching entries / only this subtree"),
        ],
        examples: &[
            ("Back up the data", "sudo slapcat -F /etc/openldap/slapd.d -b dc=example,dc=org -l data.ldif"),
            ("Back up the configuration", "sudo slapcat -F /etc/openldap/slapd.d -n 0 -l config.ldif"),
        ],
    },
    Command {
        name: "slapadd",
        what: "load LDIF straight into a database",
        synopsis: "slapadd [-b suffix | -n dbnum] [-c] [-F confdir] [-g] [-j lineno] [-l ldif-file] [-q] [-s] [-S SID] [-u] [-v] [-w]",
        about: "Writes entries into a database's files without going through slapd: the restore, and the fast way to load a large tree. slapd must be stopped. No access rules, schema checks can be skipped with -s, and overlays do not run.",
        options: &[
            ("-l file", "the LDIF to load"),
            ("-q", "quick: fewer checks, much faster; for a known-good backup"),
            ("-c", "go on after an error"),
            ("-u", "dry run: parse and check, write nothing"),
            ("-w", "write syncrepl context information afterwards"),
        ],
        examples: &[
            ("Restore a backup, slapd stopped", "sudo -u openldap slapadd -F /etc/openldap/slapd.d -b dc=example,dc=org -q -l data.ldif"),
        ],
    },
    Command {
        name: "slapmodify",
        what: "apply LDIF changes to a database",
        synopsis: "slapmodify [-b suffix | -n dbnum] [-c] [-F confdir] [-g] [-j lineno] [-l ldif-file] [-q] [-s] [-u] [-v] [-w]",
        about: "The offline ldapmodify: applies change records directly to a database's files, with slapd stopped. The way to repair cn=config when slapd no longer starts.",
        options: &[
            ("-l file", "the change LDIF"),
            ("-n 0", "change the configuration database"),
            ("-u", "dry run"),
        ],
        examples: &[
            ("Fix cn=config with slapd down", "sudo -u openldap slapmodify -F /etc/openldap/slapd.d -n 0 -l fix.ldif"),
        ],
    },
    Command {
        name: "slapindex",
        what: "rebuild indexes",
        synopsis: "slapindex [-b suffix | -n dbnum] [-F confdir] [-g] [-q] [-t] [-v] [attr...]",
        about: "Rebuilds a database's indexes from its entries, after olcDbIndex gained an attribute while data was already there. Stop slapd first, or the indexes will be inconsistent.",
        options: &[
            ("attr...", "only these attributes' indexes"),
            ("-q", "quick: fewer checks"),
            ("-t", "truncate: empty the index first (mdb)"),
        ],
        examples: &[
            ("Index mail, after adding it to olcDbIndex", "sudo -u openldap slapindex -F /etc/openldap/slapd.d -b dc=example,dc=org mail"),
        ],
    },
    Command {
        name: "slaptest",
        what: "check the configuration",
        synopsis: "slaptest [-d level] [-f slapd.conf] [-F confdir] [-n dbnum] [-o option] [-Q] [-u] [-v]",
        about: "Reads the configuration as slapd would and reports the first error, or 'config file testing succeeded'. With both -f and -F it converts an old slapd.conf into a slapd.d directory.",
        options: &[
            ("-u", "do not open the databases: test the configuration alone"),
            ("-Q", "quiet: only the exit status"),
            ("-f old -F new", "convert slapd.conf to cn=config"),
        ],
        examples: &[
            ("Check before a restart", "sudo slaptest -F /etc/openldap/slapd.d -u"),
            ("Convert slapd.conf", "sudo slaptest -f slapd.conf -F slapd.d"),
        ],
    },
    Command {
        name: "slapacl",
        what: "ask the access rules a question",
        synopsis: "slapacl -b DN [-D authcDN | -U authcID] [-F confdir] [-X authzID] [-o option] [attr[/access][:value]...]",
        about: "Evaluates the configured olcAccess rules for one identity on one entry, without a running server, and says what access each attribute gets - and with -d acl, which rule decided.",
        options: &[
            ("-b DN", "the entry being accessed"),
            ("-D dn", "who is asking; anonymous when left out"),
            ("attr/level", "the attribute and access to test, such as userPassword/read"),
        ],
        examples: &[
            ("Can jdoe read userPassword on his own entry?", "sudo slapacl -F /etc/openldap/slapd.d -D uid=jdoe,ou=people,dc=example,dc=org -b uid=jdoe,ou=people,dc=example,dc=org userPassword/read"),
        ],
    },
    Command {
        name: "slapauth",
        what: "test identity mapping",
        synopsis: "slapauth [-F confdir] [-M mech] [-R realm] [-U authcID] [-X authzID] [-v] ID...",
        about: "Shows the DN a SASL identity maps to under olcAuthzRegexp, and with -X whether it may act as another identity under olcAuthzPolicy - without a running server or a real login.",
        options: &[
            ("-M mech", "the mechanism, as it appears in the identity"),
            ("-X authzID", "test proxy authorisation to this identity"),
        ],
        examples: &[
            ("What DN does a Kerberos user get?", "sudo slapauth -F /etc/openldap/slapd.d -M GSSAPI -R EXAMPLE.ORG jdoe"),
        ],
    },
    Command {
        name: "slapdn",
        what: "check that a DN is valid",
        synopsis: "slapdn [-F confdir] [-N | -P] [-v] DN...",
        about: "Checks each DN against the schema the server has loaded and prints it pretty and normalised - the form slapd compares.",
        options: &[
            ("-N", "print only the normalised form"),
            ("-P", "print only the pretty form"),
        ],
        examples: &[
            ("Normalise a DN", "slapdn -F /etc/openldap/slapd.d -N 'CN=John Doe , OU=People,DC=Example,DC=Org'"),
        ],
    },
    Command {
        name: "slapschema",
        what: "check entries against the schema",
        synopsis: "slapschema [-a filter] [-b suffix | -n dbnum] [-c] [-F confdir] [-l error-file] [-s subtree] [-v]",
        about: "Reads every entry in a database and reports those that break the schema now loaded - after a schema was changed or removed while entries using it remained.",
        options: &[
            ("-l file", "write the errors to this file"),
            ("-c", "go on after the first error"),
        ],
        examples: &[
            ("Check the data", "sudo slapschema -F /etc/openldap/slapd.d -b dc=example,dc=org -c"),
        ],
    },
    Command {
        name: "slappasswd",
        what: "make a password hash",
        synopsis: "slappasswd [-v] [-u] [-g | -s secret | -T file] [-h hash] [-c salt-format] [-n] [-o option]",
        about: "Prints a hash of a password for a userPassword or olcRootPW value, such as {SSHA}... Needs no server or configuration.",
        options: &[
            ("-h scheme", "the scheme, default {SSHA}; {ARGON2} with -o module-load=argon2"),
            ("-s secret / -T file", "the password, instead of asking for it"),
            ("-g", "make up a password"),
        ],
        examples: &[
            ("A hash for olcRootPW", "slappasswd -h '{SSHA}'"),
            ("An Argon2 hash", "slappasswd -o module-load=argon2 -h '{ARGON2}'"),
        ],
    },
];

/// Options as (flag, what it does).
type Options = &'static [(&'static str, &'static str)];

/// For a side slug: title, one line on it, its commands, its common
/// options, its WhereToFind topic.
fn side(
    slug: &str,
) -> Option<(
    &'static str,
    &'static str,
    &'static [Command],
    Options,
    &'static str,
)> {
    match slug {
        "client" => Some((
            "Client commands",
            "The ldap* commands: they talk LDAP to a running server, from this machine or any other, and the server's access rules apply.",
            &CLIENT,
            &CLIENT_COMMON,
            "client-commands",
        )),
        "server" => Some((
            "Server commands",
            "slapd and the slap* tools: they run on the server and open its configuration and database files directly, so no access rules apply and most need root or the server's user.",
            &SERVER,
            &SERVER_COMMON,
            "server-commands",
        )),
        _ => None,
    }
}

#[component]
fn OptionTable(rows: Options) -> Element {
    rsx! {
        table { class: "table table-xs mt-1 text-xs",
            tbody {
                for (flag , what) in rows.iter() {
                    tr { key: "{flag}",
                        td { class: "align-top font-mono whitespace-nowrap", "{flag}" }
                        td { class: "align-top text-base-content/80", "{what}" }
                    }
                }
            }
        }
    }
}

/// A command's name as a link that opens its details.
#[component]
fn CommandLink(c: &'static Command, common: String, place: &'static str) -> Element {
    rsx! {
        InfoButton { title: c.name.to_string(), label: c.name.to_string(), wide: true,
            div { class: COLS,
                p { class: "text-sm leading-relaxed text-base-content/80", "{c.about}" }
                h4 { class: "{H4} mt-4", "Synopsis" }
                pre { class: "{PRE} whitespace-pre-wrap", "{c.synopsis}" }
                if !c.options.is_empty() {
                    // One block, so the common-options line never flows
                    // into the next column away from its table.
                    div { class: "break-inside-avoid",
                        h4 { class: "{H4} mt-4", "Options" }
                        OptionTable { rows: c.options }
                        p { class: "mt-1 text-xs text-base-content/60", "{common}" }
                    }
                }
                h4 { class: "{H4} mt-4", "Examples" }
                for (what , cmd) in c.examples.iter() {
                    div { key: "{cmd}", class: "break-inside-avoid",
                        p { class: INFO_PARA_CLASS, "{what}" }
                        pre { class: "{PRE} whitespace-pre-wrap break-all", "{cmd}" }
                    }
                }
            }
            WhereToFind { topic: place }
            p { class: INFO_PARA_CLASS, "Every option is in man {c.name}." }
        }
    }
}

/// /commands
#[component]
pub fn Commands() -> Element {
    rsx! {
        h1 { class: "mb-2 text-2xl font-semibold", "Commands" }
        p { class: "mb-4 text-sm text-base-content/80",
            "The programs OpenLDAP installs, by the side of the connection they work from."
        }
        div { class: "flex flex-col gap-3",
            for slug in ["client", "server"] {
                if let Some((title, intro, cmds, _, _)) = side(slug) {
                    div { key: "{slug}",
                        Link { class: "link link-primary text-lg", to: Route::CommandsSide { side: slug.into() },
                            if slug == "client" { "Client" } else { "Server" }
                        }
                        span { class: "ml-2 text-sm text-base-content/60", "{title}, {cmds.len()}" }
                        p { class: "text-sm text-base-content/80", "{intro}" }
                    }
                }
            }
        }
    }
}

/// /commands/:side
#[component]
pub fn CommandsSide(side: String) -> Element {
    let Some((title, intro, cmds, common, place)) = self::side(&side) else {
        return rsx! { p { "No such command list: {side}" } };
    };
    let common_line = format!(
        "And the options every one of them takes: {}.",
        common
            .iter()
            .map(|(f, _)| *f)
            .collect::<Vec<_>>()
            .join(", ")
    );
    rsx! {
        div { class: "mb-2 flex items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::Commands {}, "Commands" }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{title}" }
        }
        p { class: "mb-4 max-w-3xl text-sm text-base-content/80", "{intro}" }
        table { class: "table table-sm w-auto",
            tbody {
                for c in cmds.iter() {
                    tr { key: "{c.name}",
                        td { class: "font-mono",
                            CommandLink { c, common: common_line.clone(), place }
                        }
                        td { class: "text-xs text-base-content/80", "{c.what}" }
                    }
                }
            }
        }
        h2 { class: "mt-6 mb-1 text-sm font-semibold", "Options they all take" }
        OptionTable { rows: common }
    }
}
