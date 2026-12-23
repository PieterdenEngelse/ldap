# The one definition of every command for this project, as in glpi-inv.
# If a command is worth running twice, it belongs here.
#
# `just` lives in the dev shell, so from outside:
#   nix develop --command just <recipe>

default: build

# Build the backend. The frontend is wasm and is built by dx, never by a
# host-target cargo build.
build:
    cargo build

build-release:
    cargo build --release

# Dev server with hot reload on :8199. Needs the backend running (`just run`):
# Dioxus.toml forwards /api to 127.0.0.1:3300.
dev-frontend: css-build
    dx serve --package ldap-frontend --port 8199

# Regenerate the Tailwind/daisyUI stylesheet. Installs the npm tree if absent.
css-build:
    cd frontend/fro && [ -d node_modules ] || npm install --no-audit --no-fund
    cd frontend/fro && npm run css:build

# Build the wasm bundle. css-build first: class names live in the .rs files,
# so a component edit can make output.css stale without touching any CSS.
build-frontend: css-build
    dx build --package ldap-frontend

build-frontend-release: css-build
    dx build --release --package ldap-frontend

# Build the backend with the deploy profile.
build-deploy:
    cargo build --profile deploy

# Build the wasm bundle with the deploy profile.
build-frontend-deploy: css-build
    dx build --release --profile deploy --package ldap-frontend

# Run the backend on :3300.
run:
    cargo run

# Read the root DSE straight from the server - "is it the directory or us".
probe url="":
    cargo run -p ldap-cli -- {{url}}

fmt:
    cargo fmt --all

# Fast checks.
gate: check-fonts
    cargo fmt --all -- --check
    cargo test

# Font floors: nothing under 12px, and no sentence at 12px. A paragraph set to
# text-xs without font-mono is a sentence at the floor - use NOTE_CLASS (14px),
# or LABEL_CLASS for a genuine one-line label. Catches a class on the p's own
# line; a class split onto the next line is not seen.
check-fonts:
    #!/usr/bin/env bash
    set -u
    bad=$(grep -rnE 'text-\[([0-9]|1[01])(\.[0-9]+)?px\]' frontend/fro/src --include='*.rs' || true)
    small=$(grep -rnE '\bp \{ class: "[^"]*\btext-xs\b' frontend/fro/src --include='*.rs' | grep -v 'font-mono' || true)
    if [ -n "$bad$small" ]; then
        [ -n "$bad" ] && printf 'Under 12px:\n%s\n' "$bad"
        [ -n "$small" ] && printf 'Sentence at 12px (use NOTE_CLASS or LABEL_CLASS):\n%s\n' "$small"
        exit 1
    fi
    echo "fonts ok"

# The above plus clippy. The frontend needs its own line: default-members is
# the backend and the frontend is wasm, so a root clippy never compiles it.
gate-rust: gate
    cargo clippy --all-targets -- -D warnings
    cargo clippy -p ldap-frontend --target wasm32-unknown-unknown -- -D warnings

# Install binary + bundle to ~/.local/lib/ldap and restart the user service.
# A copy, not a symlink into target/, so `just clean` cannot reach what runs.
# Binary renamed into place (writing over a running binary is ETXTBSY), then
# restart, then the bundle swapped by rotation - see glpi-inv's deploy for
# why that order.
deploy: build-deploy build-frontend-deploy
    #!/usr/bin/env bash
    set -euo pipefail
    lib=~/.local/lib/ldap
    mkdir -p "$lib"
    # The backend reads the web bundle from disk on every request, so a new
    # bundle is served at once, without a restart.
    rm -rf "$lib/web.new" "$lib/web.old"
    cp -r target/dx/ldap-frontend/release/web/public "$lib/web.new"
    if [ -d "$lib/web" ]; then mv "$lib/web" "$lib/web.old"; fi
    mv "$lib/web.new" "$lib/web"
    rm -rf "$lib/web.old"
    # The service is restarted only when the backend binary changed, and
    # started when it is not running. Last, so it starts with the new bundle.
    if cmp -s target/deploy/ldap-backend "$lib/ldap-backend"; then
        if systemctl --user is-active --quiet ldap.service; then
            echo "backend unchanged: ldap.service keeps running; new web bundle in place"
        else
            systemctl --user start ldap.service
            echo "backend unchanged; ldap.service was not running: started it"
        fi
    else
        cp target/deploy/ldap-backend "$lib/.backend.new"
        mv -f "$lib/.backend.new" "$lib/ldap-backend"
        systemctl --user restart ldap.service
        echo "backend changed: restarted ldap.service"
    fi
    # home-manager installs programs the app uses, such as the GUI page's
    # clients. Switch only when the built generation differs from the active
    # one; skipped where home-manager is not installed. A switch restarts
    # user services home-manager manages (xfconf among them on XFCE), which
    # can take the panel and sandboxed apps down with it.
    if command -v home-manager >/dev/null; then
        new=$(home-manager build --no-out-link 2>/dev/null | tail -n 1)
        cur=$(readlink -f "${XDG_STATE_HOME:-$HOME/.local/state}/home-manager/gcroots/current-home" 2>/dev/null || true)
        if [ -z "$new" ]; then
            echo "home-manager build failed: not switched (run home-manager build to see why)"
            exit 1
        elif [ "$new" = "$cur" ]; then
            echo "home-manager: already active, no switch"
        else
            echo "home-manager: configuration changed, switching"
            home-manager switch
        fi
    fi

