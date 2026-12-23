//! The Identity provider pages' "This box" tile: which identity providers
//! (SSO servers) are installed or running on this machine, and what they
//! tell about themselves.
//!
//! Nothing here needs an administrator: the page shows what an ordinary
//! user can see, and says what it could not read. Every check is one an
//! administrator could run by hand, and the page lists them.
//!
//! - systemd units, system and user, loaded or only installed, whose name
//!   is a known provider's (NixOS's oci-containers units, podman-NAME, too);
//! - processes, from /proc (Linux) or Win32_Process (Windows);
//! - containers the user's podman or docker can list;
//! - Windows services (AD FS is the adfssrv service);
//! - the provider's program on PATH and its usual folders and config files;
//!   a readable config file gives its ldap:// addresses and its LDAP lines,
//!   never a line naming a password, secret or key;
//! - an OpenID Connect discovery document on the local ports these servers
//!   use, fetched with curl (TLS not verified: it is public metadata from
//!   this machine itself);
//! - the machine's own side: Kerberos tickets and realm, SSSD and authd on
//!   Linux, the domain and Entra ID join on Windows.

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use serde::Serialize;

#[derive(Serialize, Debug, Clone, Default)]
pub struct Report {
    pub os: &'static str,
    /// Providers with any trace on this machine.
    pub providers: Vec<Provider>,
    /// The known providers that left no trace.
    pub not_found: Vec<&'static str>,
    /// OIDC discovery documents no known provider claims.
    pub other_oidc: Vec<Discovery>,
    /// The machine's own side: Kerberos, SSSD, domain, Entra ID.
    pub machine: Vec<Fact>,
    /// What was looked at, in the order it was done.
    pub checks: Vec<String>,
    /// What could not be read, and why.
    pub limits: Vec<String>,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Provider {
    pub name: &'static str,
    pub speaks: &'static str,
    /// Running: an active unit or service, a process, a running container
    /// or a discovery document that answers.
    pub active: bool,
    pub units: Vec<Unit>,
    pub processes: Vec<Proc>,
    pub containers: Vec<Container>,
    /// Program on PATH, or the usual install folder.
    pub installed: Vec<String>,
    pub configs: Vec<ConfigFile>,
    pub discovery: Vec<Discovery>,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Unit {
    pub name: String,
    /// "system", "user" or "windows service".
    pub scope: &'static str,
    pub active_state: String,
    pub sub_state: String,
    pub since: String,
    pub main_pid: String,
    pub file: String,
    pub exec: String,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Proc {
    pub pid: u32,
    pub user: String,
    pub command: String,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Container {
    pub engine: &'static str,
    pub name: String,
    pub image: String,
    pub state: String,
    pub ports: String,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct ConfigFile {
    pub path: String,
    pub readable: bool,
    pub ldap_urls: Vec<String>,
    /// Lines that mention LDAP, users or groups; secrets left out.
    pub lines: Vec<String>,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Discovery {
    pub url: String,
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub userinfo_endpoint: String,
    pub jwks_uri: String,
    pub end_session_endpoint: String,
    pub scopes: Vec<String>,
    pub claims: Vec<String>,
    pub grant_types: Vec<String>,
    pub signing_algs: Vec<String>,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Fact {
    pub label: String,
    pub value: String,
}

/// A probe's outcome: which provider (None: the generic ports), port,
/// path, and the answer (None: curl could not run).
type Probed<'a> = (Option<usize>, u16, &'a str, Option<Result<Discovery, ()>>);

/// A provider this page knows how to find.
struct Known {
    name: &'static str,
    speaks: &'static str,
    /// Unit or service name stems: "keycloak" matches keycloak.service,
    /// keycloak-x.service and podman-keycloak.service.
    units: &'static [&'static str],
    /// Container image or name fragments.
    images: &'static [&'static str],
    /// Programs on PATH and install folders.
    programs: &'static [&'static str],
    folders: &'static [&'static str],
    configs: &'static [&'static str],
    /// (port, https, discovery path).
    probes: &'static [(u16, bool, &'static str)],
    /// Whether a process's argv is this provider.
    process: fn(&[String]) -> bool,
}

fn base(arg: &str) -> String {
    arg.rsplit(['/', '\\'])
        .next()
        .unwrap_or(arg)
        .trim_end_matches(".exe")
        .to_ascii_lowercase()
}

