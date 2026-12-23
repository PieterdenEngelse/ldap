//! The "diagram" link on the four OS pages: Identification and
//! Authentication, each for Linux and Windows. Each opens a modal with one
//! flow drawing built from diagram.rs. They describe the same options as
//! identification.rs and authentication_os.rs; change them together.
use super::diagram::{Hotspot, Label, Node, Wire};
use super::tile::{H4, PRE};
use crate::components::{InfoButton, WhereToFind, INFO_PARA_CLASS};
use dioxus::prelude::*;

const NOTE: &str = "mb-3 text-sm text-base-content/80";

/// The PAM link's modal, in the Linux authentication drawing: its first
/// paragraph is markup (PamModal), for the link on the session stack.
/// Its second paragraph is markup too, for the /etc/shadow link; this is
/// the text after the link.
const PAM_2: &str = " for local accounts; pam_sss hands the check to SSSD, pam_ldap to nslcd, pam_winbind to winbindd, and each of those asks the directory. A user from LDAP can log in because one of them is in the auth stack.";

/// The modules link's modal, inside the PAM modal.
const MODULES_1: &str = "A PAM module is a small shared library - pam_unix.so, pam_sss.so - that answers one question in one way. PAM itself decides nothing: a program's file in /etc/pam.d lists modules per stack, one per line, and PAM calls them top to bottom. Each line is: stack, control, module, arguments. The control says what the module's answer means for the whole stack.";
const MODULES_EXAMPLE: &str = "# /etc/pam.d/common-auth, Debian with SSSD
auth  [success=2 default=ignore]  pam_unix.so nullok
auth  [success=1 default=ignore]  pam_sss.so use_first_pass
auth  requisite                   pam_deny.so
auth  required                    pam_permit.so

jdoe, a local account:  pam_unix says yes -> skip 2 lines -> pam_permit: in
jdoe, from LDAP:        pam_unix fails, ignored -> pam_sss asks SSSD,
                        yes -> skip 1 line -> pam_permit: in
wrong password:         both fail -> pam_deny: refused at once";
const MODULES_2: &str = "The controls: required - must succeed, but the rest still runs, so a failure does not tell an attacker which module refused; requisite - must succeed, and a failure stops at once; sufficient - a success ends the stack with yes, if nothing required failed before it; optional - counts only when it is the only module. The bracket form [success=N default=ignore] says per answer what to do, here: skip N lines. use_first_pass tells pam_sss to reuse the password pam_unix already asked for instead of prompting again.";

/// The /etc/shadow link's modal, inside the PAM modal.
const SHADOW_1: &str = "The file that holds the password hashes of the machine's local accounts, one line per account. /etc/passwd has the rest of the account - uid, home, shell - and every program may read it; /etc/shadow is readable by root only, so nobody can copy the hashes and guess at them offline.";
const SHADOW_FIELDS: &str = "jdoe:$y$j9T$Fq2...$Kx8...:20444:0:99999:7:::
|    |                    |     | |     |||
|    |                    |     | |     ||account expires, days since 1970 (empty: never)
|    |                    |     | |     |days after expiry it still works (empty: no limit)
|    |                    |     | |     warn this many days before
|    |                    |     | max days between changes
|    |                    |     min days between changes
|    |                    last change, days since 1 Jan 1970
|    hash: $y$ yescrypt, $6$ SHA-512; ! or * = no password login
login name";
const SHADOW_2: &str = "pam_unix checks a login by hashing the typed password with the salt from this line and comparing; in the account stack it reads the expiry fields. A directory user has no line here - their hash is userPassword on their LDAP entry, and the directory checks it at the bind - so pam_unix fails for them and the next module gets its turn. root and the other local accounts keep working through this file when the directory is down.";