# The env file is written only if absent - it may hold settings by now. Then
# `just deploy` puts the binary and bundle where the unit expects them.
# One-time setup of the user service: env file, unit, enabled at login.
install-service:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p ~/.config/ldap ~/.config/systemd/user
    if [ ! -e ~/.config/ldap/env ]; then
        cargo run -q -p ldap-backend -- print-env-template \
            | sed "s|^LDAP_APP_STATIC_DIR=\$|LDAP_APP_STATIC_DIR=$HOME/.local/lib/ldap/web|" \
            > ~/.config/ldap/env
        chmod 600 ~/.config/ldap/env
        echo "wrote ~/.config/ldap/env"
    else
        echo "kept the existing ~/.config/ldap/env"
    fi
    install -m 644 systemd/ldap.service ~/.config/systemd/user/ldap.service
    systemctl --user daemon-reload
    systemctl --user enable ldap.service

# ---------------------------------------------------------------------------
# Installers (docs/install.md says what each one does on the target machine,
# docs/claude/installers.md how they are built). Everything ships from the
# flake's release packages, never from target/: `nix build` sees only what
# git knows, so an untracked file cannot leak into a release.

# Stage the Linux release: static binary, web bundle, install doc.
dist-stage-linux:
    #!/usr/bin/env bash
    set -euo pipefail
    nix build .#ldap-app -o result-app
    rm -rf dist/stage/linux && mkdir -p dist/stage/linux
    install -m755 result-app/lib/ldap-app/ldap-backend dist/stage/linux/ldap-backend
    cp -r result-app/lib/ldap-app/web dist/stage/linux/web
    chmod -R u+w dist/stage/linux/web
    cp docs/install.md dist/stage/linux/install.md

# The key that signs the .rpm, made once. The private half stays outside
# the repo and outside the Nix store (~/.local/share/ldap-app/signing,
# owner-only, no passphrase so `just dist` runs unattended); the public half
# is dist/linux/ldap-app.asc, committed and shipped beside the packages.
# Losing the private key means a new key that every user imports again.
#
# Make the package signing key (once).
signing-key:
    #!/usr/bin/env bash
    set -euo pipefail
    dir=$HOME/.local/share/ldap-app/signing
    if [ -f "$dir/private.asc" ]; then echo "kept the existing key in $dir"; exit 0; fi
    install -d -m 700 "$dir" "$dir/gnupg"
    export GNUPGHOME=$dir/gnupg
    gpg --batch --quiet --pinentry-mode loopback --passphrase '' \
        --quick-gen-key "ldap-app packages" rsa4096 sign never
    fpr=$(gpg --batch --list-secret-keys --with-colons | awk -F: '/^fpr/ {print $10; exit}')
    (umask 077 && gpg --batch --armor --pinentry-mode loopback --passphrase '' --export-secret-keys "$fpr" > "$dir/private.asc")
    gpg --batch --armor --export "$fpr" > dist/linux/ldap-app.asc
    echo "key $fpr: private in $dir, public in dist/linux/ldap-app.asc"

