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

## Quick start

```sh
nix develop
just run              # backend on 127.0.0.1:3300
just dev-frontend     # UI with hot reload on :8199
```

Settings are environment variables; list them with
`cargo run -- print-env-template`.
