//! Configuration, read once at startup from the settings registry.

use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::settings;

#[derive(Clone, Debug)]
pub struct Config {
    pub listen: SocketAddr,
    pub static_dir: Option<PathBuf>,
    pub ldap_url: String,
    pub base_dn: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let listen = settings::var("LDAP_APP_LISTEN").expect("has a default");
        Ok(Self {
            listen: listen
                .parse()
                .with_context(|| format!("LDAP_APP_LISTEN={listen} is not host:port"))?,
            static_dir: settings::var("LDAP_APP_STATIC_DIR").map(PathBuf::from),
            ldap_url: settings::var("LDAP_APP_URL").expect("has a default"),
            base_dn: settings::var("LDAP_APP_BASE_DN"),
        })
    }
}