# .deb, .rpm and Arch packages (nfpm) and the per-user tarball, into dist/out.
# `release` is the package release number.
#
# Build the Linux packages and tarball into dist/out.
dist-linux release="1": dist-stage-linux
    #!/usr/bin/env bash
    set -euo pipefail
    v=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
    mkdir -p dist/out
    key=$HOME/.local/share/ldap-app/signing/private.asc
    [ -f "$key" ] || { echo "no signing key: run just signing-key first" >&2; exit 1; }
    for p in deb rpm archlinux; do
        LDAP_APP_VERSION=$v LDAP_APP_RELEASE={{release}} LDAP_APP_SIGNING_KEY=$key \
            nfpm package --config dist/linux/nfpm.yaml --packager $p --target dist/out/
    done
    cp dist/linux/ldap-app.asc dist/out/
    t=ldap-app-$v-x86_64-linux; d=dist/stage/$t
    rm -rf "$d" && mkdir -p "$d"
    cp -r dist/stage/linux/ldap-backend dist/stage/linux/web dist/stage/linux/install.md \
        dist/linux/install.sh dist/linux/ldap.user.service "$d/"
    tar -C dist/stage --owner=0 --group=0 -czf dist/out/$t.tar.gz $t
    # The same under names without a version, for the README's links
    # (github.com/…/releases/latest/download/<name> needs a name that is
    # the same in every release). Release 1 only: the install tests' 2 is
    # not a release.
    if [ "{{release}}" = 1 ]; then
        cp dist/out/ldap-app-$v-1.x86_64.rpm dist/out/ldap-app.x86_64.rpm
        cp dist/out/ldap-app_$v-1_amd64.deb dist/out/ldap-app_amd64.deb
        cp dist/out/ldap-app-$v-1-x86_64.pkg.tar.zst dist/out/ldap-app-x86_64.pkg.tar.zst
        cp dist/out/$t.tar.gz dist/out/ldap-app-x86_64-linux.tar.gz
    fi
    ls -l dist/out

# The Windows zip into dist/out. The MSI is made from this zip on Windows
# (scripts\build-msi.ps1, WiX v5): its setup wizard needs dialogs, which
# wixl cannot make.
#
# Build the Windows zip into dist/out (the MSI: scripts\build-msi.ps1 on Windows).
dist-windows:
    #!/usr/bin/env bash
    set -euo pipefail
    v=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
    nix build .#ldap-app-windows -o result-windows
    nix build .#ldap-app-ui -o result-ui
    rm -rf dist/stage/windows && mkdir -p dist/stage/windows dist/out
    # -p keeps the store's fixed mtimes, so the zip is byte-identical
    # from one build to the next (see the cmp below).
    install -p -m644 result-windows/bin/ldap-backend.exe dist/stage/windows/ldap-backend.exe
    cp -rLp result-ui dist/stage/windows/web && chmod -R u+w dist/stage/windows/web
    # The zip, for running without installing: unzip anywhere, start
    # ldap-backend.exe (docs/install.md). Also the MSI's input.
    z=$PWD/dist/out/ldap-$v-windows-x64.zip; t=$z.new; rm -f "$t"
    (cd dist/stage/windows && zip -qrX "$t" ldap-backend.exe web) && zip -qjX "$t" docs/install.md dist/windows/LDAP.url
    # An unchanged zip keeps its old mtime, so test-windows still accepts
    # MSIs built (or downloaded) after it; a changed one makes them stale.
    if cmp -s "$t" "$z"; then rm "$t"; else mv "$t" "$z"; fi
    # The same under a name without a version, for the README's link
    # (github.com/…/releases/latest/download/<name> needs a name that is
    # the same in every release). build-msi.ps1 does the same for the MSI.
    cp "$z" dist/out/ldap-windows-x64.zip
    ls -l dist/out/ldap-*
    echo "next, on Windows: scripts\\build-msi.ps1 (reads $z)"

# Install tests in containers with systemd and a real user manager (Debian,
# Ubuntu, Fedora, openSUSE, Arch, the tarball). Rootless podman; images
# shared with glpi-inv in ~/.cache/glpi-inv-containers. App on :3392.
#
# Test the Linux installers in containers: debian ubuntu fedora opensuse arch tarball, or all.
test-install distro="all": dist-linux
    scripts/test-install.sh {{distro}}

