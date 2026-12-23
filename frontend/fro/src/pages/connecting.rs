//! Home's Connecting tile: how operating systems and applications reach an
//! LDAP directory, with the diagram from the "Connecting to LDAP" doc drawn
//! here and a link to the doc itself. The doc is the long form; keep the
//! two saying the same thing.
use super::diagram::{Label, Node, Wire};
use crate::app::Route;
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;
use dioxus_router::{navigator, Link};

/// The "Connecting to LDAP" doc as a page the app serves itself. Built from
/// docs/connecting-to-ldap.md with `just docs-html`; change the markdown and
/// rebuild, never the HTML.
///
/// No hash in its file name, so it keeps one address -
/// /assets/connecting-to-ldap.html - and a refresh of an open doc tab shows
/// the newest build. With the hash, every rebuild was a new file and an open
/// tab kept showing the old one.
const DOC_PAGE: Asset = asset!(
    "/assets/docs/connecting-to-ldap.html",
    AssetOptions::builder().with_hash_suffix(false)
);

const W: f64 = 1000.0;
const H: f64 = 400.0;
/// Columns: where the login starts, the middleman, the directory.
const AX: f64 = 10.0;
const AW: f64 = 220.0;
const BX: f64 = 290.0;
const BW: f64 = 360.0;
const CX: f64 = 720.0;
const CW: f64 = 270.0;
const BOX_H: f64 = 60.0;
/// Tops of the four rows; the last, Windows, stands apart.
const ROW: [f64; 4] = [60.0, 140.0, 220.0, 320.0];

/// A term in the diagram: link text's modal title, its explanation
/// (paragraphs split on a blank line) and its WhereToFind key ("" = none).
struct Term {
    title: &'static str,
    /// Its page: /home/connecting/<slug>.
    slug: &'static str,
    body: &'static str,
    place: &'static str,
}

const PAM: usize = 0;
const NSS: usize = 1;
const SSSD: usize = 2;
const CACHE: usize = 3;
const CHECKPW: usize = 4;
const BIND: usize = 5;
const SEARCH_SA: usize = 6;
const BIND_USER: usize = 7;
const OIDC: usize = 8;
const SAML: usize = 9;
const JOINED: usize = 10;
const DC: usize = 11;
const KERBEROS: usize = 12;
const NETLOGON: usize = 13;
const GPO: usize = 14;
const TALKS: usize = 15;
const AD: usize = 16;
const USERS: usize = 17;
const GROUPS: usize = 18;
const SVC: usize = 19;
const LOGIN: usize = 20;
const SSH: usize = 21;
const SUDO: usize = 22;
const SEARCHES: usize = 23;
const DIRECTORY: usize = 24;
const PAM_AUTH: usize = 25;
const PAM_ACCOUNT: usize = 26;
const PAM_SESSION: usize = 27;
const PAM_UNIX: usize = 28;
const PAM_SSS: usize = 29;
const ACCESS_RULES: usize = 30;
const BOUND: usize = 31;
const KEYCLOAK: usize = 32;
const SSO_SERVER: usize = 33;

/// Words in a term's own text that open another term, as
/// (the term whose text, the word, the term it opens). Only the word's
/// first whole-word use becomes a link.
const SUBLINKS: &[(usize, &str, usize)] = &[
    (PAM, "auth", PAM_AUTH),
    (PAM, "account", PAM_ACCOUNT),
    (PAM, "session", PAM_SESSION),
    (PAM, "pam_unix", PAM_UNIX),
    (PAM, "pam_sss", PAM_SSS),
    (SEARCHES, "access rules", ACCESS_RULES),
    (SEARCHES, "bound identity", BOUND),
];

