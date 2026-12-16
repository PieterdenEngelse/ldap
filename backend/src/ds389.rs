//! The 389 DS page's server link: whether a 389 DS server runs on this
//! machine, and starting it.
//!
//! The server is found as a systemd system unit: the one LDAP_APP_DS389_UNIT
//! names, else an instance of dirsrv@.service (a 389 DS installed from
//! packages, one unit per instance), else a container as NixOS's
//! oci-containers names it - podman-ds389.service (389 DS with its web
//! console) or podman-dirsrv.service (the official image). Starting a system unit
//! needs an administrator, and this backend is a user service outside any
//! login session, so no graphical password dialog can reach it. So the
//! start opens a terminal that runs `systemctl start`: systemctl asks for
//! the password there, and the terminal stays open to show the result.

use std::process::{Command, Stdio};

use serde::Serialize;

use crate::settings;

/// The server as the page sees it.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Server {
    /// The unit found; None: no 389 DS on this machine.
    pub unit: Option<String>,
    /// systemd's ActiveState: active, inactive, failed, activating, ...
    pub state: Option<String>,
}

/// Unit name patterns, in the order they are tried.
const PATTERNS: [&str; 3] = [
    "dirsrv@*.service",
    "podman-ds389.service",
    "podman-dirsrv.service",
];

/// Terminals tried in order, with the arguments that make them run a
/// command: the command follows these.
const TERMINALS: [(&str, &[&str]); 5] = [
    ("xfce4-terminal", &["-x"]),
    ("gnome-terminal", &["--"]),
    ("konsole", &["-e"]),
    ("x-terminal-emulator", &["-e"]),
    ("xterm", &["-e"]),
];

/// Only names systemd itself could print; the name reaches a shell line.
fn safe_unit(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "@._-:".contains(c))
}

/// The unit LDAP_APP_DS389_UNIT names, else the first unit systemd knows -
/// loaded or installed - matching PATTERNS.
fn find_unit() -> Option<String> {
    if let Some(u) = settings::var("LDAP_APP_DS389_UNIT").filter(|u| safe_unit(u)) {
        return Some(u);
    }
    for pattern in PATTERNS {
        let out = Command::new("systemctl")
            .args(["list-units", "--all", "--plain", "--no-legend", pattern])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(u) = text.split_whitespace().next().filter(|u| safe_unit(u)) {
            return Some(u.to_string());
        }
        // Installed but never loaded: list-units leaves it out.
        let out = Command::new("systemctl")
            .args(["list-unit-files", "--plain", "--no-legend", pattern])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        if let Some(u) = text
            .split_whitespace()
            .next()
            .filter(|u| safe_unit(u) && !u.contains("@."))
        {
            return Some(u.to_string());
        }
    }
    None
}

fn state(unit: &str) -> Option<String> {
    let out = Command::new("systemctl")
        .args(["show", "--property=ActiveState", "--value", unit])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!s.is_empty()).then_some(s)
}

pub fn server() -> Server {
    if !cfg!(target_os = "linux") {
        return Server {
            unit: None,
            state: None,
        };
    }
    let unit = find_unit();
    let state = unit.as_deref().and_then(state);
    Server { unit, state }
}

fn on_path(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
        .unwrap_or(false)
}

/// Open a terminal running `systemctl start` on the server's unit. Ok with
/// what happened; an already running server is left alone.
pub fn start() -> Result<String, String> {
    let s = server();
    let unit = s
        .unit
        .ok_or_else(|| "no 389 DS server on this machine".to_string())?;
    if s.state.as_deref() == Some("active") {
        return Ok(format!("{unit} is already running"));
    }
    let (term, args) = TERMINALS
        .iter()
        .find(|(t, _)| on_path(t))
        .ok_or_else(|| "no terminal found to ask for the password in".to_string())?;
    let line = format!(
        "echo 'Starting {unit} - systemctl asks for an administrator password.'; \
         systemctl start {unit} && systemctl --no-pager status {unit} | head -n 5; \
         echo; read -r -p 'Press Enter to close. ' _"
    );
    // Its own transient user unit, like the GUI page's programs, so a
    // restart of ldap.service does not close it.
    let mut cmd = Command::new("systemd-run");
    cmd.args(["--user", "--collect", "--quiet", "--", term])
        .args(*args)
        .args(["sh", "-c", &line])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = cmd.spawn().map_err(|e| format!("{term}: {e}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(format!("a terminal asks for the password to start {unit}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_names_reaching_the_shell_are_checked() {
        assert!(safe_unit("dirsrv@localhost.service"));
        assert!(safe_unit("podman-dirsrv.service"));
        assert!(safe_unit("podman-ds389.service"));
        assert!(!safe_unit("x; rm -rf ~"));
        assert!(!safe_unit("a b"));
        assert!(!safe_unit(""));
    }
}
