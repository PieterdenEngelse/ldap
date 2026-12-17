//! Every setting this app reads, in one registry.
//!
//! Same rule as glpi-inv: nothing reads an `LDAP_APP_*` variable with `env::var`
//! directly - it goes through [`var`], so this table is the complete list and
//! an env template can be generated from it. A test enforces that.

/// One environment setting.
pub struct Setting {
    pub name: &'static str,
    pub default: Option<&'static str>,
    pub help: &'static str,
}

pub const SETTINGS: &[Setting] = &[
    Setting {
        name: "LDAP_APP_LISTEN",
        default: Some("127.0.0.1:3300"),
        help: "Address the backend listens on. Loopback by default.",
    },
    Setting {
        name: "LDAP_APP_STATIC_DIR",
        default: None,
        help: "Directory holding the built web bundle (index.html). Unset: web/ beside the program, where every installer puts it; without one there, API only.",
    },
    Setting {
        name: "LDAP_APP_URL",
        default: Some("ldap://127.0.0.1:389"),
        help: "The directory server to talk to.",
    },
    Setting {
        name: "LDAP_APP_BASE_DN",
        default: None,
        help: "Search base, e.g. dc=example,dc=org.",
    },
    Setting {
        name: "LDAP_APP_STARTTLS",
        default: Some("0"),
        help: "1: upgrade an ldap:// connection to TLS with StartTLS, and fail if the server cannot. An ldaps:// URL is TLS from the start and ignores this.",
    },
    Setting {
        name: "LDAP_APP_TLS_NO_VERIFY",
        default: Some("0"),
        help: "1: accept any server certificate - for a lab server with a self-signed one. Otherwise the certificate must chain to the system's trusted CAs.",
    },
    Setting {
        name: "LDAP_APP_LOG_DIR",
        default: None,
        help: "Where the status light's log is kept, one file per colour. Unset: $XDG_STATE_HOME/ldap/logs, else ~/.local/state/ldap/logs.",
    },
    Setting {
        name: "LDAP_APP_CA_FILE",
        default: None,
        help: "PEM file of extra CA certificates to trust for ldaps:// and StartTLS, on top of the system's - e.g. /var/lib/local-ca/ca.pem, the CA that signs this box's slapd certificate.",
    },
    Setting {
        name: "LDAP_APP_ADMIN_URL",
        default: None,
        help: "Optional admin connection, for the Config and Monitor pages' live values (cn=config, cn=Monitor). ldapi:/// is the server's local socket with SASL EXTERNAL - no password, the app must run on the server's machine, and the server's access rules must let this user's peercred identity read. An ldap:// or ldaps:// URL needs LDAP_APP_ADMIN_BIND_DN. Unset: those pages show documented defaults.",
    },
    Setting {
        name: "LDAP_APP_ADMIN_BIND_DN",
        default: None,
        help: "Bind DN for LDAP_APP_ADMIN_URL, an account with read access to cn=config and cn=Monitor. Unset: SASL EXTERNAL.",
    },
    Setting {
        name: "LDAP_APP_ADMIN_PASSWORD",
        default: None,
        help: "Password for LDAP_APP_ADMIN_BIND_DN. Keep it in the env file (chmod 600), never in the repository.",
    },
    Setting {
        name: "LDAP_APP_NIXOS_CONFIG",
        default: None,
        help: "The NixOS file declaring services.openldap, e.g. /etc/nixos/openldap.nix. Set: each prepared config change is also shown in its NixOS form with the rebuild command. The app only names the file; it never writes it.",
    },
    Setting {
        name: "LDAP_APP_SLAPD_UNIT",
        default: None,
        help: "The systemd unit running slapd, for the Monitor page's service and log. Unset: the first of slapd.service and openldap.service that exists.",
    },
    Setting {
        name: "LDAP_APP_DS389_UNIT",
        default: None,
        help: "The systemd system unit running 389 DS, for the 389 DS page's server link. Unset: the first that exists of dirsrv@*.service (a package install), podman-ds389.service and podman-dirsrv.service (containers).",
    },
    Setting {
        name: "LDAP_APP_REPO_DIR",
        // The checkout the binary was built from - where `just deploy` runs.
        default: Some(concat!(env!("CARGO_MANIFEST_DIR"), "/..")),
        help: "The repository the Home page's just deploy and just install-service run in.",
    },
    Setting {
        name: "LDAP_APP_TOOLS_PATH",
        default: None,
        help: "More folders where the GUI page looks for desktop programs, before PATH; separated like PATH (; on Windows, : elsewhere). The Windows MSI sets it in the machine-wide settings file for the tools it installed.",
    },
    Setting {
        name: "LDAP_APP_PHPLDAPADMIN_URL",
        default: None,
        help: "Where phpLDAPadmin is served, e.g. http://localhost/phpldapadmin. Set: the GUI page links its name there. Unset: no link.",
    },
    Setting {
        name: "LDAP_APP_LAM_URL",
        default: None,
        help: "Where LDAP Account Manager is served, e.g. http://localhost/lam. Set: the GUI page links its name there. Unset: no link.",
    },
    Setting {
        name: "LDAP_APP_DS389_CONSOLE_URL",
        default: None,
        help: "Where the 389 DS web console is served: Cockpit's address plus /389-console, e.g. https://localhost:9090/389-console. Set: the GUI page links its name there. Unset: no link.",
    },
    Setting {
        name: "LDAP_APP_COCKPIT_URL",
        default: None,
        help: "Where Cockpit is served, e.g. https://localhost:9090. Set: the GUI page links its name there. Unset: no link.",
    },
];

/// The value of a registered setting: the environment, else its default.
///
/// Panics on an unregistered name - that is a programming error, and the
/// point of the registry is that it cannot happen quietly.
pub fn var(name: &str) -> Option<String> {
    let s = SETTINGS
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("setting {name} is not registered in settings.rs"));
    match std::env::var(name) {
        Ok(v) if !v.is_empty() => Some(v),
        _ => s.default.map(str::to_string),
    }
}

/// An env file listing every setting, commented with its help text.
pub fn env_template() -> String {
    let mut out = String::new();
    for s in SETTINGS {
        out.push_str(&format!("# {}\n", s.help));
        match s.default {
            Some(d) => out.push_str(&format!("#{}={d}\n\n", s.name)),
            None => out.push_str(&format!("{}=\n\n", s.name)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No source file reads an LDAP_APP_ variable behind the registry's back.
    #[test]
    fn no_stray_env_reads() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let needle = ["env::var(\"", "LDAP_APP"].concat();
        let mut stack = vec![std::path::PathBuf::from(dir)];
        while let Some(p) = stack.pop() {
            for e in std::fs::read_dir(&p).unwrap() {
                let path = e.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    assert!(
                        !text.contains(&needle),
                        "{} reads an LDAP_APP_ variable directly; use settings::var",
                        path.display()
                    );
                }
            }
        }
    }

    #[test]
    fn names_are_unique() {
        for (i, a) in SETTINGS.iter().enumerate() {
            assert!(
                SETTINGS[i + 1..].iter().all(|b| b.name != a.name),
                "{} registered twice",
                a.name
            );
        }
    }
}
