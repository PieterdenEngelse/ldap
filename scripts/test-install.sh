#!/usr/bin/env bash
# Install tests for the Linux installers, in containers with systemd as
# PID 1 and a real user manager (an ordinary user, lingering on):
#   debian ubuntu  the .deb       fedora opensuse  the .rpm     arch  the Arch package
#   tarball        install.sh as that user, then --uninstall (on Debian)
# Each: install, init-config (mode 600), `systemctl --user enable --now
# ldap.service`, page and API served, removal.
#
#   scripts/test-install.sh [debian|ubuntu|fedora|opensuse|arch|tarball|all]
#
# Rootless podman, --network=host, the app on 127.0.0.1:3392 - never 3300,
# which is this box's own copy. Images and storage are shared with glpi-inv
# (~/.cache/glpi-inv-containers): the same systemd-ready test images, built
# there on first use. Needs `just dist-linux` first.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
out=$repo/dist/out
v=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$repo/Cargo.toml" | head -1)
port=3392

cfg=$repo/dist/test
export CONTAINERS_REGISTRIES_CONF=$cfg/registries.conf
storage_conf=$(mktemp)
cat >"$storage_conf" <<CONF
[storage]
driver = "overlay"
graphroot = "$HOME/.cache/glpi-inv-containers/storage"
runroot = "${XDG_RUNTIME_DIR:-/tmp}/glpi-inv-containers"
CONF
export CONTAINERS_STORAGE_CONF=$storage_conf
policy=(--signature-policy "$cfg/policy.json")

declare -A IMAGE=(
    [debian]=docker.io/library/debian:13
    [ubuntu]=docker.io/library/ubuntu:26.04
    [fedora]=docker.io/library/fedora:45
    [opensuse]=docker.io/opensuse/leap:16.0
    [arch]=docker.io/library/archlinux:latest
)
declare -A PREP=(
    [debian]="export DEBIAN_FRONTEND=noninteractive && apt-get update && apt-get install -y --no-install-recommends systemd systemd-sysv && apt-get clean"
    [ubuntu]="export DEBIAN_FRONTEND=noninteractive && apt-get update && apt-get install -y --no-install-recommends systemd systemd-sysv && apt-get clean"
    [fedora]="dnf install -y systemd util-linux && dnf clean all"
    [opensuse]="zypper -n install systemd && zypper clean -a"
    [arch]="pacman -Sy --noconfirm --needed fakeroot && pacman -Scc --noconfirm"
)
declare -A INSTALL=(
    [debian]="DEBIAN_FRONTEND=noninteractive apt-get install -y /pkgs/ldap-app_${v}-1_amd64.deb"
    [ubuntu]="DEBIAN_FRONTEND=noninteractive apt-get install -y /pkgs/ldap-app_${v}-1_amd64.deb"
    # Plain rpm, the strictest path: Fedora 45 refuses anything not signed by
    # an imported key. No --nosignature anywhere.
    [fedora]="rpm --import /pkgs/ldap-app.asc && rpm -K /pkgs/ldap-app-${v}-1.x86_64.rpm | grep -q 'signatures OK' && rpm -i /pkgs/ldap-app-${v}-1.x86_64.rpm"
    [opensuse]="rpm --import /pkgs/ldap-app.asc && rpm -K /pkgs/ldap-app-${v}-1.x86_64.rpm | grep -q 'signatures OK' && rpm -i /pkgs/ldap-app-${v}-1.x86_64.rpm"
    [arch]="pacman -U --noconfirm /pkgs/ldap-app-${v}-1-x86_64.pkg.tar.zst"
)
declare -A REMOVE=(
    [debian]="DEBIAN_FRONTEND=noninteractive apt-get remove -y ldap-app"
    [ubuntu]="DEBIAN_FRONTEND=noninteractive apt-get remove -y ldap-app"
    [fedora]="rpm -e ldap-app"
    [opensuse]="rpm -e ldap-app"
    [arch]="pacman -R --noconfirm ldap-app"
)

pass() { printf '  \033[32mPASS\033[0m %s\n' "$*"; }
fail() { printf '  \033[31mFAIL\033[0m %s\n' "$*"; exit 1; }
check() { local what=$1; shift; if "$@" >/dev/null 2>&1; then pass "$what"; else fail "$what"; fi; }

c=""
x() { podman exec "$c" sh -c "$1"; }
# As the test user, with the variables a login gives systemctl --user.
u() { podman exec -u tester -e XDG_RUNTIME_DIR=/run/user/$uid -e HOME=/home/tester -w /home/tester "$c" sh -c "$1"; }
cleanup() {
    local rc=$?
    [ -n "$c" ] && podman rm -f "$c" >/dev/null 2>&1 || true
    rm -f "$storage_conf"
    exit "$rc"
}
trap cleanup EXIT

image_for() {
    local d=$1 tag=localhost/glpi-inv-test-$1
    if ! podman image exists "$tag"; then
        echo "  building $tag from ${IMAGE[$d]} (first run only)" >&2
        printf 'FROM %s\nRUN %s\n' "${IMAGE[$d]}" "${PREP[$d]}" |
            podman build "${policy[@]}" -q -t "$tag" -f - "$cfg" >/dev/null
    fi
    echo "$tag"
}