fn java_with(argv: &[String], needles: &[&str]) -> bool {
    argv.first().is_some_and(|a| base(a) == "java")
        && argv
            .iter()
            .any(|a| needles.iter().any(|n| a.to_ascii_lowercase().contains(n)))
}

const KNOWN: &[Known] = &[
    Known {
        name: "Keycloak",
        speaks: "OIDC, SAML, Kerberos",
        units: &["keycloak"],
        images: &["keycloak"],
        programs: &["kc.sh", "kc.bat"],
        folders: &[
            "/opt/keycloak",
            "C:\\keycloak",
            "C:\\Program Files\\Keycloak",
        ],
        configs: &[
            "/opt/keycloak/conf/keycloak.conf",
            "/etc/keycloak/keycloak.conf",
            "C:\\keycloak\\conf\\keycloak.conf",
        ],
        probes: &[
            (
                8080,
                false,
                "/realms/master/.well-known/openid-configuration",
            ),
            (
                8443,
                true,
                "/realms/master/.well-known/openid-configuration",
            ),
            (
                8080,
                false,
                "/auth/realms/master/.well-known/openid-configuration",
            ),
        ],
        process: |a| {
            java_with(a, &["keycloak"])
                || a.iter()
                    .any(|x| matches!(base(x).as_str(), "kc.sh" | "kc.bat"))
        },
    },
    Known {
        name: "Authentik",
        speaks: "OIDC, SAML, LDAP interface, proxy",
        units: &["authentik"],
        images: &["authentik"],
        programs: &["ak"],
        folders: &["/opt/authentik"],
        configs: &["/etc/authentik/config.yml"],
        probes: &[
            (9000, false, "/-/health/live/"),
            (9443, true, "/-/health/live/"),
        ],
        process: |a| {
            a.first().is_some_and(|x| base(x).starts_with("authentik"))
                || (a.first().is_some_and(|x| {
                    let b = base(x);
                    b.starts_with("python") || b == "gunicorn" || b == "celery"
                }) && a.iter().any(|x| x.contains("authentik")))
        },
    },
    Known {
        name: "Authelia",
        speaks: "OIDC, forward auth for a reverse proxy",
        units: &["authelia"],
        images: &["authelia"],
        programs: &["authelia"],
        folders: &[],
        configs: &[
            "/etc/authelia/configuration.yml",
            "/config/configuration.yml",
        ],
        probes: &[(9091, false, "/.well-known/openid-configuration")],
        process: |a| a.first().is_some_and(|x| base(x) == "authelia"),
    },
    Known {
        name: "Dex",
        speaks: "OIDC",
        units: &["dex"],
        images: &["dexidp/dex"],
        programs: &["dex"],
        folders: &[],
        configs: &["/etc/dex/config.yaml", "/etc/dex/config.yml"],
        probes: &[
            (5556, false, "/dex/.well-known/openid-configuration"),
            (5556, false, "/.well-known/openid-configuration"),
        ],
        process: |a| a.first().is_some_and(|x| base(x) == "dex"),
    },
    Known {
        name: "Kanidm",
        speaks: "OIDC, LDAP (read-only), RADIUS",
        units: &["kanidm"],
        images: &["kanidm/server"],
        programs: &["kanidmd"],
        folders: &["/var/lib/kanidm"],
        configs: &["/etc/kanidm/server.toml", "/data/server.toml"],
        probes: &[(8443, true, "/status")],
        process: |a| a.first().is_some_and(|x| base(x) == "kanidmd"),
    },
    Known {
        name: "ZITADEL",
        speaks: "OIDC, SAML",
        units: &["zitadel"],
        images: &["zitadel"],
        programs: &["zitadel"],
        folders: &[],
        configs: &["/etc/zitadel/config.yaml"],
        probes: &[(8080, false, "/.well-known/openid-configuration")],
        process: |a| a.first().is_some_and(|x| base(x) == "zitadel"),
    },
    Known {
        name: "LemonLDAP::NG",
        speaks: "SAML, OIDC, CAS, Kerberos",
        units: &["lemonldap-ng", "llng-fastcgi-server", "lemonldap"],
        images: &["lemonldap"],
        programs: &["llng-fastcgi-server"],
        folders: &["/usr/share/lemonldap-ng", "/var/lib/lemonldap-ng"],
        configs: &["/etc/lemonldap-ng/lemonldap-ng.ini"],
        probes: &[],
        process: |a| {
            a.iter()
                .any(|x| x.contains("llng-fastcgi-server") || x.contains("lemonldap"))
        },
    },
    Known {
        name: "Shibboleth IdP",
        speaks: "SAML",
        units: &["shibboleth-idp", "shibboleth"],
        images: &["shibboleth"],
        programs: &[],
        folders: &["/opt/shibboleth-idp", "C:\\Program Files\\Shibboleth\\IdP"],
        configs: &[
            "/opt/shibboleth-idp/conf/ldap.properties",
            "/opt/shibboleth-idp/conf/idp.properties",
        ],
        probes: &[(8080, false, "/idp/shibboleth")],
        process: |a| java_with(a, &["idp.home", "shibboleth"]),
    },
    Known {
        name: "Apereo CAS",
        speaks: "CAS, SAML, OIDC",
        units: &["cas"],
        images: &["apereo/cas"],
        programs: &[],
        folders: &["/etc/cas"],
        configs: &[
            "/etc/cas/config/cas.properties",
            "/etc/cas/config/application.yml",
        ],
        probes: &[(8443, true, "/cas/oidc/.well-known/openid-configuration")],
        process: |a| java_with(a, &["cas.war", "org.apereo.cas"]),
    },
    Known {
        name: "Ory Hydra",
        speaks: "OIDC",
        units: &["hydra"],
        images: &["oryd/hydra"],
        programs: &["hydra"],
        folders: &[],
        configs: &["/etc/hydra/hydra.yml", "/etc/config/hydra/hydra.yml"],
        probes: &[(4444, false, "/.well-known/openid-configuration")],
        process: |a| a.first().is_some_and(|x| base(x) == "hydra"),
    },
    Known {
        name: "AD FS",
        speaks: "SAML, OIDC, WS-Federation, Kerberos",
        units: &["adfssrv"],
        images: &[],
        programs: &[],
        folders: &["C:\\Windows\\ADFS"],
        configs: &[],
        probes: &[(443, true, "/adfs/.well-known/openid-configuration")],
        process: |a| {
            a.first()
                .is_some_and(|x| base(x) == "microsoft.identityserver.servicehost")
        },
    },
];