/// The session link's modal, inside the PAM modal.
const SESSION_1: &str = "The session stack runs after the password was accepted (auth) and the account allowed in (account), just before the user's shell or desktop starts - and once more at logout, to clean up. It checks nothing; it prepares the machine for this user.";
const SESSION_2: &str = "A directory user matters here most: the account exists in LDAP, but on this machine there is no home directory yet, no runtime directory, no Kerberos ticket. The session modules make them. A failing optional module does not stop the login; a failing required one does.";
const SESSION_STACK: &str = "# /etc/pam.d/common-session (Debian, Ubuntu)
session required  pam_unix.so
session optional  pam_mkhomedir.so skel=/etc/skel umask=0077
session optional  pam_sss.so
session optional  pam_systemd.so
session required  pam_limits.so";
const SESSION_EXAMPLE: &str = "jdoe, an LDAP user, logs in with ssh to a server for the first time:

auth      pam_sss: SSSD binds to LDAP as jdoe - password right
account   pam_sss: account not locked or expired - allowed
session   pam_unix: login written to the journal
          pam_mkhomedir: /home/jdoe made from /etc/skel
          pam_sss: SSSD stores jdoe's Kerberos ticket, if any
          pam_systemd: logind opens session 12, makes /run/user/10001
          pam_limits: /etc/security/limits.conf applied (open files...)
          -> jdoe's shell starts in /home/jdoe

logout    pam_systemd: session 12 closed, /run/user/10001 removed";
const SESSION_HOME: &str = "Turning on pam_mkhomedir: NixOS security.pam.services.sshd.makeHomeDir = true; Debian and Ubuntu pam-auth-update --enable mkhomedir; Fedora and RHEL authselect enable-feature with-mkhomedir (pam_oddjob_mkhomedir).";

#[component]
fn PamModal() -> Element {
    rsx! {
        div { class: "max-w-3xl",
            p { class: "text-sm leading-relaxed text-base-content/80",
                "Pluggable Authentication Modules: the library Linux and Unix programs call to check who is logging in - login, sshd, sudo, su, the screen lock. Each program has its own file in /etc/pam.d with module stacks: auth checks the password, account says whether the user may log in now, password changes it, "
                InfoButton { title: "The session stack: setting up the login", label: "session sets up the login", wide: true,
                    div { class: "max-w-3xl",
                        p { class: "text-sm leading-relaxed text-base-content/80", "{SESSION_1}" }
                        p { class: INFO_PARA_CLASS, "{SESSION_2}" }
                        h4 { class: "{H4} mt-4", "The stack" }
                        pre { class: PRE, "{SESSION_STACK}" }
                        h4 { class: "{H4} mt-4", "Example: a first login" }
                        pre { class: PRE, "{SESSION_EXAMPLE}" }
                        p { class: INFO_PARA_CLASS, "{SESSION_HOME}" }
                    }
                }
                "."
            }
            p { class: INFO_PARA_CLASS,
                "The "
                InfoButton { title: "PAM modules: the pieces of a stack", label: "modules", wide: true,
                    div { class: "max-w-3xl",
                        p { class: "text-sm leading-relaxed text-base-content/80", "{MODULES_1}" }
                        h4 { class: "{H4} mt-4", "One stack, line by line" }
                        pre { class: PRE, "{MODULES_EXAMPLE}" }
                        p { class: INFO_PARA_CLASS, "{MODULES_2}" }
                    }
                    WhereToFind { topic: "pam-modules" }
                }
                " do the work. pam_unix checks "
                InfoButton { title: "/etc/shadow: the local password hashes", label: "/etc/shadow", wide: true,
                    div { class: "max-w-3xl",
                        p { class: "text-sm leading-relaxed text-base-content/80", "{SHADOW_1}" }
                        h4 { class: "{H4} mt-4", "One line, field by field" }
                        pre { class: PRE, "{SHADOW_FIELDS}" }
                        p { class: INFO_PARA_CLASS, "{SHADOW_2}" }
                    }
                    WhereToFind { topic: "shadow" }
                }
                "{PAM_2}"
            }
        }
    }
}

