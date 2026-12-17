# Installers

What a user gets is in `docs/install.md` (shipped inside every installer).
This is how they are built and why they are shaped this way.

## Run model: per user, everywhere

The app serves its page on loopback to the user it runs as, and the GUI page
starts *that user's* desktop programs (gui.rs). So it is never a system
service:

- Linux packages: `/usr/lib/systemd/user/ldap.service`, each user opts in
  (`systemctl --user enable --now`), or `systemctl --global enable`.
- Tarball: `install.sh` installs for the calling user into
  `~/.local/lib/ldap` + `~/.config/systemd/user` - the same paths
  `just deploy` uses on this box, so the two replace each other.
- NixOS / Home Manager: `nix/nixos-module.nix`, `nix/hm-module.nix`
  (`services.ldap-app`), user unit `ldap`. `enableDefaultPath = false` on
  the NixOS unit, or it gets coreutils-only PATH and the GUI page finds
  nothing.
- Windows: MSI per machine, HKLM `Run` value starts it at every logon. A
  Windows service runs in session 0 and could not show desktop programs.
  The binary is `windows_subsystem = "windows"` (no console window at
  logon); main.rs attaches to the parent console for subcommands and logs
  to `%LOCALAPPDATA%\ldap\logs\backend.log` when it has none.
- Windows, opening the page: with no argument (double-click, a Start menu
  shortcut) or `serve --open`, the exe opens the browser once listening;
  if the port is taken by a copy of this app (its `/` has
  `<title>LDAP</title>`), it opens that one's page and exits 0 instead of
  failing invisibly. The Run value and the zip test say `serve`, so logon
  opens nothing. The MSI runs `serve --open` after a full-UI install
  (UILevel >= 4) and `serve` after a silent one, so `/qn` under Wine never
  launches a browser. Not on Linux: units start the exe with no argument.

The unit name stays `ldap.service`: service.rs drives it from the Home page.

## What the binary does for installers

- `envfile.rs`: reads `~/.config/ldap/env` / `%APPDATA%\ldap\env` itself
  (environment wins), then on Windows the machine-wide
  `%ProgramData%\ldap\env` that the MSI's components write (user file
  wins; readable by every user, so never a password), and writes the
  template on first start. systemd's
  `EnvironmentFile=` in the repo's `systemd/ldap.service` is now redundant
  but harmless.
- `system.rs` (`GET /api/system`): the OS, systemd or not, and what the
  MSI set up - read from the machine env file, which the components
  script rewrites from what exists. On Windows the header shows OpenDJ
  instead of OpenLDAP and 389 DS, Home a Windows tile instead of systemd,
  and the GUI page points at the installer.
- `config.rs`: `LDAP_APP_STATIC_DIR` unset means `web/` beside the
  (symlink-resolved) binary. Every installer lays it out that way.
- `service.rs`: deploy / install-service need a checkout with a Justfile
  (`LDAP_APP_REPO_DIR`); every systemd command needs Linux. Otherwise they
  answer "failed" with the reason instead of an exec error.
- `ldap-backend init-config` - used by install.sh.

## Building

All from the flake, never `target/`: `nix build` sees only what git knows.

| recipe | output in `dist/out/` |
|---|---|
| `just dist-linux` | `.deb`, `.rpm`, `.pkg.tar.zst` (nfpm, `dist/linux/nfpm.yaml`), per-user tarball |
| `just dist-windows` | `.zip` (exe + `web/`) |
| `scripts\build-msi.ps1` (Windows) | `.msi` from that zip: WiX v5, `dist/windows/ldap.wxs` + `ldap-ui.wxs` (the wizard), adds it to SHA256SUMS |
| `just dist` | both, plus SHA256SUMS |

Flake packages: `ldap-app-ui` (dx in the sandbox, committed output.css),
`ldap-app-static` (musl, `+crt-static`), `ldap-app-windows`
(x86_64-pc-windows-gnu), `ldap-app` (static binary + `web/`). The cross
std comes from fenix (same lock entry as glpi-inv). `cargoDeps` hash must
be refreshed whenever Cargo.lock changes: set `lib.fakeHash`, build, paste.