/// Ports tried for a discovery document no known provider claims.
const GENERIC_PORTS: &[(u16, bool)] = &[
    (80, false),
    (443, true),
    (8080, false),
    (8443, true),
    (9000, false),
    (8180, false),
    (8081, false),
];

/// Whether a unit or service name is one of the stems.
fn unit_matches(name: &str, stems: &[&str]) -> bool {
    let n = name.to_ascii_lowercase();
    let stem = n.trim_end_matches(".service");
    let stem = stem
        .strip_prefix("podman-")
        .or_else(|| stem.strip_prefix("docker-"))
        .or_else(|| stem.strip_prefix("container-"))
        .unwrap_or(stem);
    stems.iter().any(|s| {
        stem == *s
            || [b'-', b'@', b'_', b'.'].iter().any(|c| {
                stem.len() > s.len() && stem.starts_with(s) && stem.as_bytes()[s.len()] == *c
            })
    })
}

fn run(argv: &[&str]) -> Option<String> {
    let out = Command::new(argv[0]).args(&argv[1..]).output().ok()?;
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() && s.trim().is_empty() {
        s = String::from_utf8_lossy(&out.stderr).into_owned();
    }
    Some(s)
}

fn on_path(program: &str) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(program))
        .find(|p| p.is_file())
        .map(|p| p.display().to_string())
}