/// `kind` is "identification" or "authentication"; `os` "linux" or
/// "windows". Anything else draws nothing.
#[component]
pub fn OsDiagram(kind: &'static str, os: String) -> Element {
    let (title, note, drawing) = match (kind, os.as_str()) {
        ("identification", "linux") => (
            "How Linux finds out who an account is",
            "A program asks NSS who uid 1000 or jdoe is. NSS tries the local files first, then the module for the directory, which asks its daemon. Only who the account is comes back; no password is checked here.",
            rsx! { IdLinux {} },
        ),
        ("identification", "windows") => (
            "How Windows finds out who an account is",
            "At logon the LSA works out whose account this is and builds the access token: the user's SID and the SIDs of its groups. A domain account's SIDs come from the domain controller, a local account's from the machine's own database. No password check is drawn here.",
            rsx! { IdWindows {} },
        ),
        ("authentication", "linux") => (
            "How Linux checks a login against a directory",
            "A login program asks PAM whether the password is right. The directory's PAM module hands it to its daemon, which checks it one of three ways. Who the account is was settled by NSS, on the Identification page.",
            rsx! { AuthLinux {} },
        ),
        ("authentication", "windows") => (
            "How Windows checks a login against a directory",
            "The login screen's credential provider passes the password to the LSA, which checks it in one of three places. Only the first gives a real domain login; the other two end in a local account.",
            rsx! { AuthWindows {} },
        ),
        _ => return rsx! {},
    };
    rsx! {
        InfoButton { title, label: "diagram", wide: true,
            p { class: NOTE, "{note}" }
            div { class: "w-full", {drawing} }
        }
    }
}

/// The svg frame every drawing shares: as wide as the modal, never so tall
/// that the modal scrolls. The width is capped rather than the height, so
/// the wrapper is exactly the drawing's size and `overlay` hotspots stay
/// over their text.
#[component]
fn Frame(
    w: f64,
    h: f64,
    label: &'static str,
    children: Element,
    #[props(default)] overlay: Option<Element>,
) -> Element {
    rsx! {
        div { class: "relative mx-auto w-full", style: "max-width: calc((100vh - 13rem) * {w} / {h})",
            svg {
                view_box: "0 0 {w} {h}",
                class: "block h-auto w-full",
                role: "img",
                "aria-label": label,
                {children}
            }
            if let Some(o) = overlay {
                {o}
            }
        }
    }
}

#[component]
fn IdLinux() -> Element {
    rsx! {
        Frame { w: 1200.0, h: 340.0,
            label: "A program asks NSS; NSS reads the local files, then an NSS module that asks sssd, nslcd or winbindd, which searches the directory; the answer is uid, groups, home and shell",
            Node { x: 10.0, y: 140.0, w: 170.0, h: 100.0, title: "Program",
                lines: vec!["ls -l, id, ps, login", "who is uid 1000?", "who is jdoe?"],
            }
            Wire { points: vec![(180.0, 190.0), (213.0, 190.0)], dir: 'r' }
            Node { x: 215.0, y: 140.0, w: 200.0, h: 100.0, title: "NSS (glibc)",
                lines: vec!["getpwnam, getgrnam", "reads /etc/nsswitch.conf:", "passwd: files sss"],
            }
            Wire { points: vec![(415.0, 190.0), (440.0, 190.0), (440.0, 75.0), (468.0, 75.0)], dir: 'r' }
            Wire { points: vec![(440.0, 190.0), (468.0, 190.0)], dir: 'r' }
            Node { x: 470.0, y: 30.0, w: 215.0, h: 90.0, title: "1. Local files",
                lines: vec!["/etc/passwd, /etc/group", "a local account ends here"],
            }
            Node { x: 470.0, y: 140.0, w: 215.0, h: 100.0, title: "2. NSS module",
                lines: vec!["libnss_sss, libnss_ldap", "or libnss_winbind: asks", "its daemon on a socket"],
            }
            Wire { points: vec![(685.0, 190.0), (738.0, 190.0)], dir: 'r' }
            Node { x: 740.0, y: 140.0, w: 200.0, h: 100.0, title: "Daemon",
                lines: vec!["sssd, nslcd or winbindd", "searches as its service", "account; sssd caches"],
            }
            Wire { points: vec![(940.0, 190.0), (988.0, 190.0)], dir: 'r' }
            Node { x: 990.0, y: 140.0, w: 200.0, h: 100.0, title: "Directory",
                lines: vec!["LDAP: posixAccount and", "posixGroup entries", "AD: SID mapped to a uid"],
            }
            Wire { points: vec![(1090.0, 240.0), (1090.0, 300.0), (95.0, 300.0), (95.0, 242.0)], dir: 'u' }
            Label { x: 640.0, y: 292.0, middle: true,
                text: "the answer: uid, name, primary gid, home, shell, groups - no password is checked",
            }
        }
    }
}