The MSI is the one installer not built on Linux: its setup wizard (choose
the folder, a progress page listing the steps and showing each file as it
is copied, a Finish page saying where it went) needs dialogs, which wixl
cannot make. So `build-msi.ps1` takes the zip from `just dist-windows` -
the exe and page are never rebuilt on Windows - and builds with WiX 5.0.2
(dotnet global tool, installed on first use; v6+ needs the OSMF EULA).
The web bundle goes in by wildcard (`<Files Include="!(bindpath.web)**">`).
A release has two halves on one GitHub release. Push the tag `v<version>`
(it must match Cargo.toml): `.github/workflows/windows.yml` builds the zip
on ubuntu-latest from the flake, the MSI from it on windows-latest, runs
`scripts/test-msi.ps1` there, and attaches zip + MSI. `just release-linux`
on this box builds and signs the Linux packages and attaches them; the
signing key never goes to GitHub (decided 2026-12-17). Whichever comes
first creates the release as a **draft**, so a half release never shows as
Latest; each merges its own lines into the release's SHA256SUMS. Publish
the draft by hand once both halves are on it. Pull requests touching the
Windows build run the workflow without releasing.

The folder is chosen in the wizard (or `INSTALLFOLDER=` on the command
line) and kept in `HKLM\Software\ldap-app\ldap\InstallFolder`, which the
next upgrade reads back as its default. Whatever the folder, it gets
Program Files' rights (SYSTEM/Administrators full, Users read+run,
inheritance off, `PermissionEx`): the HKLM Run value starts the exe for
every user, admins included, so a user-writable folder like `C:\ldap`
would be a privilege escalation.

The MSI's `UpgradeCode` is fixed forever; changing it makes a new version
install beside the old one. `AllowSameVersionUpgrades`: two builds of one
version (CI's and the release's) have different ProductCodes and otherwise
install side by side (seen 2026-12-17). The remembered folder is searched
into `PREVIOUSFOLDER` and copied to `INSTALLFOLDER` only when that is
unset: searched straight into `INSTALLFOLDER`, it overrode a folder given
on the command line.

### MSI components (the "Servers and tools" page)

Four optional features under `Main`, ticked by default: `OpenDJ`,
`PhpLdapAdmin`, `Studio`, `Browsers` (JXplorer + LDAP Admin). The MSI
carries only `dist/windows/components/components.ps1` and
`components.json` (url, version, sha256 per program); each feature owns a
registry value and nothing else. Custom actions (WixQuietExec, deferred,
SYSTEM; one per script step so each gets a progress line) run
`components.ps1 install <step>`; `remove <feature>` before RemoveFiles
(not during a major upgrade's removal of the old version), then `cleanup`
(Java / PHP / WinSW once unused, and the machine env file); `rollback
<feature>` only for a feature the run adds. A failed step fails the
install (error 1722 is reworded to point at `setup.log`).

Programs go in `<install folder>\components\<name>`; OpenDJ (program and
data in one folder, admins-only) in `%ProgramData%\ldap\opendj`, kept on
uninstall; passwords in `%ProgramData%\ldap\credentials.txt`
(admins-only). Every step is idempotent: a matching `.version` stamp
skips the download, an existing OpenDJ instance is never touched, and
passwords are made once and read back.

The phpLDAPadmin download is not upstream's (that has no `vendor/` and no
built assets): `.github/workflows/phpldapadmin.yml`, on a `pla-<version>`
tag, builds it (composer --no-dev, npm production) and publishes
`phpldapadmin-<version>-bundle.zip` as a prerelease of this repo, never
replaced; components.json pins its sha256.

Encryption: `Set-OpenDJTls` (in the opendj-service step, once per instance)
makes a self-signed certificate for localhost, 127.0.0.1 and ::1 (20
years) with `New-SelfSignedCertificate`, exports it to OpenDJ's own
disabled PKCS12 key manager (`config\keystore.p12` + `keystore.pin`),
removes it from the Windows store again, enables that key manager and
`allow-start-tls` on the LDAP handler with dsconfig over the admin port,
and restarts the service. The public half goes to
`%ProgramData%\ldap\opendj-cert.pem`; Step-Connect then writes
`LDAP_APP_STARTTLS=1` and `LDAP_APP_CA_FILE` to the machine env file, so
the app's Encryption check is green (encrypted, certificate checked).
StartTLS is offered, not required: phpLDAPadmin and the desktop tools
still connect plainly, on loopback. The status check separately treats an
unencrypted connection to a loopback address as ok (`is_loopback` in
`status.rs`), like ldapi://: nothing crosses a network.

