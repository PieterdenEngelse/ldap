// On Windows the app starts at logon from the Run key, and a console
// program would open a terminal window there that closes the app with it.
// So it is a GUI-subsystem program that attaches to the parent's console
// when there is one (a subcommand typed in a terminal).
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;

use anyhow::{Context, Result};
use ldap_backend::{api, config::Config, envfile, settings, status_log};

const USAGE: &str =
    "usage: ldap-backend [serve [--open]|init-config|print-env-template|--version]";

fn main() -> Result<()> {
    #[cfg(windows)]
    let console = win::attach_console();
    #[cfg(not(windows))]
    let console = true;

    let mut args = std::env::args().skip(1);
    let first = args.next();
    // Windows: started by hand (Explorer, the Start menu: no argument) or by
    // the installer (`serve --open`), someone wants to see the page, so open
    // it - and when a copy of this app already holds the port, open that
    // one's instead of failing without a word (there is no window to show
    // the error in). The logon Run value says `serve`: no browser at every
    // logon. Linux units start it with no argument; never a browser there.
    let open_page = cfg!(windows)
        && match first.as_deref() {
            None => true,
            Some("serve") => args.any(|a| a == "--open"),
            _ => false,
        };

    match first.as_deref() {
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

    tokio::runtime::Runtime::new()?.block_on(serve(env_file, open_page))
}

async fn serve(env_file: Option<std::path::PathBuf>, open_page: bool) -> Result<()> {
    let cfg = Arc::new(Config::from_env()?);
    let page = page_addr(cfg.listen);
    let listener = match tokio::net::TcpListener::bind(cfg.listen).await {
        Ok(l) => l,
        Err(e) => {
            if open_page
                && e.kind() == std::io::ErrorKind::AddrInUse
                && serves_this_app(page).await
            {
                tracing::info!(listen = %cfg.listen, "already running there: opening its page");
                open_browser(page);
                return Ok(());
            }
            return Err(e).with_context(|| format!("binding {}", cfg.listen));
        }
    };
    tracing::info!(
        listen = %cfg.listen,
        ldap = %cfg.ldap_url,
        static_dir = ?cfg.static_dir,
        env_file = ?env_file,
        "ldap-backend up"
    );
    if open_page {
        // Listening already: the browser's request waits in the backlog.
        open_browser(page);
    }
    axum::serve(listener, api::router(cfg))
        .await
        .context("serving")
}

/// Where a browser reaches the listen address: a wildcard (0.0.0.0, ::)
/// is not an address to connect to, so loopback of the same family.
fn page_addr(listen: SocketAddr) -> SocketAddr {
    let ip = match listen.ip() {
        IpAddr::V4(v4) if v4.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(v6) if v6.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
        ip => ip,
    };
    SocketAddr::new(ip, listen.port())
}

/// Whether what listens at `addr` is this app (its page's title), not some
/// other program on the same port. Only then is opening it the answer.
async fn serves_this_app(addr: SocketAddr) -> bool {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let ask = async {
        let mut s = tokio::net::TcpStream::connect(addr).await?;
        s.write_all(format!("GET / HTTP/1.0\r\nHost: {addr}\r\n\r\n").as_bytes())
            .await?;
        let mut body = Vec::new();
        s.take(64 * 1024).read_to_end(&mut body).await?;
        std::io::Result::Ok(String::from_utf8_lossy(&body).contains("<title>LDAP</title>"))
    };
    matches!(
        tokio::time::timeout(std::time::Duration::from_secs(3), ask).await,
        Ok(Ok(true))
    )
}

fn open_browser(addr: SocketAddr) {
    let url = format!("http://{addr}/");
    #[cfg(windows)]
    {
        if let Err(e) = win::open_url(&url) {
            tracing::warn!(%url, "could not open the browser: {e}");
        }
    }
    #[cfg(not(windows))]
    {
        let _ = url;
    }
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

    /// Open `url` in the user's default browser. rundll32 is a GUI program,
    /// so no console window flashes (cmd's `start` would).
    pub fn open_url(url: &str) -> std::io::Result<()> {
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .map(drop)
    }
}