#[component]
fn IdWindows() -> Element {
    rsx! {
        Frame { w: 1200.0, h: 340.0,
            label: "At logon the LSA gets the account from a domain controller or the local SAM database and builds an access token of SIDs, which every access is checked against",
            Node { x: 10.0, y: 140.0, w: 170.0, h: 100.0, title: "Logon",
                lines: vec!["a user signs in,", "or a service starts"],
            }
            Wire { points: vec![(180.0, 190.0), (213.0, 190.0)], dir: 'r' }
            Node { x: 215.0, y: 140.0, w: 200.0, h: 100.0, title: "LSA (lsass.exe)",
                lines: vec!["looks the account up", "and builds its token"],
            }
            Wire { points: vec![(415.0, 190.0), (440.0, 190.0), (440.0, 75.0), (468.0, 75.0)], dir: 'r' }
            Wire { points: vec![(440.0, 190.0), (440.0, 230.0), (468.0, 230.0)], dir: 'r' }
            Node { x: 470.0, y: 20.0, w: 250.0, h: 110.0, title: "Domain account",
                lines: vec!["domain controller: AD or", "Samba AD; the Kerberos ticket", "carries SID and groups (PAC)"],
            }
            Node { x: 470.0, y: 175.0, w: 250.0, h: 110.0, title: "Local account (SAM)",
                lines: vec!["the machine's own database;", "credential providers and", "ksetup map users onto these"],
            }
            Wire { points: vec![(720.0, 75.0), (745.0, 75.0), (745.0, 190.0), (773.0, 190.0)], dir: 'r' }
            Wire { points: vec![(720.0, 230.0), (745.0, 230.0), (745.0, 190.0), (773.0, 190.0)], dir: 'r' }
            Node { x: 775.0, y: 140.0, w: 190.0, h: 100.0, title: "Access token",
                lines: vec!["user SID", "group SIDs", "privileges"],
            }
            Wire { points: vec![(965.0, 190.0), (998.0, 190.0)], dir: 'r' }
            Node { x: 1000.0, y: 140.0, w: 190.0, h: 100.0, title: "Every access",
                lines: vec!["file and share ACLs,", "registry: compared", "with the token's SIDs"],
            }
            Label { x: 600.0, y: 318.0, middle: true,
                text: "OpenLDAP and 389 DS hand out no SIDs: Windows cannot take its accounts from them",
            }
        }
    }
}