const TERMS: [Term; 34] = [
    Term {
        title: "PAM: Pluggable Authentication Modules",
        slug: "pam",
        body: "The library Linux and Unix programs call to check who is logging in: login, sshd, sudo, su, the screen lock. Each program has its own file of module stacks - auth checks the password, account says whether the user may log in now, password changes it, session sets up the login.\n\nThe modules do the work. pam_unix checks /etc/shadow; pam_sss hands the check to SSSD, which asks the directory. A user from LDAP logs in because pam_sss is in the auth stack.",
        place: "pam",
    },
    Term {
        title: "NSS: Name Service Switch",
        slug: "nss",
        body: "The C library's lookup for users, groups and host names. Every getpwnam, id, ls -l and ps goes through it. /etc/nsswitch.conf lists the sources in order: passwd: files sss means local accounts first, then SSSD.\n\nNSS only answers who someone is - user id, groups, home, shell. It never checks a password; that is PAM.",
        place: "nss",
    },
    Term {
        title: "SSSD: System Security Services Daemon",
        slug: "sssd",
        body: "One daemon that answers both NSS and PAM from a directory - LDAP, Active Directory or FreeIPA. It keeps one connection to the server, caches what it reads, and can let users log in while the server is down.\n\nIt reads posixAccount and posixGroup entries, and checks passwords by binding as the user. It refuses to do that over an unencrypted connection: ldaps:// or StartTLS. The older, smaller alternative is nslcd.",
        place: "sssd",
    },
    Term {
        title: "Caches users",
        slug: "caches-users",
        body: "SSSD keeps the users and groups it has read in a local cache, so a lookup does not ask the server each time. Entries expire after a while and are read again.\n\nWith cache_credentials = True it also keeps a hash of each password that worked, so a user who logged in before can log in again while the server is unreachable. sss_cache -E empties the cache when a change in the directory must show at once.",
        place: "sssd",
    },
    Term {
        title: "Checks passwords",
        slug: "checks-passwords",
        body: "Linux never reads a password from the directory. SSSD takes the password typed at the login and tries it: a bind as the user's DN. The server answers success or invalidCredentials (49), and that is the answer to the login.\n\nSo the directory's access rules must let anonymous use userPassword for auth, and nobody needs to be able to read it.",
        place: "",
    },
    Term {
        title: "Bind",
        slug: "bind",
        body: "LDAP's login: the client sends a DN and a password (a simple bind) or a SASL mechanism, and the server answers with a result code - 0 for success, 49 (invalidCredentials) for a wrong DN or password. From then on the connection acts as that identity, and the access rules apply to it.\n\nA connection that never binds is anonymous. Systems that check passwords against LDAP do it by binding as the user and looking at the answer.",
        place: "bind",
    },
    Term {
        title: "Search as service account",
        slug: "search-as-service-account",
        body: "The first half of an application's login. It binds as its own account - such as cn=svc-glpi on this server - and searches under its base DN for the name typed, with a filter like (&(objectClass=inetOrgPerson)(uid=jdoe)). Exactly one entry must come back: that is the user's DN, plus the name, mail and groups the application wants.\n\nThe service account needs read access to users and groups, never to userPassword. Give every application its own.",
        place: "",
    },
    Term {
        title: "Bind as user",
        slug: "bind-as-user",
        body: "The second half. The application opens a new connection and binds as the DN it found, with the password typed. Success means the password is right; invalidCredentials (49) means it is not. The application then logs the user in to its own session; the password is not stored.\n\nAn application must refuse an empty password before binding: many servers treat a bind with a DN and no password as anonymous and answer success.",
        place: "",
    },
    Term {
        title: "OpenID Connect",
        slug: "openid-connect",
        body: "A login protocol on top of OAuth 2.0. The application sends the browser to the identity provider, such as Keycloak; the user logs in there; the provider sends back a signed ID token naming the user and, if asked, their groups. The application checks the signature and trusts it.\n\nThe application never sees the password and needs no LDAP connection of its own. Most current web applications support it.",
        place: "",
    },
    Term {
        title: "SAML",
        slug: "saml",
        body: "Security Assertion Markup Language 2.0, the older single sign-on standard. The identity provider sends a signed XML assertion through the browser to the application, which trusts it.\n\nSame idea as OpenID Connect, older and heavier; common in enterprise software.",
        place: "",
    },
    Term {
        title: "A domain-joined computer",
        slug: "domain-joined-computer",
        body: "A Windows computer with its own account in Active Directory. Joining gives it a machine password and a trust relationship with the domain controllers; from then on users can log in to it with their domain account, and group policy applies to it.\n\nLinux can join an Active Directory domain too, with realmd and SSSD.",
        place: "domain-joined",
    },
    Term {
        title: "Domain controller",
        slug: "domain-controller",
        body: "A Windows Server running Active Directory Domain Services. It holds a copy of the directory and answers LDAP, Kerberos and Netlogon for the domain; several of them replicate with each other.\n\nSamba 4 can be a domain controller as well. OpenLDAP cannot: it is only the LDAP part.",
        place: "",
    },
    Term {
        title: "Kerberos",
        slug: "kerberos",
        body: "Ticket-based authentication. A user proves their password once to the Key Distribution Center - on a domain controller - and gets a ticket-granting ticket; with it the computer asks for a ticket per service. No password crosses the network after that first step.\n\nEvery Windows domain login is a Kerberos exchange. Linux can use it too, through SSSD or kinit.",
        place: "kerberos",
    },
    Term {
        title: "Netlogon",
        slug: "netlogon",
        body: "A Windows service on domain controllers and member computers. It keeps the secure channel between a computer's account and the domain, finds domain controllers, and passes older NTLM logins on to them.\n\nOpenLDAP has nothing like it, which is one reason it cannot be a Windows domain on its own.",
        place: "",
    },
    Term {
        title: "Group policy",
        slug: "group-policy",
        body: "Active Directory's central settings: Group Policy Objects linked to the domain or to organisational units, applied to computers and users at start-up and login - password rules, security settings, software, scripts, drive mappings.\n\nThere is no LDAP-standard equivalent; on Linux such settings come from configuration management instead.",
        place: "group-policy",
    },
    Term {
        title: "The only one that talks LDAP",
        slug: "sso-server-talks-ldap",
        body: "With single sign-on, only the identity provider holds an LDAP connection. Keycloak's User federation > LDAP takes the connection URL, the bind DN of its service account, the users' DN and the attribute mappings; it searches and binds exactly as an application would.\n\nThe applications behind it trust Keycloak's tokens instead. One service account, one place for TLS, filters and group rules - and an LDAP problem shows in one place.",
        place: "",
    },
    Term {
        title: "Active Directory",
        slug: "active-directory",
        body: "Microsoft's directory service in Windows Server: an LDAP directory together with Kerberos, DNS and group policy. Users, groups and computers are its objects; logins use sAMAccountName or userPrincipalName, and memberOf is built in.\n\nApplications can use it as an ordinary LDAP server on ports 389 and 636. For Windows logins nothing but Active Directory - or Samba 4 acting as one - will do.",
        place: "",
    },
    Term {
        title: "Users",
        slug: "users",
        body: "Entries for people. For applications an inetOrgPerson: uid (the login name), cn, sn, mail and userPassword. For Unix logins add posixAccount: uidNumber, gidNumber, homeDirectory, loginShell.\n\nThe password is stored as a hash and checked by binding; no system should read it.",
        place: "",
    },
    Term {
        title: "Groups",
        slug: "groups",
        body: "Lists of users, used to decide who may log in or what they may do. Applications use groupOfNames, whose member values are full DNs; Unix uses posixGroup, with gidNumber and memberUid login names.\n\nWith the memberOf overlay the server also writes memberOf on each user, so an application can test membership in its login filter.",
        place: "",
    },
    Term {
        title: "Service accounts",
        slug: "service-accounts",
        body: "Accounts for programs rather than people - SSSD, GLPI, Keycloak - so they can search the directory. Usually a simpleSecurityObject with a cn and a userPassword, under a branch such as ou=services.\n\nGive each consumer its own, with read access to what it needs and none to userPassword. On this server: svc-glpi reads, admin writes for GUI tools.",
        place: "",
    },
    Term {
        title: "login",
        slug: "login",
        body: "The program behind a text-console login, started by getty on each virtual terminal; graphical logins (LightDM, GDM) do the same job. It asks for a name and a password and hands both to PAM, so with pam_sss in its stack a user from the directory can log in.\n\nBefore that, NSS must know the user: getent passwd <user> has to answer, or login refuses before any password is checked.",
        place: "login",
    },
    Term {
        title: "ssh",
        slug: "ssh",
        body: "Logins over the network go to sshd, which checks them through PAM like a console login. With PasswordAuthentication or KbdInteractiveAuthentication on, a directory user's password reaches SSSD and is checked by bind.\n\nKey logins skip the password. sshd can also take a user's public keys from the directory: AuthorizedKeysCommand sss_ssh_authorizedkeys reads the sshPublicKey attribute through SSSD.",
        place: "ssh",
    },
    Term {
        title: "sudo",
        slug: "sudo",
        body: "sudo asks for the user's own password through PAM, so a directory user's password is checked by bind like any login. Who may run what comes from the sudoers rules.\n\nThose rules can live in the directory too, as sudoRole entries (the sudo schema), read through SSSD's sudo provider - one place for every machine's rules instead of a sudoers file on each.",
        place: "sudo",
    },
    Term {
        title: "Searches",
        slug: "searches",
        body: "LDAP's read operation. A search names a base DN to start from, a scope - the base entry only, its children, or the whole subtree - a filter such as (&(objectClass=inetOrgPerson)(uid=jdoe)), and the attributes to return. The server answers with every matching entry the searcher may see, then a result code.\n\nThe access rules decide what comes back: an entry the bound identity may not read is simply left out, so an empty answer can mean no match or no right to see it.",
        place: "search",
    },
    Term {
        title: "The directory",
        slug: "the-directory",
        body: "A server that keeps entries - people, groups, service accounts - in a tree of names, such as uid=jdoe,ou=people,dc=example,dc=local, and answers LDAP: searches to read them, binds to check passwords, and changes. It is built for many reads and few writes, and every system that speaks LDAP can use it.\n\nHere it is OpenLDAP's slapd, listening on 127.0.0.1. Active Directory is Microsoft's directory, which adds Kerberos and group policy for Windows.",
        place: "slapd",
    },
    Term {
        title: "auth: the stack that checks who you are",
        slug: "pam-auth",
        body: "The first stack PAM runs at a login. It proves the user is who they claim, normally by asking for the password and checking it. Each line is a module with a control flag - required, requisite, sufficient, optional, or the bracketed form such as [success=1 default=ignore] - and the flags decide which module's answer counts.\n\nA machine with directory users typically runs pam_unix first and pam_sss after it: a local password is tried first, then the directory. use_first_pass on the pam_sss line makes it reuse the password already typed, so the user is asked once.",
        place: "pam",
    },
    Term {
        title: "account: the stack that says whether you may log in now",
        slug: "pam-account",
        body: "Runs after auth succeeded, and asks a different question: the password was right, but may this user log in, here, now? It checks expiry, a locked or disabled account, allowed hosts or hours - never the password.\n\npam_unix reads the expiry fields in /etc/shadow; pam_sss asks SSSD, which applies its access_provider - for LDAP an ldap_access_filter, or the server's password policy. A user refused here typed a correct password and is still turned away. pam_sss answers user unknown for local accounts, which is why its line ignores that answer: [default=bad success=ok user_unknown=ignore].",
        place: "pam",
    },
    Term {
        title: "session: the stack that sets up the login",
        slug: "pam-session",
        body: "Runs once the user is in, at the start of the login and again at its end. It checks nothing; it prepares what the session needs - resource limits (pam_limits), environment variables (pam_env), the systemd user session (pam_systemd), the login record.\n\nFor directory users one module matters most: pam_mkhomedir. The account exists in LDAP, but no home directory exists on this machine until the first login creates it - without it that login lands in / or fails.",
        place: "pam",
    },
    Term {
        title: "pam_unix: the local password module",
        slug: "pam-unix",
        body: "The traditional module, on every Linux system. In auth it checks the typed password against the hash in /etc/shadow; in account it reads the expiry fields there; in password it writes the new hash.\n\nIt only knows passwords in /etc/shadow. A directory user has no line there, so pam_unix fails for them and the next module, pam_sss, gets its turn. Local accounts such as root keep working through pam_unix even when the directory is down.",
        place: "pam",
    },
    Term {
        title: "pam_sss: the SSSD module",
        slug: "pam-sss",
        body: "The client half of SSSD inside PAM. It passes the user name and password to the sssd daemon over a local socket, /var/lib/sss/pipes/pam, and SSSD does the work: a bind as the user's DN to check the password, or - when the server is down and cache_credentials is on - a check against its cached hash.\n\nIn account it asks SSSD whether access is allowed; in password it changes the password in the directory. For a user SSSD does not know it answers user unknown, and the stack moves on.",
        place: "pam",
    },
    Term {
        title: "Access rules",
        slug: "access-rules",
        body: "The olcAccess lines on each database say who may do what. Each line reads to <what> by <who> <access> [by <who> <access> ...]: the what is entries (by dn, filter or attribute), the who an identity - anonymous, self, users (anyone logged in), a dn, a group's members. slapd takes the first line whose what matches, then within it the first by that matches the requester. What no line grants is refused. The rules of the frontend database ({-1}) are tried after a database's own. A database with no rules at all lets anyone read and only the root dn write, and the root dn is never checked against any rule.\n\nThe access levels build on each other: none, disclose, auth, compare, search, read, write, manage - each includes the ones before it.\n\nA search is checked in steps (slapd.access(5)). The searcher needs search on the entry pseudo-attribute of the base DN; without even disclose there, the answer is noSuchObject, as if the base did not exist. For each entry in scope it needs search on every attribute the filter uses - a filter term on an attribute it may not search counts as no match. A matching entry comes back only with read on its entry pseudo-attribute, and then only the attributes it may read, value by value. Nothing says something was held back: missing entries and missing attributes are simply absent.\n\nSo a search's answer depends on who asks. The usual shape: to attrs=userPassword by self write by anonymous auth by * none - a password is usable for a bind but readable by no one - then a service account given read on the users it must find, and users read on themselves. Test what an identity sees with ldapsearch -D <its dn> -W, or with slapacl without a running server.",
        place: "olcaccess",
    },
    Term {
        title: "The bound identity",
        slug: "bound-identity",
        body: "Who a connection is to the server: the identity its last successful bind set. After a simple bind it is the DN given, such as uid=jdoe,ou=people,dc=example,dc=local. After a SASL bind it is the mechanism's user mapped to a DN - EXTERNAL over ldapi:// as root becomes gidNumber=0+uidNumber=0,cn=peercred,cn=external,cn=auth. A connection that never bound, or whose last bind failed, is anonymous.\n\nEvery access rule is judged against it: the by clauses of olcAccess - self, users, anonymous, dn=..., group=... - match the bound identity, not the person at the keyboard. ldapwhoami shows it; it prints anonymous when there is none.",
        place: "bind",
    },
    Term {
        title: "Keycloak",
        slug: "keycloak",
        body: "An open-source identity provider from Red Hat, also sold as the Red Hat build of Keycloak. Applications send their users to it to log in, and it hands back an OpenID Connect or SAML token naming the user. It is a Java program, so it runs on Linux, on Windows or in a container.\n\nIts users come from its own database or from a directory: User federation > LDAP connects it to OpenLDAP, 389 DS or Active Directory, with a service account, the users' DN and mappers for attributes and groups. It can import the users or look them up at each login, and it adds MFA, password rules and brute-force protection in front of the directory.",
        place: "keycloak",
    },
    Term {
        title: "SSO server: the identity provider",
        slug: "sso-server",
        body: "The server that does single sign-on, also called the identity provider (IdP): the one place users log in. An application whose user is not logged in sends the browser there; the SSO server checks the password against LDAP - a search, then a bind - and sends the browser back with a signed token naming the user and their groups. The next application gets the same user without a second password, from the SSO server's own session.\n\nKeycloak, Authentik, Authelia, Dex, LemonLDAP::NG, Shibboleth and Apereo CAS read their users from LDAP; AD FS and Entra ID from Active Directory. Applications speak to it in OpenID Connect or SAML and never see the directory or the password.",
        place: "sso-server",
    },
];

