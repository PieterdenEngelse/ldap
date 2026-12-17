//! The status light's log, after RERAG's: one file per colour -
//! status_healthy.log, status_degraded.log, status_unhealthy.log - with a line
//! each time the status changes, saying why. The light's modals show the log
//! of the colour they are about, so a red light comes with its history of
//! red, not with everything.
//!
//! A line is written when the overall status OR its reason changes (red for
//! a new reason is news too), never on every 10-second poll. INIT marks the
//! first status after the app started, CHANGED every later one.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;

use crate::settings;
use crate::status::Status;

/// The colours that have a log; anything else asked for is refused, so a
/// request can never name a file outside the log directory.
pub const STATUSES: [&str; 3] = ["healthy", "degraded", "unhealthy"];

/// How many of the newest lines a read returns.
const SHOW: usize = 100;

/// The last (overall, reason) written, to write only on change.
static LAST: Mutex<Option<(String, String)>> = Mutex::new(None);

/// LDAP_APP_LOG_DIR, else $XDG_STATE_HOME/ldap/logs, else
/// ~/.local/state/ldap/logs - state the app keeps, not configuration. On
/// Windows %LOCALAPPDATA%\ldap\logs.
pub fn dir() -> PathBuf {
    if let Some(d) = settings::var("LDAP_APP_LOG_DIR") {
        return PathBuf::from(d);
    }
    if cfg!(windows) {
        if let Some(d) = std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty()) {
            return PathBuf::from(d).join("ldap").join("logs");
        }
    }
    let base = std::env::var("XDG_STATE_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state"))
        })
        .unwrap_or_else(std::env::temp_dir);
    base.join("ldap/logs")
}

/// Why the status is what it is: every check that failed or warned, or
/// "every check passed".
fn reason(s: &Status) -> String {
    let problems: Vec<String> = s
        .checks
        .iter()
        .filter(|c| c.state == "fail" || c.state == "warn")
        .map(|c| format!("{} ({}): {}", c.name, c.state, c.detail))
        .collect();
    if problems.is_empty() {
        "every check passed".to_string()
    } else {
        problems.join("; ")
    }
}

/// Record `s` if its status or reason differs from the last one recorded.
/// A write that fails is reported once in the app's own log and otherwise
/// ignored: the light must not go dark because its history cannot be kept.
pub fn record(s: &Status) {
    let why = reason(s);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last
        .as_ref()
        .is_some_and(|(o, r)| o == s.overall && *r == why)
    {
        return;
    }
    let kind = if last.is_none() { "INIT" } else { "CHANGED" };
    *last = Some((s.overall.to_string(), why.clone()));
    drop(last);

    // Whole seconds: the light polls every 10 s, finer is noise.
    let now = time::OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .unwrap_or_else(|_| time::OffsetDateTime::now_utc())
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default();
    let line = format!("[{now}] [{kind}] {} | {why}\n", s.overall);
    let dir = dir();
    let path = dir.join(format!("status_{}.log", s.overall));
    let written = std::fs::create_dir_all(&dir).and_then(|_| {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?
            .write_all(line.as_bytes())
    });
    if let Err(e) = written {
        tracing::warn!("status log {}: {e}", path.display());
    }
}

#[derive(Debug, Serialize)]
pub struct StatusLog {
    pub status: String,
    pub log_path: String,
    pub total_lines: usize,
    pub showing_lines: usize,
    /// The newest lines, oldest first.
    pub content: String,
}

/// The newest lines of one colour's log. None: not a colour with a log.
/// A log not written yet is empty, not an error.
pub fn read(status: &str) -> Option<std::io::Result<StatusLog>> {
    if !STATUSES.contains(&status) {
        return None;
    }
    let path = dir().join(format!("status_{status}.log"));
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Some(Err(e)),
    };
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(SHOW);
    Some(Ok(StatusLog {
        status: status.to_string(),
        log_path: path.display().to_string(),
        total_lines: lines.len(),
        showing_lines: lines.len() - start,
        content: lines[start..].join("\n"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_three_colours_can_be_read() {
        assert!(read("../../etc/passwd").is_none());
        assert!(read("checking").is_none());
        assert!(read("healthy").is_some());
    }
}
