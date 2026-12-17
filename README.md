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

## Install

The app runs **per user** and serves its page on <http://127.0.0.1:3300>
(loopback only). It does not install a directory server (OpenLDAP, 389 DS,
Active Directory): it talks to the one you point it at.

Downloads are on the [Releases](https://github.com/PieterdenEngelse/ldap/releases)
page (current: 0.1.0, x86_64). Check them against `SHA256SUMS` there.

| system | file | section |
|---|---|---|
| Fedora, RHEL, Rocky, Alma, openSUSE | `ldap-app-<version>-1.x86_64.rpm` + `ldap-app.asc` | [Fedora](#install-on-fedora-also-rhel-rocky-alma-opensuse) |
| Debian, Ubuntu, Mint | `ldap-app_<version>-1_amd64.deb` | [Debian / Ubuntu](#install-on-debian--ubuntu) |
| Arch, Manjaro, EndeavourOS | `ldap-app-<version>-1-x86_64.pkg.tar.zst` | [Arch](#install-on-arch) |
| NixOS | this repository's flake | [NixOS](#install-on-nixos) |
| any distribution with Nix + Home Manager | this repository's flake | [Home Manager](#install-with-home-manager-one-user-any-distribution) |
| any Linux with systemd, one user, no root | `ldap-app-<version>-x86_64-linux.tar.gz` | [Tarball](#install-from-the-tarball-any-linux-one-user-no-root) |
| Windows 10, 11, Server | `ldap-<version>-x64.msi` or `ldap-<version>-windows-x64.zip` | [Windows](#install-on-windows) |

### Install on Fedora (also RHEL, Rocky, Alma, openSUSE)

You need the package and the signing key `ldap-app.asc` from the release.
The key is also in this repository:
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

**3.** [Start it for your user and point it at your directory](#after-installing-on-linux).

Upgrade: `sudo dnf install ./` the newer `.rpm`. Remove: `sudo dnf remove ldap-app`.

### Install on Debian / Ubuntu

```sh
sudo apt install ./ldap-app_<version>-1_amd64.deb
```

Then [start it for your user](#after-installing-on-linux). Upgrade:
`sudo apt install ./` the newer `.deb`. Remove: `sudo apt remove ldap-app`.

### Install on Arch

```sh
sudo pacman -U ldap-app-<version>-1-x86_64.pkg.tar.zst
```

Then [start it for your user](#after-installing-on-linux). Upgrade:
`sudo pacman -U` the newer package. Remove: `sudo pacman -R ldap-app`.

The three packages install the program to `/usr/lib/ldap-app/`,
`/usr/bin/ldap-backend`, and a systemd user unit,
`/usr/lib/systemd/user/ldap.service`. Removing them leaves each user's
settings.

### Install on NixOS

Add the flake to your system configuration:

```nix
# flake.nix
inputs.ldap.url = "github:PieterdenEngelse/ldap";

# in your NixOS configuration
imports = [ inputs.ldap.nixosModules.default ];
services.ldap-app.enable = true;
services.ldap-app.settings = {             # optional; nothing secret
  LDAP_APP_URL = "ldaps://ldap.example.org";
  LDAP_APP_BASE_DN = "dc=example,dc=org";
};
```

Two things to check in your own files:

- `inputs.ldap…` works in your configuration only if your `flake.nix` passes
  its inputs to it. Most starters do; if yours does not, add `inputs@` and
  `specialArgs`:

  ```nix
  outputs = inputs@{ self, nixpkgs, ... }: {
    nixosConfigurations.<hostname> = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      specialArgs = { inherit inputs; };
      modules = [ ./configuration.nix ];
    };
  };
  ```

  Without it, the rebuild stops with `undefined variable 'inputs'`. And the
  file using it takes it as an argument: `{ config, pkgs, inputs, ... }:`.
- If your configuration already has an `imports = [ … ];`, add the module to
  that list instead of writing a second `imports` line, e.g.
  `imports = [ ./hardware-configuration.nix inputs.ldap.nixosModules.default ];`.

Run `sudo nixos-rebuild switch`. Every user's systemd then starts
`ldap.service` at login. The first build compiles the app from source, which
takes several minutes. `settings` refuses any name containing `PASSWORD` or
`SECRET`, because the Nix store is readable by everyone; put those in
`~/.config/ldap/env` (see [Settings](#settings)). Upgrade: `nix flake update
ldap`, then rebuild. Remove: delete the lines, then rebuild.

### Install with Home Manager (one user, any distribution)

```nix
# flake.nix
inputs.ldap.url = "github:PieterdenEngelse/ldap";

# in your Home Manager configuration
imports = [ inputs.ldap.homeManagerModules.default ];
services.ldap-app.enable = true;           # same options as on NixOS
```

The same two checks apply; for Home Manager the inputs are passed with
`extraSpecialArgs = { inherit inputs; };` in
`home-manager.lib.homeManagerConfiguration`.

`home-manager switch` installs it and starts `ldap.service` for you. Works
on NixOS and on any distribution with Nix.

### Install from the tarball (any Linux, one user, no root)

```sh
tar xzf ldap-app-<version>-x86_64-linux.tar.gz
cd ldap-app-<version>-x86_64-linux
./install.sh
```

It installs to `~/.local/lib/ldap/` and `~/.config/systemd/user/`, and starts
the service: open <http://127.0.0.1:3300>, then [set your directory](#settings).
The program is a static binary, so this works on NixOS and on distributions
without a package here. Upgrade: run the newer tarball's `./install.sh`.
Remove: `./install.sh --uninstall` (your settings stay). Run it as yourself,
not root; for every user on a machine, use a package.

### Install on Windows

**Download: [ldap-0.1.0-x64.msi](https://github.com/PieterdenEngelse/ldap/releases/download/v0.1.0/ldap-0.1.0-x64.msi)**
(Windows 10, 11 and Server, 64-bit; newer versions on the
[Releases](https://github.com/PieterdenEngelse/ldap/releases) page).

Run the MSI as an administrator. It installs to
`C:\Program Files\ldap\`, starts the app right away, and from then on
starts it for every user at logon, without a window. Open the page with
**Start → ldap → LDAP**, or go to <http://127.0.0.1:3300>.

The MSI is not code-signed yet, so SmartScreen warns: choose **More info →
Run anyway**. Upgrade: run the newer MSI. Remove: **Settings → Apps → ldap**.

Without installing: unzip
[ldap-0.1.0-windows-x64.zip](https://github.com/PieterdenEngelse/ldap/releases/download/v0.1.0/ldap-0.1.0-windows-x64.zip)
anywhere and start
`ldap-backend.exe`; `LDAP.url` opens the page. To start it at logon, put a
shortcut to `ldap-backend.exe` in `shell:startup`.

OpenLDAP has no official Windows build, so on Windows the app usually talks
to Active Directory or to a directory server on another machine.

### After installing on Linux

With the `.rpm`, `.deb` or Arch package, each user who wants the app starts
it once for themselves:

```sh
systemctl --user daemon-reload
systemctl --user enable --now ldap.service
```

Then open <http://127.0.0.1:3300>. To start it for every user at login
instead: `sudo systemctl --global enable ldap.service`. (The tarball,
NixOS and Home Manager do this for you.)

### Settings

The first start writes a commented settings file. Set at least your server
and search base:

```sh
LDAP_APP_URL=ldap://your-server:389
LDAP_APP_BASE_DN=dc=example,dc=org
```

| system | settings file | logs |
|---|---|---|
| Linux, NixOS | `~/.config/ldap/env` (mode 600) | `~/.local/state/ldap/logs/` |
| Windows | `%APPDATA%\ldap\env` | `%LOCALAPPDATA%\ldap\logs\` |

Then restart it: `systemctl --user restart ldap.service` on Linux. On
Windows, end `ldap-backend.exe` in Task Manager and start it again from the
Start menu (or sign out and in). `ldap-backend print-env-template` lists
every setting with an explanation. Passwords (such as
`LDAP_APP_ADMIN_PASSWORD`) belong only in this file.

On a machine where several users are signed in at once (a terminal
server), give each user their own port: `LDAP_APP_LISTEN=127.0.0.1:3301`.

More detail for every system: [docs/install.md](docs/install.md).

## Quick start (development)

```sh
nix develop
just run              # backend on 127.0.0.1:3300
just dev-frontend     # UI with hot reload on :8199
```

Settings are environment variables; list them with
`cargo run -- print-env-template`.