pub fn get() -> Report {
    let mut r = Report {
        os: std::env::consts::OS,
        ..Default::default()
    };
    let windows = cfg!(windows);
    let units = if windows {
        windows_services(&mut r)
    } else {
        systemd_units(&mut r)
    };
    let procs = if windows {
        windows_processes(&mut r)
    } else {
        linux_processes(&mut r)
    };
    let containers = containers(&mut r);

    // Discovery, all probes at once: each waits up to two seconds.
    let mut probes: Vec<(Option<usize>, u16, bool, &str)> = Vec::new();
    for (i, k) in KNOWN.iter().enumerate() {
        for &(port, tls, path) in k.probes {
            probes.push((Some(i), port, tls, path));
        }
    }
    for &(port, tls) in GENERIC_PORTS {
        probes.push((None, port, tls, "/.well-known/openid-configuration"));
    }
    probes.retain(|p| listening(p.1));
    r.checks.push(format!(
        "OIDC discovery and health addresses on 127.0.0.1, on the ports that accept a connection ({}), fetched with curl",
        {
            let mut ports: Vec<u16> = probes.iter().map(|p| p.1).collect();
            ports.sort_unstable();
            ports.dedup();
            if ports.is_empty() { "none of the usual ones".to_string() } else { ports.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ") }
        }
    ));
    let curl = if windows { "curl.exe" } else { "curl" };
    let have_curl = on_path(curl).is_some();
    if !have_curl && !probes.is_empty() {
        r.limits.push(format!(
            "{curl} is not on PATH, so no discovery document was fetched."
        ));
    }
    let results: Vec<Probed> = if have_curl {
        std::thread::scope(|s| {
            let handles: Vec<_> = probes
                .iter()
                .map(|&(i, port, tls, path)| {
                    s.spawn(move || (i, port, path, fetch(curl, port, tls, path)))
                })
                .collect();
            handles.into_iter().filter_map(|h| h.join().ok()).collect()
        })
    } else {
        Vec::new()
    };

    let mut seen_issuers: Vec<String> = Vec::new();
    for (i, k) in KNOWN.iter().enumerate() {
        let mut p = Provider {
            name: k.name,
            speaks: k.speaks,
            ..Default::default()
        };
        p.units = units
            .iter()
            .filter(|u| unit_matches(&u.name, k.units))
            .cloned()
            .collect();
        p.processes = procs
            .iter()
            .filter(|(argv, _)| (k.process)(argv))
            .map(|(_, pr)| pr.clone())
            .collect();
        p.containers = containers
            .iter()
            .filter(|c| {
                let hay = format!("{} {}", c.image, c.name).to_ascii_lowercase();
                k.images.iter().any(|n| hay.contains(n))
            })
            .cloned()
            .collect();
        for prog in k.programs {
            if let Some(path) = on_path(prog) {
                p.installed.push(path);
            }
        }
        for f in k.folders {
            if Path::new(f).is_dir() {
                p.installed.push(f.to_string());
            }
        }
        for c in k.configs {
            if Path::new(c).exists() {
                p.configs.push(config_file(c));
            }
        }
        for (_, _, _, res) in results.iter().filter(|x| x.0 == Some(i)) {
            if let Some(Ok(d)) = res {
                if !d.issuer.is_empty() {
                    seen_issuers.push(d.issuer.clone());
                }
                p.discovery.push(d.clone());
            }
        }
        // A provider is only claimed from an answer on its own port when
        // something else on the machine points at it too; the Keycloak path
        // on 8080 is specific enough to stand alone.
        p.active =
            p.units.iter().any(|u| {
                u.active_state == "active" || u.active_state.eq_ignore_ascii_case("running")
            }) || !p.processes.is_empty()
                || p.containers.iter().any(|c| {
                    c.state.to_ascii_lowercase().starts_with("running")
                        || c.state.to_ascii_lowercase().starts_with("up")
                })
                || !p.discovery.is_empty();
        let trace = !p.units.is_empty()
            || !p.processes.is_empty()
            || !p.containers.is_empty()
            || !p.installed.is_empty()
            || !p.configs.is_empty()
            || !p.discovery.is_empty();
        if trace {
            r.providers.push(p);
        } else {
            r.not_found.push(k.name);
        }
    }
    for (_, _, _, res) in results.iter().filter(|x| x.0.is_none()) {
        if let Some(Ok(d)) = res {
            if !seen_issuers.contains(&d.issuer)
                && !r.other_oidc.iter().any(|o| o.issuer == d.issuer)
            {
                r.other_oidc.push(d.clone());
            }
        }
    }
    r.providers.sort_by_key(|p| !p.active);
    machine(&mut r);
    r
}

fn listening(port: u16) -> bool {
    use std::net::{SocketAddr, TcpStream};
    let a = SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&a, Duration::from_millis(300)).is_ok()
}

