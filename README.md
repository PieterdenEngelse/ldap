# ldap

Web app over an OpenLDAP directory: an [axum](https://github.com/tokio-rs/axum)
backend and a [Dioxus](https://dioxuslabs.com) 0.7 web frontend.

## Layout

```
backend/          axum API (/api/*) + serves the web bundle
frontend/fro/     Dioxus web UI (wasm), Tailwind + daisyUI
tools/ldap-cli/   probe the directory from a terminal
systemd/          user unit for the installed copy
scripts/          helper scripts
docs/             docs; docs/claude/ holds notes for Claude Code
Justfile          every command
flake.nix         dev shell (Rust, dx, wasm-bindgen, node, just)
```

## Install on Fedora (also RHEL, Rocky, Alma, openSUSE)

The app runs per user on <http://127.0.0.1:3300>. It does not install a
directory server; it talks to the one you point it at.

You need two files from the [Releases](https://github.com/PieterdenEngelse/ldap/releases)
page: the package `ldap-app-<version>-1.x86_64.rpm` and the signing key
`ldap-app.asc`. The key is also in this repository:
[`dist/linux/ldap-app.asc`](dist/linux/ldap-app.asc).

**1. Check the key, then import it (once per machine).** Fedora's `rpm`
refuses a package whose signing key is not imported (`NOKEY`).

```sh
gpg --show-keys ldap-app.asc          # the fingerprint must match the one below
sudo rpm --import ldap-app.asc
```

| signing key | |
|---|---|
| name | `ldap-app packages` |
| type | RSA 4096, signing only, no expiry |
| fingerprint | `F0B3 BD39 89FB 5B24 04E0  610C B5F4 849C 9AEF CB79` |
| key ID | `B5F4849C9AEFCB79` |

**2. Verify and install the package.**

```sh
rpm -K ldap-app-<version>-1.x86_64.rpm            # must say: digests signatures OK
sudo dnf install ./ldap-app-<version>-1.x86_64.rpm  # openSUSE: sudo zypper install ./…
```

**3. Start it for your user** (each user who wants it does this):

```sh
systemctl --user daemon-reload
systemctl --user enable --now ldap.service
```

Then open <http://127.0.0.1:3300>. To start it for every user at login
instead: `sudo systemctl --global enable ldap.service`.

**4. Point it at your directory.** The first start writes a commented
settings file, `~/.config/ldap/env` (mode 600). Set at least:

```sh
LDAP_APP_URL=ldap://your-server:389
LDAP_APP_BASE_DN=dc=example,dc=org
```

then `systemctl --user restart ldap.service`. `ldap-backend print-env-template`
lists every setting.

Upgrade: `sudo dnf install ./` the newer `.rpm`. Remove: `sudo dnf remove
ldap-app` (your settings in `~/.config/ldap/` stay).

Other systems (Debian/Ubuntu, Arch, NixOS, Windows, or any Linux without
root): see [docs/install.md](docs/install.md).

## Quick start (development)

```sh
nix develop
just run              # backend on 127.0.0.1:3300
just dev-frontend     # UI with hot reload on :8199
```

Settings are environment variables; list them with
`cargo run -- print-env-template`.
