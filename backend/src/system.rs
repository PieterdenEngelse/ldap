//! What the page adapts to: the operating system this backend runs on, how
//! it was started, and on Windows which of the MSI's servers and tools are
//! set up.
//!
//! The page is served from loopback, so this machine is the viewer's too.
//! The header shows the OpenDJ page instead of the OpenLDAP and 389 DS
//! ones on Windows (both are Linux servers), Home swaps its systemd tile
//! for one about the Windows install, and the GUI page points at the
//! installer instead of download pages.
//!
//! What is set up comes from the machine-wide settings file
//! (`%ProgramData%\ldap\env`, see envfile.rs): the MSI's components script
//! rewrites it on every install, change, repair and uninstall from what
//! actually exists - LDAP_APP_URL only while the OpenDJ service exists,
//! LDAP_APP_PHPLDAPADMIN_URL only while phpLDAPadmin's does, and each
//! desktop program's folder in LDAP_APP_TOOLS_PATH. So it is the
//! installer's own account of what it left, read fresh on every request;
//! a setting the user changed in their own file does not change it.

use std::path::PathBuf;

use serde::Serialize;

use crate::envfile;

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct System {
    /// `std::env::consts::OS`: "linux", "windows", "macos", ...
    pub os: &'static str,
    /// Started by systemd (it sets INVOCATION_ID for every unit it starts).
    pub systemd: bool,
    /// The machine-wide settings file, on Windows, whether or not it exists.
    pub machine_settings: Option<String>,
    /// What the Windows MSI set up. All false elsewhere.
    pub installed: Installed,
}

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Installed {
    pub opendj: bool,
    pub phpldapadmin: bool,
    pub studio: bool,
    /// JXplorer and LDAP Admin: one checkbox in the installer.
    pub browsers: bool,
    /// OpenDJ's address and base DN, as the installer set them.
    pub opendj_url: Option<String>,
    pub opendj_base_dn: Option<String>,
    pub phpldapadmin_url: Option<String>,
    /// Where the installer keeps OpenDJ (program and data) and the
    /// passwords: `%ProgramData%\ldap\...`. Set when OpenDJ is.
    pub opendj_folder: Option<String>,
    pub credentials_file: Option<String>,
}

pub fn get() -> System {
    let machine = envfile::machine_path();
    let pairs = machine
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| envfile::effective(envfile::parse(&t)))
        .unwrap_or_default();
    let mut installed = installed(&pairs);
    if installed.opendj {
        // The folder beside the settings file: %ProgramData%\ldap.
        if let Some(dir) = machine.as_ref().and_then(|p| p.parent()) {
            installed.opendj_folder = Some(dir.join("opendj").display().to_string());
            installed.credentials_file = Some(dir.join("credentials.txt").display().to_string());
        }
    }
    System {
        os: std::env::consts::OS,
        systemd: std::env::var_os("INVOCATION_ID").is_some(),
        machine_settings: machine.map(|p: PathBuf| p.display().to_string()),
        installed,
    }
}

/// What the machine settings file's lines say is set up.
pub fn installed(pairs: &[(String, String)]) -> Installed {
    let get = |k: &str| pairs.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    // The tools' folders end in the program's own folder name, whichever
    // install folder the user chose; the separator is ; on Windows.
    let tools: Vec<String> = get("LDAP_APP_TOOLS_PATH")
        .map(|t| {
            t.split(';')
                .map(|d| d.trim_end_matches(['\\', '/']).to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();
    let has_tool = |name: &str| {
        tools
            .iter()
            .any(|d| d.rsplit(['\\', '/']).next() == Some(name))
    };
    let opendj_url = get("LDAP_APP_URL");
    let phpldapadmin_url = get("LDAP_APP_PHPLDAPADMIN_URL");
    Installed {
        opendj: opendj_url.is_some(),
        phpldapadmin: phpldapadmin_url.is_some(),
        studio: has_tool("studio"),
        browsers: has_tool("jxplorer") || has_tool("ldapadmin"),
        opendj_base_dn: opendj_url.as_ref().and(get("LDAP_APP_BASE_DN")),
        opendj_url,
        phpldapadmin_url,
        opendj_folder: None,
        credentials_file: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(text: &str) -> Vec<(String, String)> {
        envfile::effective(envfile::parse(text))
    }

    #[test]
    fn reads_what_the_components_script_writes() {
        // As components.ps1's Step-Connect writes it, install folder with a space.
        let got = installed(&pairs(
            "# Written by the ldap installer\n\
             LDAP_APP_URL=ldap://127.0.0.1:389\n\
             LDAP_APP_BASE_DN=dc=example,dc=com\n\
             LDAP_APP_PHPLDAPADMIN_URL=http://127.0.0.1:8090/\n\
             LDAP_APP_TOOLS_PATH=C:\\Program Files\\ldap\\components\\studio;C:\\Program Files\\ldap\\components\\jxplorer;C:\\Program Files\\ldap\\components\\ldapadmin\n",
        ));
        assert!(got.opendj && got.phpldapadmin && got.studio && got.browsers);
        assert_eq!(got.opendj_base_dn.as_deref(), Some("dc=example,dc=com"));
        assert_eq!(
            got.phpldapadmin_url.as_deref(),
            Some("http://127.0.0.1:8090/")
        );
    }

    #[test]
    fn unticked_components_are_absent() {
        // Studio unticked, OpenDJ removed: no URL, so no base DN either.
        let got = installed(&pairs(
            "LDAP_APP_TOOLS_PATH=D:\\ldap\\components\\jxplorer;D:\\ldap\\components\\ldapadmin\n",
        ));
        assert!(!got.opendj && !got.phpldapadmin && !got.studio && got.browsers);
        assert_eq!(got.opendj_base_dn, None);
        assert_eq!(installed(&[]), Installed::default());
    }

    #[test]
    fn a_folder_merely_containing_the_name_does_not_count() {
        let got = installed(&pairs(
            "LDAP_APP_TOOLS_PATH=C:\\studio-backup\\x;C:\\Tools\\mystudio\n",
        ));
        assert!(!got.studio);
    }
}