/// GET a discovery or health address. Ok(Discovery) for a JSON document
/// with an issuer, or for a health address that answers 2xx (then only the
/// url is set); Err for anything else; None when curl could not run.
fn fetch(curl: &str, port: u16, tls: bool, path: &str) -> Option<Result<Discovery, ()>> {
    let url = format!(
        "{}://127.0.0.1:{port}{path}",
        if tls { "https" } else { "http" }
    );
    let out = Command::new(curl)
        .args(["-sk", "-m", "2", "-w", "\n%{http_code}", &url])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, code) = text.rsplit_once('\n').unwrap_or(("", ""));
    let ok = code.starts_with('2');
    if !ok {
        return Some(Err(()));
    }
    if !path.contains("openid-configuration") {
        // A health or metadata address: answering is the finding.
        let is_saml = path.ends_with("/idp/shibboleth") && body.contains("EntityDescriptor");
        if path.ends_with("/idp/shibboleth") && !is_saml {
            return Some(Err(()));
        }
        return Some(Ok(Discovery {
            url,
            ..Default::default()
        }));
    }
    let Ok(v) = serde_json::from_str::<serde_json::Value>(body) else {
        return Some(Err(()));
    };
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let list = |k: &str| {
        v.get(k)
            .and_then(|x| x.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    let d = Discovery {
        url,
        issuer: s("issuer"),
        authorization_endpoint: s("authorization_endpoint"),
        token_endpoint: s("token_endpoint"),
        userinfo_endpoint: s("userinfo_endpoint"),
        jwks_uri: s("jwks_uri"),
        end_session_endpoint: s("end_session_endpoint"),
        scopes: list("scopes_supported"),
        claims: list("claims_supported"),
        grant_types: list("grant_types_supported"),
        signing_algs: list("id_token_signing_alg_values_supported"),
    };
    if d.issuer.is_empty() {
        return Some(Err(()));
    }
    Some(Ok(d))
}

/// A config file: whether it can be read, its ldap:// addresses, and its
/// lines about LDAP, users and groups - never one naming a secret.
fn config_file(path: &str) -> ConfigFile {
    let mut c = ConfigFile {
        path: path.to_string(),
        ..Default::default()
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        return c;
    };
    c.readable = true;
    for word in
        text.split(|ch: char| ch.is_whitespace() || matches!(ch, '"' | '\'' | ',' | '<' | '>'))
    {
        if (word.starts_with("ldap://") || word.starts_with("ldaps://"))
            && !c.ldap_urls.iter().any(|u| u == word)
        {
            c.ldap_urls.push(word.to_string());
        }
    }
    const SECRET: [&str; 5] = ["password", "secret", "credential", "key", "token"];
    const ABOUT: [&str; 8] = [
        "ldap",
        "base_dn",
        "basedn",
        "users",
        "groups",
        "user_filter",
        "group_filter",
        "hostname",
    ];
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let low = l.to_ascii_lowercase();
        if SECRET.iter().any(|s| low.contains(s)) {
            continue;
        }
        if ABOUT.iter().any(|a| low.contains(a)) && c.lines.len() < 16 {
            c.lines.push(l.chars().take(200).collect());
        }
    }
    c
}

/// systemd units, system and user, loaded or only installed.
fn systemd_units(r: &mut Report) -> Vec<Unit> {
    let mut out = Vec::new();
    if on_path("systemctl").is_none() {
        r.limits
            .push("systemctl is not on PATH: no systemd units were looked at.".into());
        return out;
    }
    r.checks.push("systemd units, system and user, loaded or only installed (systemctl list-units --all, list-unit-files)".into());
    let stems: Vec<&str> = KNOWN.iter().flat_map(|k| k.units.iter().copied()).collect();
    for (scope, flag) in [("system", None), ("user", Some("--user"))] {
        let mut names: Vec<String> = Vec::new();
        for sub in ["list-units", "list-unit-files"] {
            let mut argv = vec!["systemctl"];
            argv.extend(flag);
            argv.extend([
                sub,
                "--all",
                "--type=service",
                "--no-legend",
                "--plain",
                "--no-pager",
            ]);
            if sub == "list-unit-files" {
                argv.retain(|a| *a != "--all");
            }
            for line in run(&argv).unwrap_or_default().lines() {
                if let Some(n) = line.split_whitespace().next() {
                    if unit_matches(n, &stems) && !names.iter().any(|x| x == n) {
                        names.push(n.to_string());
                    }
                }
            }
        }
        for n in names {
            let mut argv = vec!["systemctl"];
            argv.extend(flag);
            argv.extend(["show", n.as_str(), "--property=ActiveState,SubState,ActiveEnterTimestamp,MainPID,FragmentPath,ExecStart"]);
            let text = run(&argv).unwrap_or_default();
            let get = |k: &str| {
                text.lines()
                    .find_map(|l| l.strip_prefix(&format!("{k}=")))
                    .unwrap_or("")
                    .to_string()
            };
            // ExecStart reads "{ path=... ; argv[]=... ; ... }": keep argv[].
            let exec = get("ExecStart");
            let exec = exec
                .split("argv[]=")
                .nth(1)
                .map(|s| s.split(" ;").next().unwrap_or(s).trim().to_string())
                .unwrap_or(exec);
            out.push(Unit {
                name: n,
                scope,
                active_state: get("ActiveState"),
                sub_state: get("SubState"),
                since: get("ActiveEnterTimestamp"),
                main_pid: get("MainPID"),
                file: get("FragmentPath"),
                exec: exec.chars().take(300).collect(),
            });
        }
    }
    out
}

