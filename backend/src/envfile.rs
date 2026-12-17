//! The settings file, read by the program itself.
//!
//! On this box systemd's `EnvironmentFile=` used to be the only reader of
//! `~/.config/ldap/env`. Windows has no systemd, and a copy started by hand
//! or from a package has no unit file holding the path, so the binary loads
//! the file at start. Variables already in the environment win, so a unit's
//! `EnvironmentFile=` or `Environment=` (the NixOS module's `settings`) still
//! decides. Same format as systemd's: `NAME=value`, `#` comments, optional
//! surrounding quotes.
//!
//! Where it lives, per operating system:
//! - Linux and the BSDs: `$XDG_CONFIG_HOME/ldap/env`, else `~/.config/ldap/env`
//! - Windows: `%APPDATA%\ldap\env` (per user, like the app itself)
//!
//! Windows also has a machine-wide file, `%ProgramData%\ldap\env`, which the
//! MSI writes for the servers and tools it installed (their addresses, the
//! base DN, where the desktop tools are). It is read after the user's file
//! and loses to it, so a user's own setting always wins. Every user can read
//! it: never a password. The MSI cannot reach each user's own file, and
//! machine environment variables would not reach the copy it starts right
//! after installing (that inherits the installer's environment).

use std::io::Write;
use std::path::PathBuf;

use crate::settings;

/// The settings file's path on this operating system. None only when the
/// environment names no home directory at all.
pub fn path() -> Option<PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    if cfg!(windows) {
        return var("APPDATA").map(|d| PathBuf::from(d).join("ldap").join("env"));
    }
    var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map(|d| d.join("ldap").join("env"))
}

/// The machine-wide settings file, read after the user's. Windows only:
/// on Linux a unit or the NixOS module sets machine-wide values.
pub fn machine_path() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    std::env::var_os("ProgramData")
        .filter(|v| !v.is_empty())
        .map(|d| PathBuf::from(d).join("ldap").join("env"))
}

/// The `(name, value)` pairs of an env file's text.
pub fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with(';'))
        .filter_map(|l| {
            let l = l.strip_prefix("export ").unwrap_or(l);
            let (k, v) = l.split_once('=')?;
            let k = k.trim();
            if k.is_empty() || k.contains(char::is_whitespace) {
                return None;
            }
            let v = v.trim();
            let v = ['"', '\'']
                .iter()
                .find_map(|q| v.strip_prefix(*q).and_then(|r| r.strip_suffix(*q)))
                .unwrap_or(v);
            Some((k.to_string(), v.to_string()))
        })
        .collect()
}

/// Put the files' variables into this process's environment, each only if
/// the environment does not already have it: the user's file first, then
/// the machine-wide one, so the user's wins. Call before any thread starts:
/// it changes the process environment. Returns the user's file, if read.
pub fn load() -> std::io::Result<Option<PathBuf>> {
    let user = match path() {
        Some(p) if apply(&p)? => Some(p),
        _ => None,
    };
    if let Some(m) = machine_path() {
        apply(&m)?;
    }
    Ok(user)
}

/// Apply one file (see [`load`]). False when there is none.
fn apply(p: &std::path::Path) -> std::io::Result<bool> {
    let text = match std::fs::read_to_string(p) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    for (k, v) in effective(parse(&text)) {
        if std::env::var_os(&k).is_none() {
            std::env::set_var(k, v);
        }
    }
    Ok(true)
}

/// What a file's lines amount to, as with systemd's EnvironmentFile: a
/// later line for the same name wins, and an empty value means unset. The
/// template lists every unset setting as `NAME=`; a value added further
/// down must not lose to it.
pub fn effective(pairs: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (k, v) in pairs {
        out.retain(|(o, _)| *o != k);
        if !v.is_empty() {
            out.push((k, v));
        }
    }
    out
}

/// Write the settings template to the file if there is none yet. Returns
/// the path and whether it was written now. Owner-only on Unix: the file
/// may come to hold a bind password. On Windows %APPDATA% is already the
/// user's own.
pub fn init() -> std::io::Result<(PathBuf, bool)> {
    let p = path().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no home directory in the environment (HOME / APPDATA)",
        )
    })?;
    if p.exists() {
        return Ok((p, false));
    }
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(&p)?;
    f.write_all(settings::env_template().as_bytes())?;
    Ok((p, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_systemd_style_lines() {
        let got = parse(
            "# comment\n\nA=1\nB=\nC=\"two words\"\n D = 'x' \nexport E=e\nnot a line\n=v\nF=a=b\n",
        );
        let want: Vec<(String, String)> = [
            ("A", "1"),
            ("B", ""),
            ("C", "two words"),
            ("D", "x"),
            ("E", "e"),
            ("F", "a=b"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        assert_eq!(got, want);
    }

    #[test]
    fn later_lines_win_and_empty_means_unset() {
        let got = effective(parse("A=\nB=1\nA=x\nB=\nC=3\nC=4\n"));
        let want: Vec<(String, String)> = [("A", "x"), ("C", "4")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        assert_eq!(got, want);
    }

    #[test]
    fn the_template_parses_to_registered_names_only() {
        for (k, _) in parse(&settings::env_template()) {
            assert!(settings::SETTINGS.iter().any(|s| s.name == k), "{k}");
        }
    }
}
