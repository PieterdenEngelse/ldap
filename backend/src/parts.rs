//! Where OpenLDAP's parts are on the machine this app runs on, found live:
//! slapd from its systemd unit, the tools on PATH, the libraries slapd and
//! ldapsearch are linked against (ldd), the modules from cn=config's
//! olcModulePath. Nothing is assumed about the distribution's layout.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::admin;
use crate::config::Config;

/// The ldap* client tools OpenLDAP ships.
const CLIENT_TOOLS: [&str; 11] = [
    "ldapsearch",
    "ldapadd",
    "ldapmodify",
    "ldapdelete",
    "ldapmodrdn",
    "ldapcompare",
    "ldappasswd",
    "ldapwhoami",
    "ldapexop",
    "ldapurl",
    "ldapvc",
];

/// The slap* tools.
const SLAP_TOOLS: [&str; 10] = [
    "slapadd",
    "slapcat",
    "slapindex",
    "slapmodify",
    "slapacl",
    "slapauth",
    "slapdn",
    "slaptest",
    "slapschema",
    "slappasswd",
];

/// Libraries of interest in ldd's output: file name prefix, what it is.
const LIBRARIES: [(&str, &str); 6] = [
    ("libldap", "libldap: the LDAP client library"),
    ("liblber", "liblber: BER encoding"),
    ("liblmdb", "liblmdb: LMDB, the database"),
    ("libsasl2", "libsasl2: Cyrus SASL, the SASL mechanisms"),
    ("libssl", "libssl: OpenSSL, for TLS"),
    ("libgnutls", "libgnutls: GnuTLS, for TLS"),
];

#[derive(Serialize, Debug)]
pub struct Part {
    pub part: String,
    /// The path as found: on PATH, in the unit, in ldd's output.
    pub path: Option<String>,
    /// The file it really is, after symlinks.
    pub resolved: Option<String>,
    pub note: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct Parts {
    pub parts: Vec<Part>,
    pub error: Option<String>,
}

fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(name))
        .find(|p| p.is_file())
}

fn resolve(p: &Path) -> Option<String> {
    std::fs::canonicalize(p)
        .ok()
        .map(|r| r.to_string_lossy().into_owned())
}

fn part(name: &str, path: Option<PathBuf>, note: Option<String>) -> Part {
    Part {
        part: name.to_string(),
        resolved: path.as_deref().and_then(resolve),
        path: path.map(|p| p.to_string_lossy().into_owned()),
        note,
    }
}

/// A group of tools: where the first found lives, and which are missing.
fn tools(label: &str, names: &[&str], slapd: Option<&str>) -> Part {
    let found: Vec<(&str, PathBuf)> = names
        .iter()
        .filter_map(|n| which(n).map(|p| (*n, p)))
        .collect();
    let missing: Vec<&str> = names
        .iter()
        .filter(|n| !found.iter().any(|(f, _)| f == *n))
        .copied()
        .collect();
    let Some((_, first)) = found.first() else {
        return part(label, None, Some("none on PATH".into()));
    };
    let dir = first.parent().map(Path::to_path_buf);
    let real_dir = resolve(first).and_then(|r| {
        Path::new(&r)
            .parent()
            .map(|d| d.to_string_lossy().into_owned())
    });
    let links = slapd.is_some_and(|s| {
        found
            .iter()
            .filter(|(n, _)| n.starts_with("slap"))
            .all(|(_, p)| resolve(p).as_deref() == Some(s))
    });
    let mut note = vec![format!("{} found", found.len())];
    if links && label.starts_with("slap") {
        note.push("each is slapd itself under another name".into());
    }
    if !missing.is_empty() {
        note.push(format!("not found: {}", missing.join(", ")));
    }
    Part {
        part: label.to_string(),
        path: dir.map(|d| d.to_string_lossy().into_owned()),
        resolved: real_dir,
        note: Some(note.join("; ")),
    }
}

/// `ldd binary`'s lines as (file name, path).
async fn ldd(binary: &str) -> Vec<(String, String)> {
    admin::output(&["ldd", binary])
        .await
        .map(|out| {
            out.lines()
                .filter_map(|l| {
                    let (name, rest) = l.trim().split_once(" => ")?;
                    let path = rest.split_whitespace().next()?;
                    Some((name.to_string(), path.to_string()))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub async fn parts(cfg: &Config) -> Parts {
    let mut out = vec![];
    let mut error = None;

    // slapd: the program the unit starts.
    let slapd = match admin::find_unit().await {
        Ok((unit, props)) => props
            .get("ExecStart")
            .and_then(|e| e.split("path=").nth(1))
            .and_then(|r| r.split_whitespace().next())
            .map(|p| (unit, p.to_string())),
        Err(e) => {
            error = Some(e);
            None
        }
    };
    let slapd_real = slapd.as_ref().and_then(|(_, p)| resolve(Path::new(p)));
    out.push(part(
        "slapd, the server",
        slapd.as_ref().map(|(_, p)| PathBuf::from(p)),
        slapd.as_ref().map(|(u, _)| format!("started by {u}")),
    ));
    out.push(tools("ldap* client tools", &CLIENT_TOOLS, None));
    out.push(tools("slap* tools", &SLAP_TOOLS, slapd_real.as_deref()));
    out.push(match which("lloadd") {
        Some(p) => part("lloadd, the load balancer", Some(p), None),
        None => part(
            "lloadd, the load balancer",
            None,
            Some("not installed - optional, new in 2.6".into()),
        ),
    });

    // Libraries: slapd's, plus ldapsearch's for the client side.
    let mut linked = vec![];
    if let Some((_, p)) = &slapd {
        linked.extend(ldd(p).await);
    }
    if let Some(p) = which("ldapsearch") {
        linked.extend(ldd(&p.to_string_lossy()).await);
    }
    for (prefix, label) in LIBRARIES {
        if let Some((_, path)) = linked.iter().find(|(n, _)| n.starts_with(prefix)) {
            out.push(part(label, Some(PathBuf::from(path)), None));
        } else if prefix == "liblmdb" && slapd.is_some() {
            out.push(part(
                label,
                None,
                Some("built into slapd: not a separate library here".into()),
            ));
        }
    }

    // Modules: olcModulePath, when cn=config can be read.
    let tree = admin::config_tree(cfg).await;
    let dir = tree.entries.iter().find_map(|e| {
        e.attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("olcModulePath"))
            .and_then(|(_, v)| v.first().cloned())
    });
    match dir {
        Some(d) => {
            let mut files: Vec<String> = std::fs::read_dir(&d)
                .map(|it| {
                    it.filter_map(|e| e.ok())
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .filter(|n| n.ends_with(".so"))
                        .map(|n| n.trim_end_matches(".so").to_string())
                        .collect()
                })
                .unwrap_or_default();
            files.sort();
            out.push(part(
                "modules (olcModulePath)",
                Some(PathBuf::from(&d)),
                Some(if files.is_empty() {
                    "no .so files".into()
                } else {
                    files.join(", ")
                }),
            ));
        }
        None => out.push(part(
            "modules (olcModulePath)",
            None,
            Some("cn=config cannot be read, or no module path is set".into()),
        )),
    }
    Parts { parts: out, error }
}