Traps found building it:
- OpenDJ 5.2.1's dsconfig has no `--offline`: the listen addresses
  (0.0.0.0 everywhere) are rewritten to 127.0.0.1 in `config.ldif` before
  the first start.
- Its Windows service has no `OPENDJ_JAVA_HOME`: without
  `default.java-home` in `config/java.properties`, `start-ds.bat` stops at
  "Press any key" and the service hangs in Start pending.
  `java.properties` ends without a newline - append on a line of its own.
- phpLDAPadmin refuses the root DN (it lives in `cn=config`, not the tree):
  setup adds `uid=admin` under the base with an ACI granting all, and
  logs in by uid.
- A `.env` value with a space must be quoted, or Laravel answers 500.
- `New-Object AddRequest $dn, @(attrs)` picks the (dn, objectClass)
  constructor: add the attributes one by one.

## Tests

| recipe | what |
|---|---|
| `just test-install [distro]` | containers with systemd + a user manager: Debian, Ubuntu (.deb), Fedora (dnf), openSUSE (rpm), Arch, and the tarball's install.sh as an ordinary user. App on :3392. |
| `just test-nixos` | NixOS VM (KVM): the module as the README gives it; alice (linger) and bob (console login, own port via his settings file); page, real OpenLDAP (200, then 502 when stopped), settings file 600 and read, module settings in the unit, user PATH reaches the GUI page, Home page systemctl from inside the unit; plus the password refusal. |
| `scripts\test-msi.ps1` | real Windows, silent: install to `C:\ldap-test\` with every component (files, Run value, folder record, folder ACL, started; OpenDJ and phpLDAPadmin running on loopback only, example entries, phpLDAPadmin login as admin, desktop programs, machine env file, ACLs of the passwords and OpenDJ), upgrade to patch+1 (folder kept, one product, serving, servers and passwords kept), untick Studio (gone, Java kept), uninstall (stopped, all gone, services removed, OpenDJ data and passwords kept, settings kept). Downloads the components (internet). Changes the machine: the workflow's runner runs it. |
| `just test-windows` | under Wine: the zip's exe, then the MSI install / upgrade to patch+1 / uninstall. The two MSIs come from Windows (`build-msi.ps1`, and `-Version <patch+1>`). App on :3394. |

Traps they found:
- Settings file: the template lists every unset setting as `NAME=`; a value
  added further down must win (envfile.rs `effective`, as systemd does).
- Fedora 45's `rpm -i` refuses an unsigned package, and a signed one whose
  key is not imported (NOKEY); `dnf install ./x.rpm` only warns. So the
  .rpm is signed: `just signing-key` (once) makes an RSA-4096 key, private
  half in ~/.local/share/ldap-app/signing (owner-only, no passphrase,
  never in the repo or the store), public half dist/linux/ldap-app.asc,
  copied into dist/out. `just dist-linux` refuses to run without it.
  test-install.sh imports the key and installs with plain `rpm -i`.
- rpm leaves directories it does not own: nfpm.yaml lists
  `/usr/lib/ldap-app` and the doc dir as `type: dir`.
- The test images have no D-Bus/logind: test-install.sh fakes a login
  with drop-ins for `user-runtime-dir@` and `user@` (harness only).
- VM test harness: `su -` sets no XDG_RUNTIME_DIR (use user_ctl), wait for
  user@<uid> before asking a freshly logged-in user's manager, and
  /api/service/run needs the `X-Ldap-App: run` header.
- Wine puts the all-users Start menu link in the per-user folder; the MSI
  does set ALLUSERS=1.

## Not done yet

- Only the .rpm is signed. The .deb and Arch package are not (apt and
  pacman do not check a local file's signature by default); the MSI is not
  code-signed, so SmartScreen warns.
- The wizard was clicked through on real Windows 11 (2026-12-17: install
  to a chosen folder, upgrade keeping it, remove) with the 0.1.0 exe;
  the Wine test covers silent installs only. The Components page was
  looked at, not clicked through; the components were tested silently
  (test-msi.ps1, plus a forced failure: rollback undid everything added).
- The Home page's systemd buttons show the "not on this system" answer on
  Windows rather than being hidden.
- x86_64 only; no aarch64 build.