/// One run of words in a box: plain, or a term link.
type Seg = (&'static str, Option<usize>);

/// A box like diagram::Node, but its title and lines are runs of words,
/// any of which can be a term that opens its own modal.
#[component]
fn TermNode(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    title: Vec<Seg>,
    lines: Vec<Vec<Seg>>,
    onpick: EventHandler<usize>,
) -> Element {
    rsx! {
        rect {
            x: "{x}", y: "{y}", width: "{w}", height: "{h}", rx: "8",
            class: "fill-base-100 stroke-base-content/30",
            stroke_width: "1",
        }
        text { x: "{x + 10.0}", y: "{y + 22.0}", font_size: "13", font_weight: "600", class: "text-red-orange", fill: "currentColor",
            for (k , (words , term)) in title.into_iter().enumerate() {
                match term {
                    Some(t) => rsx! {
                        tspan { key: "{k}", class: "cursor-pointer fill-primary underline",
                            onclick: move |e: Event<MouseData>| { e.stop_propagation(); onpick.call(t) },
                            "{words}"
                        }
                    },
                    None => rsx! { tspan { key: "{k}", "{words}" } },
                }
            }
        }
        for (j , line) in lines.into_iter().enumerate() {
            text { key: "{j}", x: "{x + 10.0}", y: "{y + 42.0 + j as f64 * 17.0}", font_size: "12", class: "fill-base-content/80",
                for (k , (words , term)) in line.into_iter().enumerate() {
                    match term {
                        Some(t) => rsx! {
                            tspan { key: "{k}", class: "cursor-pointer fill-primary underline",
                                onclick: move |e: Event<MouseData>| { e.stop_propagation(); onpick.call(t) },
                                "{words}"
                            }
                        },
                        None => rsx! { tspan { key: "{k}", "{words}" } },
                    }
                }
            }
        }
    }
}

/// A column heading like diagram::Label, with term links among its words.
#[component]
fn TermLabel(x: f64, y: f64, words: Vec<Seg>, onpick: EventHandler<usize>) -> Element {
    rsx! {
        text { x: "{x}", y: "{y}", font_size: "11.5", class: "fill-base-content/70",
            for (k , (w , term)) in words.into_iter().enumerate() {
                match term {
                    Some(t) => rsx! {
                        tspan { key: "{k}", class: "cursor-pointer fill-primary underline",
                            onclick: move |e: Event<MouseData>| { e.stop_propagation(); onpick.call(t) },
                            "{w}"
                        }
                    },
                    None => rsx! { tspan { key: "{k}", "{w}" } },
                }
            }
        }
    }
}

/// Whether `word` occurs in `text` at byte `at` as a whole word.
fn whole_word(text: &str, at: usize, word: &str) -> bool {
    let before = text[..at].chars().next_back();
    let after = text[at + word.len()..].chars().next();
    let edge = |c: Option<char>| c.is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
    edge(before) && edge(after)
}

/// A term's text in paragraphs, the words SUBLINKS names for it as links
/// - each word's first whole-word use only.
fn term_runs(t: usize) -> Vec<Vec<(String, Option<usize>)>> {
    let mut left: Vec<(&str, usize)> = SUBLINKS
        .iter()
        .filter(|l| l.0 == t)
        .map(|l| (l.1, l.2))
        .collect();
    let mut paras = Vec::new();
    for para in TERMS[t]
        .body
        .split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        let mut runs = Vec::new();
        let mut rest = para;
        loop {
            // The earliest whole-word use of any word still to link.
            let next = left
                .iter()
                .enumerate()
                .filter_map(|(k, (w, to))| {
                    rest.match_indices(w)
                        .find(|(at, _)| whole_word(rest, *at, w))
                        .map(|(at, _)| (at, k, *w, *to))
                })
                .min_by_key(|m| m.0);
            let Some((at, k, w, to)) = next else {
                runs.push((rest.to_string(), None));
                break;
            };
            if at > 0 {
                runs.push((rest[..at].to_string(), None));
            }
            runs.push((w.to_string(), Some(to)));
            rest = &rest[at + w.len()..];
            left.remove(k);
        }
        paras.push(runs);
    }
    paras
}

