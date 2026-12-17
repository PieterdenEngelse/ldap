#!/usr/bin/env bash
# The Windows installers under Wine, in a throwaway prefix: the zip's exe
# (subcommands print to the terminal, settings file read, page served from
# web/ beside it, windowless log file), then the MSI's install (files, Run
# value, started after install), upgrade to a higher version, uninstall.
# Wine is not Windows; this catches a broken build or MSI, not everything.
#
#   just test-windows     (the zip, then this under Wine; both MSIs built on
#                          Windows first, see the recipe)
#
# The app listens on 127.0.0.1:3394 - never 3300, this box's own copy.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
v=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$repo/Cargo.toml" | head -1)
up=${LDAP_UPGRADE_VERSION:?the upgrade MSI version}
out=$repo/dist/out
port=3394
work=$(mktemp -d)
export WINEPREFIX=$work/prefix WINEDEBUG=-all
trap 'wineserver -k 2>/dev/null || true; rm -rf "$work"' EXIT

pass() { printf '  \033[32mPASS\033[0m %s\n' "$*"; }
fail() { printf '  \033[31mFAIL\033[0m %s\n' "$*"; exit 1; }
check() { local what=$1; shift; if "$@" >/dev/null 2>&1; then pass "$what"; else fail "$what"; fi; }
serving() {
    curl -sf --retry 30 --retry-connrefused --retry-delay 1 "http://127.0.0.1:$port/api/status" >/dev/null &&
        js=$(curl -sf "http://127.0.0.1:$port/" | grep -o '/assets/ldap-frontend-[a-z0-9]*\.js' | head -1) &&
        curl -sf -o /dev/null "http://127.0.0.1:$port$js"
}
not_serving() { ! curl -sf --max-time 2 "http://127.0.0.1:$port/" >/dev/null; }
winpath() { winepath -u "$(wine cmd /c echo "%$1%" 2>/dev/null | tr -d '\r')"; }

if ! not_serving; then echo "127.0.0.1:$port is in use here" >&2; exit 1; fi
wineboot -i >/dev/null 2>&1
appdata=$(winpath APPDATA)
localappdata=$(winpath LOCALAPPDATA)
pf="$WINEPREFIX/drive_c/Program Files/ldap"
run_key='HKLM\Software\Microsoft\Windows\CurrentVersion\Run'

echo "== zip"
mkdir -p "$work/zip" && (cd "$work/zip" && unzip -q "$out/ldap-$v-windows-x64.zip")
check "--version prints in a terminal" sh -c "wine '$work/zip/ldap-backend.exe' --version 2>/dev/null | tr -d '\r' | grep -qx '$v'"
check "init-config writes %APPDATA%\\ldap\\env" sh -c "wine '$work/zip/ldap-backend.exe' init-config 2>/dev/null | grep -q '^wrote '"
printf 'LDAP_APP_LISTEN=127.0.0.1:%s\n' "$port" >>"$appdata/ldap/env"
wine "$work/zip/ldap-backend.exe" serve >/dev/null 2>&1 &
check "serves the page from web/ beside the exe" serving
check "windowless: logs to %LOCALAPPDATA%\\ldap\\logs\\backend.log" grep -aq "ldap-backend up" "$localappdata/ldap/logs/backend.log"
wineserver -k; sleep 1

echo "== msi"
# ADDLOCAL=Main: the app alone - the components (OpenDJ, phpLDAPadmin, ...)
# run PowerShell downloads, which Wine cannot; test-msi.ps1 covers them.
check "installs" wine msiexec /i "$out/ldap-$v-x64.msi" /qn ADDLOCAL=Main
check "files in Program Files\\ldap" test -f "$pf/ldap-backend.exe" -a -f "$pf/web/index.html"
check "Run value starts it at logon, without opening the page" sh -c "wine reg query '$run_key' /v ldap 2>/dev/null | tr -d '\r' | grep -q 'ldap-backend.exe\" serve\$'"
check "started after install" serving
check "upgrades to $up (running copy stopped first)" wine msiexec /i "$out/ldap-$up-x64.msi" /qn ADDLOCAL=Main
check "serving after the upgrade" serving
check "one product registered" sh -c "test \$(wine reg query 'HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall' /s 2>/dev/null | tr -d '\r' | grep -c 'DisplayName.*REG_SZ.*ldap\$') = 1"
check "uninstalls" wine msiexec /x "$out/ldap-$up-x64.msi" /qn
check "stopped" not_serving
check "files and Run value gone" sh -c "! test -e '$pf' && ! wine reg query '$run_key' /v ldap >/dev/null 2>&1"
check "settings kept" test -f "$appdata/ldap/env"
echo "all passed"
