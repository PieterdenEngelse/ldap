use std::sync::Arc;

use anyhow::{Context, Result};
use ldap_backend::{api, config::Config, settings};

#[tokio::main]
async fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        None | Some("serve") => {}
        Some("print-env-template") => {
            print!("{}", settings::env_template());
            return Ok(());
        }
        Some("--version") => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some(other) => {
            eprintln!(
                "unknown command {other}\nusage: ldap-backend [serve|print-env-template|--version]"
            );
            std::process::exit(2);
        }
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=info".into()),
        )
        .init();

    let cfg = Arc::new(Config::from_env()?);
    let listener = tokio::net::TcpListener::bind(cfg.listen)
        .await
        .with_context(|| format!("binding {}", cfg.listen))?;
    tracing::info!(
        listen = %cfg.listen,
        ldap = %cfg.ldap_url,
        static_dir = ?cfg.static_dir,
        "ldap-backend up"
    );
    axum::serve(listener, api::router(cfg))
        .await
        .context("serving")
}
