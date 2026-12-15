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

clean:
    cargo clean
    rm -rf frontend/fro/dist

# The docs/*.md the app serves as pages, rebuilt as standalone HTML into the
# frontend's assets (images embedded, light and dark from docs/doc-style.html).
# Edit the markdown, then run this; never edit the HTML.
docs-html:
    cd docs && nix shell nixpkgs#pandoc --command pandoc connecting-to-ldap.md -f gfm -t html5 -s --embed-resources --metadata title="Connecting to LDAP" -H doc-style.html -o ../frontend/fro/assets/docs/connecting-to-ldap.html
    cd docs && python3 inline-svg.py ../frontend/fro/assets/docs/connecting-to-ldap.html connecting-to-ldap.svg