/// The page of term `t`.
fn term_route(t: usize) -> Route {
    Route::ConnectingPage {
        page: TERMS[t].slug.into(),
    }
}

/// A term's text, its linked words going to their own page.
#[component]
fn TermBody(t: usize) -> Element {
    rsx! {
        for (i , runs) in term_runs(t).into_iter().enumerate() {
            p { key: "{i}", class: if i == 0 { "text-sm leading-relaxed text-base-content/80" } else { INFO_PARA_CLASS },
                for (k , (words , to)) in runs.into_iter().enumerate() {
                    match to {
                        Some(to) => rsx! {
                            Link { key: "{k}", class: "link link-primary", to: term_route(to), "{words}" }
                        },
                        None => rsx! { span { key: "{k}", "{words}" } },
                    }
                }
            }
        }
    }
}

/// The four ways in, drawn: every login reaches the directory through a
/// middleman, and Windows goes to Active Directory instead. The technical
/// words are links, each to its own page. Inside an svg a router Link would
/// be an HTML <a> the svg ignores, so a click navigates instead.
#[component]
fn DiagramBody() -> Element {
    let mid = |i: usize| ROW[i] + BOX_H / 2.0;
    let nav = navigator();
    let pick = move |t: usize| {
        nav.push(term_route(t));
    };
    rsx! {
            p { class: "mb-3 text-sm text-base-content/80",
                "Nothing logs in to LDAP directly. A system in between searches the directory for the user and checks the password with a bind. Windows is the exception: it logs in against Active Directory, which OpenLDAP cannot stand in for. The underlined words open what they mean."
            }
            div { class: "mx-auto w-full", style: "max-width: calc((100vh - 13rem) * {W} / {H})",
                svg {
                    view_box: "0 0 {W} {H}",
                    class: "block h-auto w-full",
                    role: "img",
                    "aria-label": "Linux logins, login screens and single sign-on apps reach OpenLDAP through SSSD, the application, or an SSO server; Windows logins go through a domain controller to Active Directory",
                    Label { x: AX, y: 40.0, text: "Where the login starts" }
                    TermLabel { x: BX, y: 40.0, onpick: pick,
                        words: vec![("The middleman: ", None), ("searches", Some(SEARCHES)), (", then ", None), ("binds", Some(BIND))],
                    }
                    TermLabel { x: CX, y: 40.0, onpick: pick, words: vec![("The directory", Some(DIRECTORY))] }
                    TermNode { x: AX, y: ROW[0], w: AW, h: BOX_H, onpick: pick,
                        title: vec![("Linux login", None)],
                        lines: vec![vec![("login", Some(LOGIN)), (", ", None), ("ssh", Some(SSH)), (", ", None), ("sudo", Some(SUDO))]],
                    }
                    Node { x: AX, y: ROW[1], w: AW, h: BOX_H, title: "Login screen", lines: vec!["GLPI, Grafana, Nextcloud"] }
                    TermNode { x: AX, y: ROW[2], w: AW, h: BOX_H, onpick: pick,
                        title: vec![("Single sign-on apps", None)],
                        lines: vec![vec![("OpenID Connect", Some(OIDC)), (", ", None), ("SAML", Some(SAML))]],
                    }
                    TermNode { x: AX, y: ROW[3], w: AW, h: BOX_H, onpick: pick,
                        title: vec![("Windows login", None)],
                        lines: vec![vec![("a domain-joined computer", Some(JOINED))]],
                    }
                    TermNode { x: BX, y: ROW[0], w: BW, h: BOX_H, onpick: pick,
                        title: vec![("PAM", Some(PAM)), (" and ", None), ("NSS", Some(NSS)), (", via ", None), ("SSSD", Some(SSSD))],
                        lines: vec![vec![("caches users", Some(CACHE)), (", ", None), ("checks passwords", Some(CHECKPW)), (" by ", None), ("bind", Some(BIND))]],
                    }
                    TermNode { x: BX, y: ROW[1], w: BW, h: BOX_H, onpick: pick,
                        title: vec![("The application itself", None)],
                        lines: vec![vec![("search as service account", Some(SEARCH_SA)), (", ", None), ("bind as user", Some(BIND_USER))]],
                    }
                    TermNode { x: BX, y: ROW[2], w: BW, h: BOX_H, onpick: pick,
                        title: vec![("Keycloak", Some(KEYCLOAK)), (" or another ", None), ("SSO server", Some(SSO_SERVER))],
                        lines: vec![vec![("the only one that talks LDAP", Some(TALKS))]],
                    }
                    TermNode { x: BX, y: ROW[3], w: BW, h: BOX_H, onpick: pick,
                        title: vec![("Domain controller", Some(DC))],
                        lines: vec![vec![("Kerberos", Some(KERBEROS)), (", ", None), ("Netlogon", Some(NETLOGON)), (", ", None), ("group policy", Some(GPO))]],
                    }
                    TermNode { x: CX, y: ROW[0], w: CW, h: ROW[2] + BOX_H - ROW[0], onpick: pick,
                        title: vec![("OpenLDAP", None)],
                        lines: vec![
                            vec![("users", Some(USERS)), (", ", None), ("groups", Some(GROUPS)), (",", None)],
                            vec![("service accounts", Some(SVC))],
                        ],
                    }
                    TermNode { x: CX, y: ROW[3], w: CW, h: BOX_H, onpick: pick,
                        title: vec![("Active Directory", Some(AD))],
                        lines: vec![vec![("not OpenLDAP", None)]],
                    }
                    for i in 0..4 {
                        g { key: "w{i}",
                            Wire { points: vec![(AX + AW, mid(i)), (BX - 2.0, mid(i))], dir: 'r' }
                            Wire { points: vec![(BX + BW, mid(i)), (CX - 2.0, mid(i))], dir: 'r' }
                        }
                    }
                }
            }
            p { class: INFO_PARA_CLASS,
                "Each middleman does two jobs: identity - a search for the user's name, groups and attributes, usually as its own service account - and authentication - a bind as the user's DN with the password typed. The password is never read from the directory."
            }
    }
}