/// Every process's argv and owner, from /proc.
fn linux_processes(r: &mut Report) -> Vec<(Vec<String>, Proc)> {
    let mut out = Vec::new();
    let Ok(dir) = std::fs::read_dir("/proc") else {
        r.limits
            .push("/proc could not be read: no processes were looked at.".into());
        return out;
    };
    r.checks
        .push("every process's command line, from /proc".into());
    let me = std::process::id();
    for e in dir.flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if pid == me {
            continue;
        }
        let Ok(raw) = std::fs::read(e.path().join("cmdline")) else {
            continue;
        };
        let argv: Vec<String> = raw
            .split(|b| *b == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect();
        if argv.is_empty() {
            continue;
        }
        let uid = std::fs::read_to_string(e.path().join("status"))
            .ok()
            .and_then(|s| {
                s.lines().find_map(|l| {
                    l.strip_prefix("Uid:")
                        .map(|v| v.split_whitespace().next().unwrap_or("").to_string())
                })
            })
            .unwrap_or_default();
        let command: String = argv.join(" ").chars().take(300).collect();
        out.push((
            argv,
            Proc {
                pid,
                user: user_name(&uid),
                command,
            },
        ));
    }
    out
}

fn user_name(uid: &str) -> String {
    std::fs::read_to_string("/etc/passwd")
        .ok()
        .and_then(|t| {
            t.lines().find_map(|l| {
                let f: Vec<&str> = l.split(':').collect();
                (f.len() > 2 && f[2] == uid).then(|| f[0].to_string())
            })
        })
        .unwrap_or_else(|| format!("uid {uid}"))
}

/// Windows services whose name is a known provider's.
fn windows_services(r: &mut Report) -> Vec<Unit> {
    r.checks.push("Windows services (Get-Service)".into());
    let text = run(&["powershell.exe", "-NoProfile", "-Command", "Get-CimInstance Win32_Service | Select-Object Name,State,StartMode,PathName,ProcessId | ConvertTo-Json -Compress"]).unwrap_or_default();
    let stems: Vec<&str> = KNOWN.iter().flat_map(|k| k.units.iter().copied()).collect();
    let v: serde_json::Value = serde_json::from_str(text.trim()).unwrap_or_default();
    let items = match v {
        serde_json::Value::Array(a) => a,
        o @ serde_json::Value::Object(_) => vec![o],
        _ => {
            r.limits
                .push("The Windows service list could not be read.".into());
            Vec::new()
        }
    };
    let s = |o: &serde_json::Value, k: &str| match o.get(k) {
        Some(serde_json::Value::String(x)) => x.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => String::new(),
    };
    items
        .iter()
        .filter(|o| unit_matches(&s(o, "Name"), &stems))
        .map(|o| Unit {
            name: s(o, "Name"),
            scope: "windows service",
            active_state: s(o, "State"),
            sub_state: s(o, "StartMode"),
            main_pid: s(o, "ProcessId"),
            exec: s(o, "PathName"),
            ..Default::default()
        })
        .collect()
}

fn windows_processes(r: &mut Report) -> Vec<(Vec<String>, Proc)> {
    r.checks
        .push("every process's command line (Win32_Process)".into());
    let text = run(&["powershell.exe", "-NoProfile", "-Command", "Get-CimInstance Win32_Process | Select-Object ProcessId,ExecutablePath,CommandLine | ConvertTo-Json -Compress"]).unwrap_or_default();
    let v: serde_json::Value = serde_json::from_str(text.trim()).unwrap_or_default();
    let Some(items) = v.as_array() else {
        r.limits
            .push("The Windows process list could not be read.".into());
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|o| {
            let cmd = o.get("CommandLine").and_then(|x| x.as_str()).unwrap_or("");
            let exe = o
                .get("ExecutablePath")
                .and_then(|x| x.as_str())
                .unwrap_or("");
            if cmd.is_empty() && exe.is_empty() {
                return None;
            }
            let mut argv: Vec<String> = vec![if exe.is_empty() {
                cmd.split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_matches('"')
                    .to_string()
            } else {
                exe.to_string()
            }];
            argv.extend(cmd.split_whitespace().skip(1).map(String::from));
            let pid = o.get("ProcessId").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            Some((
                argv,
                Proc {
                    pid,
                    user: String::new(),
                    command: cmd.chars().take(300).collect(),
                },
            ))
        })
        .collect()
}