# The NixOS install in a VM (nix/vm-test.nix): the module as the README
# gives it, a lingering user and one who logs in on the console, against
# a real OpenLDAP in the VM; plus the module refusing a password.
#
# Test the NixOS module in a VM.
test-nixos:
    nix build .#checks.x86_64-linux.nixos-module .#checks.x86_64-linux.nixos-module-refuses-password -L --no-link --max-jobs 1

# The zip and the MSI (install, upgrade to patch+1, uninstall) under Wine.
# Wine is not Windows. App on :3394. The two MSIs come from Windows, built
# from this zip: scripts\build-msi.ps1, and with -Version <patch+1>.
#
# Test the Windows installers under Wine.
test-windows:
    #!/usr/bin/env bash
    set -euo pipefail
    v=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
    up=${v%.*}.$(( ${v##*.} + 1 ))
    just dist-windows
    for m in ldap-$v-x64.msi ldap-$up-x64.msi; do
        [ dist/out/$m -nt dist/out/ldap-$v-windows-x64.zip ] || {
            echo "dist/out/$m missing or older than the zip: on Windows run scripts\\build-msi.ps1 and scripts\\build-msi.ps1 -Version $up, copy both here" >&2
            exit 1
        }
    done
    LDAP_UPGRADE_VERSION=$up nix shell --inputs-from . nixpkgs#wineWow64Packages.stable nixpkgs#unzip nixpkgs#curl \
        --command scripts/test-windows.sh

# Every installer, with SHA256SUMS, into dist/out - but the MSI, which
# scripts\build-msi.ps1 adds on Windows (to SHA256SUMS too).
dist: dist-linux dist-windows
    cd dist/out && rm -f SHA256SUMS && sha256sum * > SHA256SUMS && cat SHA256SUMS

# A release is two halves on one GitHub release: push the tag v<version>
# and the `windows` workflow attaches the zip and the MSI (it builds the
# MSI on Windows); this attaches the Linux packages, built and signed here
# (the signing key stays on this machine). Either one makes the release, as
# a draft, if it is not there yet; each merges its own files into the
# release's SHA256SUMS. Publish the draft on GitHub once both are on it.
#
# Attach the Linux packages to the GitHub release of this version.
release-linux: dist-linux
    #!/usr/bin/env bash
    set -euo pipefail
    v=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1); tag=v$v
    git ls-remote --exit-code --tags origin "$tag" >/dev/null || { echo "push the tag first: git tag $tag && git push origin $tag" >&2; exit 1; }
    cd dist/out
    files=(ldap-app_$v-1_amd64.deb ldap-app_amd64.deb ldap-app-$v-1.x86_64.rpm ldap-app.x86_64.rpm
           ldap-app-$v-1-x86_64.pkg.tar.zst ldap-app-x86_64.pkg.tar.zst
           ldap-app-$v-x86_64-linux.tar.gz ldap-app-x86_64-linux.tar.gz ldap-app.asc)
    gh release view "$tag" >/dev/null 2>&1 ||
        gh release create "$tag" --draft --verify-tag --title "ldap $v" \
            --notes "Linux packages attached by just release-linux; the windows workflow attaches the Windows files."
    # Keep the other lines (the Windows files'), replace these files' own.
    gh release download "$tag" --pattern SHA256SUMS --output old-sums --clobber 2>/dev/null || : > old-sums
    { awk 'NR == FNR { mine[$0]; next } !($2 in mine)' <(printf '%s\n' "${files[@]}") old-sums
      sha256sum "${files[@]}"; } | sort -k2 > SHA256SUMS
    rm old-sums
    gh release upload "$tag" "${files[@]}" SHA256SUMS --clobber
    echo "attached; publish on GitHub once the windows workflow has attached its files too"

clean:
    cargo clean
    rm -rf frontend/fro/dist

# The docs/*.md the app serves as pages, rebuilt as standalone HTML into the
# frontend's assets (images embedded, light and dark from docs/doc-style.html).
# Edit the markdown, then run this; never edit the HTML.
docs-html:
    cd docs && nix shell nixpkgs#pandoc --command pandoc connecting-to-ldap.md -f gfm -t html5 -s --embed-resources --metadata title="Connecting to LDAP" -H doc-style.html -o ../frontend/fro/assets/docs/connecting-to-ldap.html
    cd docs && python3 inline-svg.py ../frontend/fro/assets/docs/connecting-to-ldap.html connecting-to-ldap.svg