const DIAGRAM_TITLE: &str = "Every login reaches the directory through a middleman";

/// /home/connecting/:page - the diagram ("diagram") or one of its terms,
/// what their modals showed at the top of the page.
#[component]
pub fn ConnectingPage(page: String) -> Element {
    let term = TERMS.iter().position(|t| t.slug == page);
    let title = match term {
        Some(t) => TERMS[t].title,
        None if page == "diagram" => DIAGRAM_TITLE,
        None => return rsx! { p { "No such page: {page}" } },
    };
    rsx! {
        div { class: "mb-4 flex flex-wrap items-baseline gap-3",
            Link { class: "link link-primary text-sm", to: Route::Home {}, "Home" }
            span { class: "text-base-content/50", "/" }
            Link { class: "link link-primary text-sm", to: Route::HomeTopic { topic: "connecting".into() }, "Connecting" }
            if term.is_some() {
                span { class: "text-base-content/50", "/" }
                Link { class: "link link-primary text-sm", to: Route::ConnectingPage { page: "diagram".into() }, "diagram" }
            }
            span { class: "text-base-content/50", "/" }
            h1 { class: "text-2xl font-semibold", "{title}" }
        }
        match term {
            Some(t) => rsx! {
                div { class: "max-w-5xl",
                    TermBody { t }
                    WhereToFind { topic: TERMS[t].place }
                }
            },
            None => rsx! { DiagramBody {} },
        }
    }
}