/// Containers the user's podman and docker list, running or not.
fn containers(r: &mut Report) -> Vec<Container> {
    let mut out = Vec::new();
    for engine in ["podman", "docker"] {
        let prog = if cfg!(windows) {
            format!("{engine}.exe")
        } else {
            engine.to_string()
        };
        if on_path(&prog).is_none() {
            continue;
        }
        r.checks
            .push(format!("containers, running or stopped ({engine} ps -a)"));
        let Ok(o) = Command::new(&prog)
            .args([
                "ps",
                "-a",
                "--format",
                "{{.Names}}\t{{.Image}}\t{{.Status}}\t{{.Ports}}",
            ])
            .output()
        else {
            continue;
        };
        if !o.status.success() {
            let err = String::from_utf8_lossy(&o.stderr);
            r.limits.push(format!(
                "{engine} ps failed: {}",
                err.lines().next().unwrap_or("").trim()
            ));
            continue;
        }
        for line in String::from_utf8_lossy(&o.stdout).lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() >= 3 {
                out.push(Container {
                    engine,
                    name: f[0].into(),
                    image: f[1].into(),
                    state: f[2].into(),
                    ports: f.get(3).copied().unwrap_or("").into(),
                });
            }
        }
        if engine == "podman" && !cfg!(windows) {
            r.limits.push("podman ps lists this user's containers only; root's (rootful podman, NixOS oci-containers) show up as their podman-NAME.service unit instead.".into());
        }
    }
    out
}