boot() {
    local d=$1
    [ -n "$c" ] && podman rm -f "$c" >/dev/null 2>&1 || true
    c=ldap-test-$d
    podman rm -f "$c" >/dev/null 2>&1 || true
    podman run -d --name "$c" --privileged --systemd=always --network=host \
        -v "$out:/pkgs:ro" "$(image_for "$d")" /usr/lib/systemd/systemd >/dev/null
    local s=""
    for _ in $(seq 60); do
        s=$(x 'systemctl is-system-running 2>/dev/null' || true)
        case "$s" in running | degraded) break ;; esac
        sleep 1
    done
    case "$s" in running | degraded) ;; *) fail "systemd did not come up in $c (state: $s)" ;; esac
    # An ordinary user with their own systemd, as after a login.
    x 'useradd -m tester' >/dev/null
    uid=$(x 'id -u tester')
    # What a login does, without logind (no D-Bus in these images):
    # user-runtime-dir@ normally asks logind for the directory's size, so a
    # test-only drop-in makes the directory itself, and another sets
    # XDG_RUNTIME_DIR, which pam_systemd (not in the image) would; then the
    # user manager.
    # Harness only - the ldap unit under test is untouched.
    x "mkdir -p /etc/systemd/system/user-runtime-dir@.service.d &&
       printf '[Service]\nExecStart=\nExecStart=/bin/sh -c \"install -d -m 700 -o %%i /run/user/%%i\"\nExecStop=\nExecStop=/bin/true\n' \
         > /etc/systemd/system/user-runtime-dir@.service.d/test.conf &&
       mkdir -p /etc/systemd/system/user@.service.d &&
       printf '[Service]\nEnvironment=XDG_RUNTIME_DIR=/run/user/%%i\n' \
         > /etc/systemd/system/user@.service.d/test.conf &&
       systemctl daemon-reload &&
       systemctl start user@$uid.service"
    for _ in $(seq 30); do
        x "systemctl is-active -q user@$uid.service" && return 0
        sleep 1
    done
    fail "user@$uid.service did not start"
}

serving() {
    curl -sf --retry 20 --retry-connrefused --retry-delay 1 "http://127.0.0.1:$port/api/status" >/dev/null &&
        curl -sf "http://127.0.0.1:$port/" | grep -q '\.js'
}
not_serving() { ! curl -sf --max-time 2 "http://127.0.0.1:$port/" >/dev/null; }

# The settings file before the first start, so the app listens on $port.
settings() {
    check "init-config writes ~/.config/ldap/env" u "$1 init-config | grep -q '^wrote '"
    check "it is owner-only (600)" u "test \$(stat -c %a .config/ldap/env) = 600"
    u "printf 'LDAP_APP_LISTEN=127.0.0.1:$port\n' >> .config/ldap/env"
}

test_pkg() {
    local d=$1
    echo "== $d"
    boot "$d"
    check "package installs" x "${INSTALL[$d]}"
    check "/usr/bin/ldap-backend runs" x "ldap-backend --version | grep -qx '$v'"
    settings ldap-backend
    check "systemctl --user enable --now ldap.service" u "systemctl --user daemon-reload && systemctl --user enable --now ldap.service"
    check "page and API served on :$port" serving
    check "the unit runs the packaged binary" u "systemctl --user show -p ExecStart ldap.service | grep -q /usr/bin/ldap-backend"
    u "systemctl --user disable --now ldap.service" >/dev/null 2>&1
    check "package removes" x "${REMOVE[$d]}"
    check "its files are gone" x "! test -e /usr/lib/ldap-app && ! test -e /usr/lib/systemd/user/ldap.service"
    check "the user's settings stay" u "test -f .config/ldap/env"
}

test_tarball() {
    echo "== tarball (on Debian, as an ordinary user)"
    boot debian
    local t=ldap-app-$v-x86_64-linux
    u "tar xzf /pkgs/$t.tar.gz"
    settings "$t/ldap-backend"
    check "install.sh" u "cd $t && ./install.sh"
    check "page and API served on :$port" serving
    check "installed in ~/.local/lib/ldap" u "test -x .local/lib/ldap/ldap-backend && test -f .local/lib/ldap/web/index.html"
    check "install.sh again (upgrade) keeps it serving" u "cd $t && ./install.sh"
    check "page and API served after the upgrade" serving
    check "install.sh --uninstall" u "cd $t && ./install.sh --uninstall"
    check "stopped" not_serving
    check "files gone, settings kept" u "! test -e .local/lib/ldap && ! test -e .config/systemd/user/ldap.service && test -f .config/ldap/env"
    check "refuses root" x "! sh /home/tester/$t/install.sh"
}

for p in "$port"; do
    if curl -s --max-time 1 "http://127.0.0.1:$p/" >/dev/null; then
        echo "127.0.0.1:$p is in use on this machine - the test needs it free" >&2
        exit 1
    fi
done

which=${1:-all}
case "$which" in
    all) for d in debian ubuntu fedora opensuse arch; do test_pkg "$d"; done; test_tarball ;;
    tarball) test_tarball ;;
    debian | ubuntu | fedora | opensuse | arch) test_pkg "$which" ;;
    *) echo "unknown: $which" >&2; exit 2 ;;
esac
echo "all passed"