/// The "middleman" link's modal on Home's Connecting tile.
const MIDDLEMAN: &str = "The middleman is whatever sits between the person logging in and the directory. Nobody talks LDAP themselves: they type a name and password into a login prompt, a web page or an app, and that program asks the directory.";

/// The "nslcd" link's modal, in the middleman modal and the tile's table.
const NSLCD: &str = "nslcd is the daemon of nss-pam-ldapd: a small service that answers NSS and PAM from one LDAP server. NSS's ldap module asks it for users and groups (posixAccount and posixGroup entries); PAM's pam_ldap asks it to check a password, which it does by binding as the user.\n\nIt has no cache: while the server is down, directory users are unknown to the machine. SSSD does the same job with a cache, Kerberos and Active Directory; nslcd is the choice for a small server on plain LDAP.";

/// A link to the nslcd modal, inside running text.
#[component]
fn NslcdLink() -> Element {
    rsx! {
        InfoButton { title: "nslcd (nss-pam-ldapd)", label: "nslcd", wide: true,
            body: NSLCD.to_string(),
            WhereToFind { topic: "nslcd" }
        }
    }
}

#[component]
pub(super) fn ConnectingTile() -> Element {
    let body = rsx! {
        div { class: "grid gap-x-8 lg:grid-cols-2",
            div {
                h4 { class: "text-sm font-semibold", "Two jobs" }
                p { class: INFO_PARA_CLASS,
                    "Every system that uses a directory asks it two things. Identity: who is jdoe - user id, groups, home directory, mail? That is a search. Authentication: is the password right? That is a bind as jdoe's DN with the password typed; the directory never hands a password out."
                }
                h4 { class: "mt-4 text-sm font-semibold", "Search then bind" }
                p { class: INFO_PARA_CLASS,
                    "Almost every application logs users in the same way: it binds as its own service account, searches for the user (such as (uid=jdoe)) to find the DN, then binds again as that DN with the password. Success means the password is right; result code 49 (invalidCredentials) means it is not. Who may log in is usually a group, checked with memberOf or a search of the group."
                }
            }
            div {
                h4 { class: "text-sm font-semibold", "By system" }
                table { class: "table table-sm mt-1 text-sm",
                    tbody {
                        tr {
                            td { class: "align-top font-medium", "Linux" }
                            td { class: "align-top text-base-content/80", "NSS and PAM ask SSSD (or "
                                NslcdLink {}
                                "), which reads posixAccount and posixGroup entries and checks passwords by bind - over TLS only." }
                        }
                        tr {
                            td { class: "align-top font-medium", "Applications" }
                            td { class: "align-top text-base-content/80", "search then bind, each with its own read-only service account: GLPI, Grafana, Nextcloud, Apache httpd." }
                        }
                        tr {
                            td { class: "align-top font-medium", "Single sign-on" }
                            td { class: "align-top text-base-content/80", "Keycloak or another SSO server talks LDAP; the applications behind it trust its OpenID Connect or SAML tokens." }
                        }
                        tr {
                            td { class: "align-top font-medium", "Windows" }
                            td { class: "align-top text-base-content/80", "logs in against Active Directory with Kerberos. OpenLDAP alone cannot be a Windows domain; applications on Windows can still use it." }
                        }
                    }
                }
                p { class: INFO_PARA_CLASS,
                    a { class: "link link-primary", href: "{DOC_PAGE}", target: "_blank", rel: "noopener noreferrer",
                        "Connecting to LDAP: the full doc, with setup per system, the attributes, access rules and pitfalls"
                    }
                }
            }
        }
    };
    rsx! {
        div { class: "card max-w-xl bg-base-100 shadow",
            div { class: "card-body",
                div { class: "flex items-center gap-2",
                    Link { class: "card-title link link-primary", to: Route::HomeTopic { topic: "connecting".into() }, "Connecting" }
                    InfoButton { title: "Connecting to LDAP", wide: true, {body} }
                }
                p { class: "text-sm text-base-content/80",
                    "How operating systems and applications reach the directory: a "
                    InfoButton { title: "The middleman", label: "middleman", wide: true,
                        body: MIDDLEMAN.to_string(),
                        p { class: INFO_PARA_CLASS,
                            "On Linux it is SSSD or "
                            NslcdLink {}
                            ", behind PAM and NSS. For a web application such as GLPI or Grafana it is the application itself. With single sign-on it is the SSO server, such as Keycloak, and the applications behind it never see the directory. For a Windows login it is a domain controller, against Active Directory rather than OpenLDAP."
                        }
                        p { class: INFO_PARA_CLASS,
                            "Each one does the same two jobs: it searches the directory for the user, usually as its own service account, to find the entry and its groups; then it binds as that entry with the password typed. A successful bind means the password is right. The directory never hands the password out."
                        }
                        WhereToFind { topic: "middleman" }
                    }
                    " searches for the user and checks the password with a bind. "
                    Link { class: "link link-primary", to: Route::ConnectingPage { page: "diagram".into() }, "diagram" }
                    " · "
                    a { class: "link link-primary", href: "{DOC_PAGE}", target: "_blank", rel: "noopener noreferrer",
                        "the Connecting to LDAP doc"
                    }
                }
            }
        }
    }
}