/// The machine's own side: Kerberos, and how it takes its accounts.
fn machine(r: &mut Report) {
    let fact = |r: &mut Report, label: &str, value: String| {
        r.machine.push(Fact {
            label: label.into(),
            value: value.trim().to_string(),
        })
    };
    let klist = if cfg!(windows) { "klist.exe" } else { "klist" };
    if on_path(klist).is_some() || cfg!(windows) {
        r.checks
            .push("Kerberos tickets of the user the app runs as (klist)".into());
        let t = run(&[klist]).unwrap_or_default();
        let t: String = t.lines().take(12).collect::<Vec<_>>().join("\n");
        fact(
            r,
            "Kerberos tickets (klist)",
            if t.trim().is_empty() {
                "no answer".into()
            } else {
                t
            },
        );
    } else {
        r.limits
            .push("klist is not on PATH: Kerberos tickets were not looked at.".into());
    }
    if cfg!(windows) {
        r.checks
            .push("domain and Entra ID join (dsregcmd /status)".into());
        let t = run(&["dsregcmd.exe", "/status"]).unwrap_or_default();
        let keep = [
            "AzureAdJoined",
            "EnterpriseJoined",
            "DomainJoined",
            "DomainName",
            "TenantName",
            "AzureAdPrt ",
            "AzureAdPrtUpdateTime",
            "WorkplaceJoined",
        ];
        let lines: Vec<String> = t
            .lines()
            .map(str::trim)
            .filter(|l| {
                keep.iter()
                    .any(|k| l.starts_with(k.trim()) && l.contains(':'))
            })
            .map(String::from)
            .collect();
        fact(
            r,
            "Domain and Entra ID join (dsregcmd /status)",
            if lines.is_empty() {
                "no answer".into()
            } else {
                lines.join("\n")
            },
        );
        if let Ok(d) = std::env::var("USERDNSDOMAIN") {
            fact(r, "Logged-in user's domain (USERDNSDOMAIN)", d);
        }
        return;
    }
    if let Ok(t) = std::fs::read_to_string("/etc/krb5.conf") {
        let realm = t.lines().find_map(|l| {
            let l = l.trim();
            l.strip_prefix("default_realm")
                .map(|v| v.trim_start_matches([' ', '=']).trim().to_string())
        });
        fact(
            r,
            "Kerberos realm (/etc/krb5.conf default_realm)",
            realm.unwrap_or_else(|| "not set".into()),
        );
    } else {
        fact(
            r,
            "Kerberos realm",
            "/etc/krb5.conf does not exist or cannot be read".into(),
        );
    }
    if let Ok(t) = std::fs::read_to_string("/etc/nsswitch.conf") {
        let l = t
            .lines()
            .find(|l| l.trim_start().starts_with("passwd:"))
            .unwrap_or("passwd: (no line)");
        fact(
            r,
            "Where accounts come from (/etc/nsswitch.conf)",
            l.to_string(),
        );
    }
    if on_path("systemctl").is_some() {
        r.checks.push("SSSD, authd, nslcd, a KDC and a Samba or FreeIPA domain controller (systemctl is-active)".into());
        for (label, unit) in [
            ("SSSD (sssd.service)", "sssd.service"),
            ("Ubuntu authd (authd.service)", "authd.service"),
            ("nslcd (nslcd.service)", "nslcd.service"),
            ("MIT Kerberos KDC (krb5kdc.service)", "krb5kdc.service"),
            ("Samba AD DC (samba.service)", "samba.service"),
            ("Samba AD DC (samba-ad-dc.service)", "samba-ad-dc.service"),
            ("FreeIPA server (ipa.service)", "ipa.service"),
        ] {
            let s = run(&["systemctl", "is-active", unit]).unwrap_or_default();
            let s = s.trim();
            if s != "inactive" && !s.is_empty() || unit == "sssd.service" {
                fact(r, label, s.to_string());
            }
        }
    }
    if Path::new("/etc/sssd/sssd.conf").exists()
        && std::fs::read_to_string("/etc/sssd/sssd.conf").is_err()
    {
        r.limits.push("/etc/sssd/sssd.conf is readable by root only, so its id_provider and auth_provider are not shown; `sudo grep _provider /etc/sssd/sssd.conf` shows them.".into());
    }
    if on_path("realm").is_some() {
        r.checks
            .push("domains this machine joined (realm list)".into());
        let t = run(&["realm", "list"]).unwrap_or_default();
        let t: String = t.lines().take(10).collect::<Vec<_>>().join("\n");
        fact(
            r,
            "Joined domains (realm list)",
            if t.trim().is_empty() {
                "none".into()
            } else {
                t
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_names() {
        assert!(unit_matches("keycloak.service", &["keycloak"]));
        assert!(unit_matches("podman-keycloak.service", &["keycloak"]));
        assert!(unit_matches("authelia-main.service", &["authelia"]));
        assert!(unit_matches("dex.service", &["dex"]));
        assert!(!unit_matches("dexter.service", &["dex"]));
        assert!(!unit_matches("index.service", &["dex"]));
        assert!(!unit_matches("cast.service", &["cas"]));
    }

    #[test]
    fn processes() {
        let k = |name: &str| KNOWN.iter().find(|k| k.name == name).unwrap();
        let v = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        assert!((k("Keycloak").process)(&v(
            "/usr/bin/java -Dkc.home.dir=/opt/keycloak -jar quarkus-run.jar"
        )));
        assert!(!(k("Keycloak").process)(&v("rg keycloak src")));
        assert!((k("Dex").process)(&v(
            "/usr/local/bin/dex serve /etc/dex/config.yaml"
        )));
        assert!(!(k("Dex").process)(&v("/usr/bin/index")));
        assert!((k("Authelia").process)(&v(
            "/nix/store/x-authelia/bin/authelia --config /etc/authelia/configuration.yml"
        )));
    }

    #[test]
    fn config_lines_leave_secrets_out() {
        let dir = std::env::temp_dir().join(format!("idp-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("c.yml");
        std::fs::write(&f, "ldap:\n  address: ldaps://ldap.example.org:636\n  base_dn: dc=example,dc=org\n  password: hunter2\n# ldap://commented\n").unwrap();
        let c = config_file(f.to_str().unwrap());
        assert!(c.readable);
        assert_eq!(
            c.ldap_urls,
            vec!["ldaps://ldap.example.org:636", "ldap://commented"]
        );
        assert!(c.lines.iter().all(|l| !l.contains("hunter2")));
        assert!(c.lines.iter().any(|l| l.contains("base_dn")));
        std::fs::remove_dir_all(dir).ok();
    }
}

#[cfg(test)]
mod live {
    #[test]
    #[ignore]
    fn print_this_box() {
        println!("{}", serde_json::to_string_pretty(&super::get()).unwrap());
    }
}
