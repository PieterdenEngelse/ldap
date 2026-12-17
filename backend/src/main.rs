// On Windows the app starts at logon from the Run key, and a console
// program would open a terminal window there that closes the app with it.
// So it is a GUI-subsystem program that attaches to the parent's console
// when there is one (a subcommand typed in a terminal).
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::sync::Arc;

use anyhow::{Context, Result};
use ldap_backend::{api, config::Config, envfile, settings, status_log};

const USAGE: &str = "usage: ldap-backend [serve|init-config|print-env-template|--version]";

fn main() -> Result<()> {
    #[cfg(windows)]
    let console = win::attach_console();
    #[cfg(not(windows))]
    let console = true;

    match std::env::args().nth(1).as_deref() {
        None | Some("serve") => {}
        Some("print-env-template") => {
            print!("{}", settings::env_template());
            return Ok(());
        }
        // The settings file for this user, created from the template if
        // absent. The installers run it; a later run only names the file.
        Some("init-config") => {
            let (path, written) = envfile::init().context("writing the settings file")?;
            let what = if written {
                "wrote"
            } else {
                "kept the existing"
            };
            println!("{what} {}", path.display());
            return Ok(());
        }
        Some("--version") => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some(other) => {
            eprintln!("unknown command {other}\n{USAGE}");
            std::process::exit(2);
        }
    }

    // Before any thread exists: loading changes the process environment.
    // A first start writes the template, so there is a file to edit.
    let _ = envfile::init();
    let env_file = envfile::load().context("reading the settings file")?;

    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info,tower_http=info".into());
    if console {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    } else {
        // Windowless (Windows, started at logon): the log goes to a file
        // beside the status light's logs.
        let dir = status_log::dir();
        let _ = std::fs::create_dir_all(&dir);
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("backend.log"))
            .context("opening backend.log")?;
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(file))
            .init();
    }

    tokio::runtime::Runtime::new()?.block_on(serve(env_file))
}

async fn serve(env_file: Option<std::path::PathBuf>) -> Result<()> {
    let cfg = Arc::new(Config::from_env()?);
    let listener = tokio::net::TcpListener::bind(cfg.listen)
        .await
        .with_context(|| format!("binding {}", cfg.listen))?;
    tracing::info!(
        listen = %cfg.listen,
        ldap = %cfg.ldap_url,
        static_dir = ?cfg.static_dir,
        env_file = ?env_file,
        "ldap-backend up"
    );
    axum::serve(listener, api::router(cfg))
        .await
        .context("serving")
}

#[cfg(windows)]
mod win {
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};

    /// Attach to the console of the program that started this one, so
    /// println! reaches a terminal. False when there is none (logon start).
    pub fn attach_console() -> bool {
        // SAFETY: a plain Win32 call with a constant argument.
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) != 0 }
    }
}
