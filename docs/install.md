# Installing ldap

ldap is a web app over an LDAP directory. It runs **per user**: each user
who wants it runs their own copy, which serves the page on
<http://127.0.0.1:3300> (loopback only) and can start that user's desktop
LDAP programs from the GUI page.

It does **not** install a directory server. OpenLDAP, 389 DS, Cockpit,
phpLDAPadmin and certificate authorities stay the machine's own installs;
the app only talks to them, through settings.

| system | installer | for whom |
|---|---|---|
| Debian, Ubuntu | `ldap-app_<version>-1_amd64.deb` | all users, each opts in |
| Fedora, RHEL, Rocky, Alma, openSUSE | `ldap-app-<version>-1.x86_64.rpm` | all users, each opts in |
| Arch | `ldap-app-<version>-1-x86_64.pkg.tar.zst` | all users, each opts in |
| any Linux with systemd, NixOS included | `ldap-app-<version>-x86_64-linux.tar.gz` | one user, no root |
| NixOS, Home Manager | the flake's `nixosModules.default` / `homeManagerModules.default` | all users / one user |
| Windows 10, 11, Server | `ldap-<version>-x64.msi` | every user, started at logon |
| Windows, without installing | `ldap-<version>-windows-x64.zip` | one user |

## Debian / Ubuntu

```sh
sudo apt install ./ldap-app_<version>-1_amd64.deb
systemctl --user daemon-reload
systemctl --user enable --now ldap.service
```

## Fedora / RHEL / openSUSE

```sh
sudo rpm --import ldap-app.asc                           # once: the packages' signing key
sudo dnf install ./ldap-app-<version>-1.x86_64.rpm      # openSUSE: sudo zypper install ./…
systemctl --user daemon-reload
systemctl --user enable --now ldap.service
```

The `.rpm` is signed; `ldap-app.asc`, published beside it, is the key.
Fedora 45's `rpm -i` refuses a package whose key is not imported
(`NOKEY`), so import it first. Plain `sudo rpm -i ldap-app-….rpm` works
after that too.

## Arch

```sh
sudo pacman -U ldap-app-<version>-1-x86_64.pkg.tar.zst
systemctl --user daemon-reload
systemctl --user enable --now ldap.service
```

With any of the three packages, an administrator can start it for every
user at login instead: `sudo systemctl --global enable ldap.service`.
Files: `/usr/lib/ldap-app/` (program and page), `/usr/bin/ldap-backend`,
`/usr/lib/systemd/user/ldap.service`.

## Any Linux, one user, no root (tarball)

```sh
tar xzf ldap-app-<version>-x86_64-linux.tar.gz
cd ldap-app-<version>-x86_64-linux
./install.sh                 # upgrade: the same with the newer tarball
./install.sh --uninstall     # remove; settings and logs stay
```

It installs to `~/.local/lib/ldap/` and `~/.config/systemd/user/ldap.service`
and starts the service. The program is a static binary, so this works on
NixOS too.

## NixOS

In the system flake:

```nix
inputs.ldap.url = "git+file:///path/to/ldap";      # or the repository's git URL

# in the NixOS configuration
imports = [ inputs.ldap.nixosModules.default ];
services.ldap-app.enable = true;
services.ldap-app.settings = {                      # optional, nothing secret
  LDAP_APP_URL = "ldaps://ldap.example.org";
  LDAP_APP_BASE_DN = "dc=example,dc=org";
};
```

`nixos-rebuild switch`, then each user's systemd starts `ldap.service` at
login. For one user only, use `homeManagerModules.default` in Home Manager
with the same options. `settings` refuses any name containing `PASSWORD` or
`SECRET`, because the Nix store is readable by everyone: put those in the
settings file below.

## Windows

