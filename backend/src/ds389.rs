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
    /// The web console, when its address is set (the GUI page's
    /// ds389-console entry).
    pub console: Option<Console>,
}

/// The web console's address, and whether anything answers there.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Console {
    pub url: String,
    pub up: bool,
}

/// Host and port of an http(s) address: "https://127.0.0.1:9090/x" gives
/// "127.0.0.1:9090"; no port means the scheme's own.
fn host_port(url: &str) -> Option<String> {
    let (rest, default) = if let Some(r) = url.strip_prefix("https://") {
        (r, 443)
    } else if let Some(r) = url.strip_prefix("http://") {
        (r, 80)
    } else {
        return None;
    };
    let authority = rest.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit('@').next()?;
    if authority.is_empty() {
        return None;
    }
    // A port follows the last colon, unless that colon is inside [IPv6].
    let has_port = authority
        .rsplit_once(':')
        .is_some_and(|(_, p)| !p.contains(']') && p.parse::<u16>().is_ok());
    Some(if has_port {
        authority.to_string()
    } else {
        format!("{authority}:{default}")
    })
}

/// Whether something accepts a connection at the address within a second.
/// A connection, not a page load: Cockpit's login page needs no login to
/// answer, but a TLS check would need its CA.
fn answers(url: &str) -> bool {
    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::Duration;
    let Some(hp) = host_port(url) else {
        return false;
    };
    let Ok(addrs) = hp.to_socket_addrs() else {
        return false;
    };
    addrs
        .into_iter()
        .any(|a| TcpStream::connect_timeout(&a, Duration::from_secs(1)).is_ok())
}

fn console() -> Option<Console> {
    let url = crate::gui::list()
        .into_iter()
        .find(|p| p.id == "ds389-console")?
        .target?;
    let up = answers(&url);
    Some(Console { url, up })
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
            console: console(),
        };
    }
    let unit = find_unit();
    let state = unit.as_deref().and_then(state);
    Server {
        unit,
        state,
        console: console(),
    }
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
    fn console_addresses_are_split_into_host_and_port() {
        assert_eq!(
            host_port("https://127.0.0.1:9090/389-console").as_deref(),
            Some("127.0.0.1:9090")
        );
        assert_eq!(
            host_port("https://localhost").as_deref(),
            Some("localhost:443")
        );
        assert_eq!(
            host_port("http://[::1]:8080/").as_deref(),
            Some("[::1]:8080")
        );
        assert_eq!(host_port("http://[::1]/").as_deref(), Some("[::1]:80"));
        assert_eq!(host_port("ftp://x"), None);
    }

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