#[component]
fn AuthLinux() -> Element {
    rsx! {
        Frame { w: 1200.0, h: 385.0,
            label: "A login program asks PAM; the directory's PAM module asks its daemon, which binds to the LDAP server as the user, asks a Kerberos KDC for a ticket, or uses SSSD's cache; then the login is allowed or refused",
            // Over the PAM box's heading: opens what PAM is.
            overlay: rsx! {
                Hotspot { x: 220.0, y: 155.0, w: 60.0, h: 24.0, vw: 1200.0, vh: 385.0,
                    InfoButton { title: "PAM: Pluggable Authentication Modules", wide: true,
                        trigger: rsx! { span {} },
                        PamModal {}
                        WhereToFind { topic: "pam" }
                    }
                }
            },
            Node { x: 10.0, y: 150.0, w: 170.0, h: 110.0, title: "Login program",
                lines: vec!["login, sshd, GDM,", "sudo, su", "user + password"],
            }
            Wire { points: vec![(180.0, 205.0), (213.0, 205.0)], dir: 'r' }
            Node { x: 215.0, y: 150.0, w: 200.0, h: 110.0, title: "PAM", title_link: true,
                lines: vec!["/etc/pam.d: pam_unix", "for local accounts, then", "pam_sss, pam_ldap", "or pam_winbind"],
            }
            Wire { points: vec![(415.0, 205.0), (468.0, 205.0)], dir: 'r' }
            Node { x: 470.0, y: 150.0, w: 200.0, h: 110.0, title: "Daemon",
                lines: vec!["sssd, nslcd or winbindd", "checks the password", "for the module"],
            }
            Wire { points: vec![(670.0, 205.0), (700.0, 205.0), (700.0, 75.0), (728.0, 75.0)], dir: 'r' }
            Wire { points: vec![(700.0, 205.0), (728.0, 205.0)], dir: 'r' }
            Wire { points: vec![(700.0, 205.0), (700.0, 327.0), (728.0, 327.0)], dir: 'r' }
            Node { x: 730.0, y: 20.0, w: 220.0, h: 110.0, title: "LDAP server",
                lines: vec!["bind as the user's DN", "with the password typed", "(sssd ldap, nslcd)"],
            }
            Node { x: 730.0, y: 150.0, w: 220.0, h: 110.0, title: "Kerberos KDC",
                lines: vec!["ticket for the user", "(sssd krb5, ad, ipa;", "winbind)"],
            }
            Node { x: 730.0, y: 280.0, w: 220.0, h: 95.0, title: "SSSD's cache",
                lines: vec!["offline: the hash of", "the last good password"],
            }
            Wire { points: vec![(950.0, 75.0), (975.0, 75.0), (975.0, 205.0), (998.0, 205.0)], dir: 'r' }
            Wire { points: vec![(950.0, 205.0), (998.0, 205.0)], dir: 'r' }
            Wire { points: vec![(950.0, 327.0), (975.0, 327.0), (975.0, 205.0), (998.0, 205.0)], dir: 'r' }
            Node { x: 1000.0, y: 150.0, w: 190.0, h: 110.0, title: "Result",
                lines: vec!["right: PAM says yes,", "the session opens", "wrong: refused, logged"],
            }
        }
    }
}

#[component]
fn AuthWindows() -> Element {
    rsx! {
        Frame { w: 1000.0, h: 405.0,
            label: "The login screen passes the password to the LSA, which checks it with a domain controller by Kerberos, with any LDAP server by a bind through pGina or multiOTP, or with an MIT Kerberos realm; then the user is logged on or refused",
            Node { x: 10.0, y: 150.0, w: 180.0, h: 110.0, title: "Login screen",
                lines: vec!["a credential provider:", "Windows' own, pGina", "or multiOTP"],
            }
            Wire { points: vec![(190.0, 205.0), (223.0, 205.0)], dir: 'r' }
            Node { x: 225.0, y: 150.0, w: 190.0, h: 110.0, title: "LSA (lsass.exe)",
                lines: vec!["hands the password to", "the matching check"],
            }
            Wire { points: vec![(415.0, 205.0), (440.0, 205.0), (440.0, 70.0), (468.0, 70.0)], dir: 'r' }
            Wire { points: vec![(440.0, 205.0), (468.0, 205.0)], dir: 'r' }
            Wire { points: vec![(440.0, 205.0), (440.0, 340.0), (468.0, 340.0)], dir: 'r' }
            Node { x: 470.0, y: 15.0, w: 260.0, h: 110.0, title: "Domain controller",
                lines: vec!["Kerberos, AD or Samba AD:", "issues a ticket (TGT)", "for the domain account"],
            }
            Node { x: 470.0, y: 150.0, w: 260.0, h: 110.0, title: "Any LDAP server",
                lines: vec!["pGina or multiOTP binds", "as the user's DN; a local", "account then logs in"],
            }
            Node { x: 470.0, y: 285.0, w: 260.0, h: 110.0, title: "MIT Kerberos realm",
                lines: vec!["ksetup realm trust; the", "principal is mapped by hand", "onto a local account"],
            }
            Wire { points: vec![(730.0, 70.0), (765.0, 70.0), (765.0, 205.0), (798.0, 205.0)], dir: 'r' }
            Wire { points: vec![(730.0, 205.0), (798.0, 205.0)], dir: 'r' }
            Wire { points: vec![(730.0, 340.0), (765.0, 340.0), (765.0, 205.0), (798.0, 205.0)], dir: 'r' }
            Node { x: 800.0, y: 150.0, w: 190.0, h: 110.0, title: "Logged on",
                lines: vec!["right: token built,", "the desktop opens", "wrong: refused"],
            }
        }
    }
}