Run `ldap-<version>-x64.msi` (administrator). Its wizard asks where to
install - `C:\Program Files\ldap\` unless you change it; an upgrade
offers the folder used before - and shows each step as it happens. It
starts the app for you right away and opens its page in your browser, and
from then on starts it for every user at logon, without a window. The app has no window of its own; starting
`ldap-backend.exe` again opens the page of the copy already running. **Start menu → ldap → LDAP**
opens the page. Upgrade: run the newer MSI. Remove: *Settings → Apps*.

The wizard's **Servers and tools** page also offers what the app talks to
and starts, all ticked; untick what you do not want. Setup downloads each
from its own project (internet needed) and checks it against a pinned
checksum:

| box | what you get |
|---|---|
| OpenDJ directory server | an LDAP server on `ldap://127.0.0.1:389` (loopback only), service *OpenDJ Server*, with `dc=example,dc=com` and 20 example entries; the user `uid=admin,dc=example,dc=com` has every right on it. StartTLS on, with a certificate for localhost the installer makes; the app uses it and checks the certificate (public half in `%ProgramData%\ldap\opendj-cert.pem`). Java 21 included |
| phpLDAPadmin | the web page `http://127.0.0.1:8090/` (service *ldap-phpldapadmin*); log in as `admin`. PHP 8.4 included |
| Apache Directory Studio | the desktop LDAP browser and editor |
| JXplorer and LDAP Admin | two small desktop LDAP browsers |

The passwords are in `C:\ProgramData\ldap\credentials.txt`, which only
administrators can read. Setup also writes `C:\ProgramData\ldap\env`, the
settings every user of the PC starts from: the directory, phpLDAPadmin's
address, and where the desktop programs are (your own settings file wins
over it). Change the choice later: *Settings → Apps → ldap → Modify*.
Uninstalling removes the programs and their services but keeps OpenDJ's
directory data and the passwords in `C:\ProgramData\ldap`. What setup did,
and why a step failed: `C:\ProgramData\ldap\logs\setup.log`.

Unattended: `msiexec /i ldap-<version>-x64.msi /qn [INSTALLFOLDER=D:\Apps\ldap\]`
installs everything; `ADDLOCAL=Main` installs the app alone, and
`ADDLOCAL=Main,OpenDJ,PhpLdapAdmin,Studio,Browsers` names what to add.

Without installing: unzip `ldap-<version>-windows-x64.zip` anywhere and
start `ldap-backend.exe`: it opens the page, as does `LDAP.url`. To start
it at logon without opening the browser, put a shortcut to
`ldap-backend.exe serve` in `shell:startup`.

OpenLDAP has no official Windows build: on Windows the app talks to the
OpenDJ the MSI sets up, to Active Directory, or to a directory server on
another machine.

## Settings

Every setting is an environment variable. The program reads them from a
settings file, which it writes from a commented template on first start:

| system | settings file | logs |
|---|---|---|
| Linux, NixOS | `~/.config/ldap/env` (or `$XDG_CONFIG_HOME/ldap/env`), mode 600 | `~/.local/state/ldap/logs/` |
| Windows | `%APPDATA%\ldap\env`, then `%ProgramData%\ldap\env` (machine-wide, written by the MSI; never a password) | `%LOCALAPPDATA%\ldap\logs\` (includes `backend.log`) |

Edit it, then restart the app: `systemctl --user restart ldap.service` on
Linux; on Windows end `ldap-backend.exe` in Task Manager and start it from
the Start menu folder (or log off and on). A variable already set in the
environment wins over the file. `ldap-backend print-env-template` prints the
full list with explanations; `ldap-backend init-config` writes the file if
it is missing and prints where it is.

The one setting nearly everyone needs:

```sh
LDAP_APP_URL=ldap://your-server:389
LDAP_APP_BASE_DN=dc=example,dc=org
```

Only one copy can listen on a port: on a machine where several users are
logged on at once (a terminal server), give each user their own
`LDAP_APP_LISTEN`, e.g. `127.0.0.1:3301`.
