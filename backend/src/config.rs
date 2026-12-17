//! Configuration, read once at startup from the settings registry.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use ldap3::LdapConnSettings;
use rustls::pki_types::{pem::PemObject, CertificateDer};
use rustls::{ClientConfig, RootCertStore};

use crate::settings;

#[derive(Clone, Debug)]
pub struct Config {
    pub listen: SocketAddr,
    pub static_dir: Option<PathBuf>,
    pub ldap_url: String,
    pub base_dn: Option<String>,
    /// StartTLS on an ldap:// URL. An ldaps:// URL is TLS whatever this says.
    pub starttls: bool,
    pub tls_no_verify: bool,
    /// LDAP_APP_CA_FILE, already loaded: the system's CAs plus the file's.
    /// None: ldap3 builds its own config from the system's CAs alone.
    pub tls_config: Option<Arc<ClientConfig>>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let listen = settings::var("LDAP_APP_LISTEN").expect("has a default");
        let tls_no_verify = flag("LDAP_APP_TLS_NO_VERIFY")?;
        let tls_config = match settings::var("LDAP_APP_CA_FILE") {
            None => None,
            // A CA to verify against and "verify nothing" contradict each
            // other; refuse rather than silently pick one.
            Some(_) if tls_no_verify => anyhow::bail!(
                "LDAP_APP_CA_FILE and LDAP_APP_TLS_NO_VERIFY=1 contradict each other; set one"
            ),
            Some(path) => Some(tls_config(Path::new(&path))?),
        };
        Ok(Self {
            listen: listen
                .parse()
                .with_context(|| format!("LDAP_APP_LISTEN={listen} is not host:port"))?,
            static_dir: settings::var("LDAP_APP_STATIC_DIR")
                .map(PathBuf::from)
                .or_else(bundled_web),
            ldap_url: settings::var("LDAP_APP_URL").expect("has a default"),
            base_dn: settings::var("LDAP_APP_BASE_DN"),
            starttls: flag("LDAP_APP_STARTTLS")?,
            tls_no_verify,
            tls_config,
        })
    }

    /// How the app's connections are protected: "ldaps" (TLS from the
    /// start), "starttls" (upgraded on the plain port), "ldapi" (the local
    /// socket, which never crosses a network) or "plain".
    pub fn connection_mode(&self) -> &'static str {
        let url = self.ldap_url.to_ascii_lowercase();
        if url.starts_with("ldaps://") {
            "ldaps"
        } else if url.starts_with("ldapi://") {
            "ldapi"
        } else if self.starttls {
            "starttls"
        } else {
            "plain"
        }
    }

    /// How every connection to the directory is made. One place, so the
    /// health check, the schema reads and the status light all connect the
    /// way the app is configured to.
    pub fn conn_settings(&self) -> LdapConnSettings {
        let s = LdapConnSettings::new()
            .set_starttls(self.starttls)
            .set_no_tls_verify(self.tls_no_verify);
        match &self.tls_config {
            Some(c) => s.set_config(c.clone()),
            None => s,
        }
    }
}

/// The web bundle the installers put beside the program: `web/` in the
/// directory of the running binary (symlinks resolved, so /usr/bin/ldap-backend
/// finds /usr/lib/ldap-app/web). None when it has no index.html - a `cargo
/// run` from target/ has none, and then the backend serves the API only.
fn bundled_web() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    let web = exe.parent()?.join("web");
    web.join("index.html").is_file().then_some(web)
}

/// A rustls config trusting the system's CAs plus every certificate in
/// `ca_file`. Read once at startup: an unreadable file, or one holding no
/// certificate, stops the app instead of failing every connection later.
fn tls_config(ca_file: &Path) -> Result<Arc<ClientConfig>> {
    let mut roots = RootCertStore::empty();
    // The system's CAs, as ldap3 itself would load them; a bad entry among
    // them is skipped, not fatal.
    let native = rustls_native_certs::load_native_certs();
    roots.add_parsable_certificates(native.certs);
    let extra: Vec<CertificateDer<'static>> = CertificateDer::pem_file_iter(ca_file)
        .and_then(|it| it.collect())
        .with_context(|| {
            format!(
                "LDAP_APP_CA_FILE={}: not a readable PEM file",
                ca_file.display()
            )
        })?;
    anyhow::ensure!(
        !extra.is_empty(),
        "LDAP_APP_CA_FILE={}: holds no certificate",
        ca_file.display()
    );
    for cert in extra {
        roots.add(cert).with_context(|| {
            format!(
                "LDAP_APP_CA_FILE={}: a certificate rustls cannot use",
                ca_file.display()
            )
        })?;
    }
    let config = ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(config))
}

/// A 0/1 setting. Anything else is refused at startup rather than guessed.
fn flag(name: &str) -> Result<bool> {
    match settings::var(name).as_deref() {
        None | Some("0") | Some("false") => Ok(false),
        Some("1") | Some("true") => Ok(true),
        Some(v) => anyhow::bail!("{name}={v}: expected 1 or 0"),
    }
}
