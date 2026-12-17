//! The commands behind the Home page's systemd tile, run on request.
//!
//! A fixed list: the request names an entry by id and nothing it sends ever
//! reaches a command line. Three kinds, because the service is the process
//! answering the request:
//! - Output: runs and answers with what it printed (status, log).
//! - SelfStop: restart, stop and disable end this very process, so the reply
//!   goes out first and systemctl runs a moment later, queued with
//!   --no-block.
//! - Detached: deploy and install-service run as their own transient unit
//!   (systemd-run), outside this service, so the restart deploy ends with
//!   does not kill the build halfway. Their output is in that unit's log.

use std::time::Duration;

use serde::Serialize;
use tokio::process::Command;

use crate::settings;

pub const UNIT: &str = "ldap.service";
/// The transient unit deploy and install-service run as. One name, so a
/// second click while one runs is refused by systemd instead of racing.
pub const JOB_UNIT: &str = "ldap-job";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Output,
    SelfStop,
    Detached,
}

/// The argv for a command id, and its kind. None for an id not on the list.
fn lookup(id: &str) -> Option<(Kind, Vec<String>)> {
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let repo = repo_dir();
    let job = |recipe: &str| {
        let mut a = v(&[
            "systemd-run",
            "--user",
            "--collect",
            "--unit",
            JOB_UNIT,
            "--working-directory",
        ]);
        a.push(repo.clone());
        a.extend(v(&["nix", "develop", "--command", "just", recipe]));
        a
    };
    Some(match id {
        "status" => (
            Kind::Output,
            v(&[
                "systemctl",
                "--user",
                "status",
                "--no-pager",
                "--lines=20",
                UNIT,
            ]),
        ),
        "log" => (
            Kind::Output,
            v(&[
                "journalctl",
                "--user",
                "-u",
                UNIT,
                "-n",
                "200",
                "--no-pager",
            ]),
        ),
        "job-log" => (
            Kind::Output,
            v(&[
                "journalctl",
                "--user",
                "-u",
                "ldap-job.service",
                "-n",
                "200",
                "--no-pager",
            ]),
        ),
        "restart" => (
            Kind::SelfStop,
            v(&["systemctl", "--user", "--no-block", "restart", UNIT]),
        ),
        "stop" => (
            Kind::SelfStop,
            v(&["systemctl", "--user", "--no-block", "stop", UNIT]),
        ),
        "disable" => (
            Kind::SelfStop,
            v(&[
                "systemctl",
                "--user",
                "--no-block",
                "disable",
                "--now",
                UNIT,
            ]),
        ),
        "deploy" => (Kind::Detached, job("deploy")),
        "install-service" => (Kind::Detached, job("install-service")),
        _ => return None,
    })
}

/// Why a command of this kind cannot run in this copy, if it cannot. The
/// commands are systemd's, so they need Linux; deploy and install-service
/// also need the source checkout, which an installed package does not have.
fn unavailable(kind: Kind) -> Option<String> {
    if !cfg!(target_os = "linux") {
        return Some(
            "Not on this system: these commands are systemd's. On Windows the app starts \
             at logon (the Run key the installer set); stop it in Task Manager \
             (ldap-backend.exe), update it with a newer installer."
                .to_string(),
        );
    }
    if kind == Kind::Detached {
        let repo = repo_dir();
        if !std::path::Path::new(&repo).join("Justfile").is_file() {
            return Some(format!(
                "No source checkout at {repo} (LDAP_APP_REPO_DIR): this copy was installed \
                 from a package. Update it with a newer package instead."
            ));
        }
    }
    None
}

/// LDAP_APP_REPO_DIR, normalized: systemd-run wants that, and the default
/// ends in backend/..
fn repo_dir() -> String {
    let repo = settings::var("LDAP_APP_REPO_DIR").expect("has a default");
    std::fs::canonicalize(&repo)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or(repo)
}

#[derive(Debug, Serialize)]
pub struct Ran {
    /// The command line exactly as run.
    pub command: String,
    /// "done", "failed" or "started" (SelfStop: it happens after the reply).
    pub state: &'static str,
    pub exit: Option<i32>,
    pub output: String,
}

/// Run command `id`. Err only for an id not on the list.
pub async fn run(id: &str) -> Result<Ran, String> {
    let (kind, argv) = lookup(id).ok_or_else(|| format!("no command {id:?}"))?;
    let command = argv.join(" ");
    if let Some(why) = unavailable(kind) {
        return Ok(Ran {
            command,
            state: "failed",
            exit: None,
            output: why,
        });
    }
    if kind == Kind::SelfStop {
        tokio::spawn(async move {
            // Time for the reply to leave before systemd stops this process.
            tokio::time::sleep(Duration::from_millis(300)).await;
            let _ = Command::new(&argv[0]).args(&argv[1..]).status().await;
        });
        return Ok(Ran {
            command,
            state: "started",
            exit: None,
            output: String::new(),
        });
    }
    let out = tokio::time::timeout(
        Duration::from_secs(15),
        Command::new(&argv[0]).args(&argv[1..]).output(),
    )
    .await;
    let (state, exit, output) = match out {
        Err(_) => ("failed", None, "no answer within 15 s".to_string()),
        Ok(Err(e)) => ("failed", None, format!("{}: {e}", argv[0])),
        Ok(Ok(o)) => {
            let mut text = String::from_utf8_lossy(&o.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&o.stderr));
            // systemctl status exits 3 for a stopped unit: still an answer.
            let ok = o.status.success() || (id == "status" && o.status.code() == Some(3));
            (if ok { "done" } else { "failed" }, o.status.code(), text)
        }
    };
    let output: String = output.chars().take(64 * 1024).collect();
    Ok(Ran {
        command,
        state,
        exit,
        output,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_listed_ids_resolve() {
        assert!(lookup("status").is_some());
        assert!(lookup("deploy").is_some());
        assert!(lookup("rm -rf /").is_none());
        assert!(lookup("").is_none());
    }

    #[test]
    fn self_stopping_commands_do_not_block() {
        for id in ["restart", "stop", "disable"] {
            let (k, argv) = lookup(id).unwrap();
            assert_eq!(k, Kind::SelfStop);
            assert!(argv.contains(&"--no-block".to_string()), "{id}");
        }
    }

    #[test]
    fn deploy_runs_outside_the_service() {
        let (k, argv) = lookup("deploy").unwrap();
        assert_eq!(k, Kind::Detached);
        assert_eq!(argv[0], "systemd-run");
        let dir = &argv[argv
            .iter()
            .position(|a| a == "--working-directory")
            .unwrap()
            + 1];
        assert!(!dir.contains(".."), "{dir}");
    }
}
