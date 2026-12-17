//! The GUI page's programs: which of them this machine can start, and
//! starting one on request.
//!
//! A fixed list, like service.rs: the request names an entry by id and
//! nothing it sends reaches a command line. A desktop program counts as
//! startable when one of its names is found in LDAP_APP_TOOLS_PATH or on
//! PATH (or, on Windows, in System32) of the machine this backend runs on - the page is served from
//! loopback, so that is the viewer's machine too. A program for another
//! operating system is never found, so it never gets a link. The web
//! applications are started by opening their address, which comes from a
//! setting.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::settings;

/// One program on the GUI page, as the page sees it.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Program {
    pub id: &'static str,
    /// What a click does: "start" this program, or "open" `url`. None: no link.
    pub action: Option<&'static str>,
    /// The program found, or the address to open.
    pub target: Option<String>,
    /// Made for this operating system (a web application always is), so
    /// worth installing when it cannot start yet.
    pub runs_here: bool,
}

/// Program ids, with the names to look for: on Linux and macOS, on Windows.
/// ADSI Edit is a console snap-in: found as the .msc, started through mmc.
const DESKTOP: [(&str, &[&str], &[&str]); 5] = [
    (
        "directory-studio",
        &["ApacheDirectoryStudio", "apache-directory-studio"],
        &["ApacheDirectoryStudio.exe"],
    ),
    ("jxplorer", &["jxplorer"], &["jxplorer.bat", "jxplorer.exe"]),
    ("ldap-admin", &[], &["LdapAdmin.exe"]),
    ("ldp", &[], &["ldp.exe"]),
    ("adsiedit", &[], &["adsiedit.msc"]),
];

/// Web application ids and the setting holding their address.
const WEB: [(&str, &str); 4] = [
    ("phpldapadmin", "LDAP_APP_PHPLDAPADMIN_URL"),
    ("lam", "LDAP_APP_LAM_URL"),
    ("ds389-console", "LDAP_APP_DS389_CONSOLE_URL"),
    ("cockpit", "LDAP_APP_COCKPIT_URL"),
];

/// The first of `names` found in `dirs`.
fn find_in(names: &[&str], dirs: &[PathBuf]) -> Option<PathBuf> {
    names
        .iter()
        .flat_map(|n| dirs.iter().map(move |d| d.join(n)))
        .find(|p| p.is_file())
}

fn search_dirs() -> Vec<PathBuf> {
    // LDAP_APP_TOOLS_PATH first: where an installer put the tools.
    let mut dirs: Vec<PathBuf> = settings::var("LDAP_APP_TOOLS_PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(p) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&p));
    }
    if cfg!(windows) {
        if let Some(root) = std::env::var_os("SystemRoot") {
            dirs.push(Path::new(&root).join("System32"));
        }
    }
    dirs
}

fn find(id: &str) -> Option<PathBuf> {
    let (_, unix, windows) = DESKTOP.iter().find(|d| d.0 == id)?;
    let names = if cfg!(windows) { windows } else { unix };
    find_in(names, &search_dirs())
}

/// Every program on the page, with whether and how it can be started here.
pub fn list() -> Vec<Program> {
    let desktop = DESKTOP.iter().map(|(id, unix, windows)| {
        let names = if cfg!(windows) { windows } else { unix };
        let runs_here = !names.is_empty();
        match find(id) {
            Some(p) => Program {
                id,
                action: Some("start"),
                target: Some(p.to_string_lossy().into_owned()),
                runs_here,
            },
            None => Program {
                id,
                action: None,
                target: None,
                runs_here,
            },
        }
    });
    let web = WEB.iter().map(|(id, setting)| {
        let url = settings::var(setting);
        Program {
            id,
            action: url.as_ref().map(|_| "open"),
            target: url,
            runs_here: true,
        }
    });
    desktop.chain(web).collect()
}

/// Start a desktop program, without waiting for it. On Linux it runs as
/// its own transient user unit (systemd-run), outside ldap.service, so a
/// restart of the app - which every backend deploy is - does not close it.
pub fn start(id: &str) -> Result<String, String> {
    let path = find(id).ok_or_else(|| format!("{id} is not installed on this machine"))?;
    let path_s = path.to_string_lossy().into_owned();
    let mut cmd = if cfg!(windows) && path_s.ends_with(".msc") {
        let mut c = std::process::Command::new("mmc.exe");
        c.arg(&path);
        c
    } else if cfg!(target_os = "linux") && find_in(&["systemd-run"], &search_dirs()).is_some() {
        let mut c = std::process::Command::new("systemd-run");
        c.args(["--user", "--collect", "--quiet", "--"]).arg(&path);
        c
    } else {
        std::process::Command::new(&path)
    };
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut child = cmd.spawn().map_err(|e| format!("{path_s}: {e}"))?;
    // systemd-run returns once the unit is started; reap it so it does not
    // linger as a zombie. A program started directly is left to run.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(path_s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_program_is_listed_once() {
        let l = list();
        assert_eq!(l.len(), 9);
        let mut ids: Vec<_> = l.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 9);
    }

    #[test]
    fn windows_only_programs_do_not_run_on_linux() {
        if cfg!(target_os = "linux") {
            for p in list() {
                let windows_only = matches!(p.id, "ldap-admin" | "ldp" | "adsiedit");
                assert_eq!(p.runs_here, !windows_only, "{}", p.id);
            }
        }
    }

    #[test]
    fn unknown_id_is_refused() {
        assert!(start("rm").is_err());
    }
}
