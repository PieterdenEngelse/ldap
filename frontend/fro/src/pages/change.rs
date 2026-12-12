//! A prepared cn=config change, in the two forms a user can apply: LDIF for
//! ldapmodify, which works on any OpenLDAP, and the NixOS form for a server
//! whose cn=config NixOS rebuilds from services.openldap.settings. The app
//! never applies either.
use super::tile::PRE;

/// Prepared blocks wrap instead of scrolling sideways in a narrow tile.
const WRAP: &str = "whitespace-pre-wrap break-all";
use crate::components::INFO_PARA_CLASS;
use dioxus::prelude::*;

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// One `attr: value` line, base64 (`attr:: ...`) when LDIF's safe-string
/// rules (RFC 2849) do not allow the value as it is.
fn ldif_line(attr: &str, value: &str) -> String {
    let unsafe_start = value.starts_with([' ', ':', '<']);
    let unsafe_char = value
        .chars()
        .any(|c| !c.is_ascii() || c == '\0' || c == '\n' || c == '\r');
    if unsafe_start || unsafe_char || value.ends_with(' ') {
        format!("{attr}:: {}", base64(value.as_bytes()))
    } else {
        format!("{attr}: {value}")
    }
}

/// An ldapmodify change replacing `attr` on `dn` with `values` - or deleting
/// it, when there are none.
pub fn ldif_modify(dn: &str, attr: &str, values: &[String]) -> String {
    let mut out = format!("dn: {dn}\nchangetype: modify\n");
    if values.is_empty() {
        out.push_str(&format!("delete: {attr}\n-"));
    } else {
        out.push_str(&format!("replace: {attr}\n"));
        for v in values {
            out.push_str(&ldif_line(attr, v));
            out.push('\n');
        }
        out.push('-');
    }
    out
}

/// A new entry, for an overlay or a schema file.
pub fn ldif_add(dn: &str, attrs: &[(&str, String)]) -> String {
    let mut out = format!("dn: {dn}\nchangetype: add\n");
    for (a, v) in attrs {
        out.push_str(&ldif_line(a, v));
        out.push('\n');
    }
    out.trim_end().to_string()
}

fn nix_string(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace("${", "\\${")
    )
}

/// The attribute path of an entry in services.openldap.settings: its dn's
/// parts below cn=config, outermost first, each a child.
pub fn nix_path(dn: &str) -> String {
    let parts: Vec<&str> = dn.split(',').map(str::trim).collect();
    let below: Vec<&str> = parts
        .iter()
        .take_while(|p| !p.eq_ignore_ascii_case("cn=config"))
        .copied()
        .collect();
    let mut path = String::from("services.openldap.settings");
    for p in below.iter().rev() {
        path.push_str(&format!(".children.{}", nix_string(p)));
    }
    path
}

/// `attr = value;` under the entry's path; a list when `multi`.
pub fn nix_assign(dn: &str, attr: &str, values: &[String], multi: bool) -> String {
    let path = nix_path(dn);
    if values.is_empty() {
        return format!("# remove the line setting {attr} from\n{path}.attrs");
    }
    let value = if multi || values.len() > 1 {
        let items: Vec<String> = values.iter().map(|v| nix_string(v)).collect();
        if items.iter().map(String::len).sum::<usize>() > 60 {
            format!("[\n  {}\n]", items.join("\n  "))
        } else {
            format!("[ {} ]", items.join(" "))
        }
    } else {
        nix_string(&values[0])
    };
    format!("{path}.attrs.{attr} = {value};")
}

/// A new child entry in NixOS form.
pub fn nix_entry(dn: &str, attrs: &[(&str, String)]) -> String {
    let mut lines = vec![format!("{}.attrs = {{", nix_path(dn))];
    for (a, v) in attrs {
        lines.push(format!("  {a} = {};", nix_string(v)));
    }
    lines.push("};".into());
    lines.join("\n")
}

/// The change, ready to apply: LDIF and its command, and the NixOS form when
/// the server is NixOS-managed. `nixos` is LDAP_APP_NIXOS_CONFIG.
#[component]
pub fn Prepared(ldif: String, nix: String, nixos: Option<String>, looks_nixos: bool) -> Element {
    rsx! {
        div { class: "mt-3 rounded-box border border-base-300 p-3",
            div { class: "text-sm font-semibold", "Prepared change" }
            p { class: "mt-1 text-xs text-base-content/70",
                "Save as change.ldif and apply as an identity that may write cn=config - here root over the socket:"
            }
            pre { class: "{PRE} {WRAP}", "{ldif}" }
            pre { class: "{PRE} {WRAP}", "sudo ldapmodify -Y EXTERNAL -H ldapi:/// -f change.ldif" }
            if let Some(file) = nixos {
                p { class: "mt-2 text-xs text-base-content/70",
                    "This server is NixOS-managed, where cn=config is rebuilt read-only at every start: make the change in {file} instead, then rebuild."
                }
                pre { class: "{PRE} {WRAP}", "{nix}" }
                pre { class: "{PRE} {WRAP}", "sudo nixos-rebuild switch" }
            } else if looks_nixos {
                p { class: "mt-2 text-xs text-warning",
                    "cn=config names files in /nix/store, so this server looks NixOS-managed: an ldapmodify change will not survive a restart. Set LDAP_APP_NIXOS_CONFIG to the file declaring services.openldap to see the NixOS form."
                }
            }
        }
    }
}

/// The paragraph every Config sub-page starts its info text with.
#[component]
pub fn ApplyNote() -> Element {
    rsx! {
        p { class: INFO_PARA_CLASS,
            "The app never changes the server. Editing a value here prepares the change: an LDIF file for ldapmodify, which works on any OpenLDAP, and - when LDAP_APP_NIXOS_CONFIG names the NixOS file - the same change for that file, with the rebuild command."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_pads() {
        assert_eq!(base64(b"a"), "YQ==");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(base64(b"abc"), "YWJj");
    }

    #[test]
    fn nix_path_nests_children() {
        assert_eq!(nix_path("cn=config"), "services.openldap.settings");
        assert_eq!(
            nix_path("olcOverlay={0}memberof,olcDatabase={1}mdb,cn=config"),
            "services.openldap.settings.children.\"olcDatabase={1}mdb\".children.\"olcOverlay={0}memberof\""
        );
    }

    #[test]
    fn unsafe_values_go_base64() {
        assert_eq!(ldif_line("a", " x"), "a:: IHg=");
        assert_eq!(ldif_line("a", "x"), "a: x");
    }
}
