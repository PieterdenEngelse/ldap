# CLAUDE.md

Guidance for Claude Code working in this repository.

## What this is

**ldap** — a web app over the OpenLDAP directory on this box.
*(TODO: one paragraph on the question this app answers that the directory
tools themselves do not.)*

Layout follows `~/Projects/glpi-inv` — workspace with `backend/`,
`frontend/fro/`, `tools/`, plus `systemd/`, `scripts/`, `docs/`, and a
`Justfile` as the one definition of every command. Stack is the same:
**axum** backend, **Dioxus 0.7** web frontend, Tailwind + daisyUI.

## Build and run

**There is no system-wide Rust on this machine.** Everything goes through
the dev shell:

```sh
nix develop --command just --list
```

| recipe | what |
|---|---|
| `just build` | backend only |
| `just gate` | fmt check + tests |
| `just gate-rust` | the above plus clippy, frontend included |
| `just build-frontend` | wasm bundle via dx |
| `just dev-frontend` | dx dev server on :8199, hot reload (needs `just run`) |
| `just run` | the backend on 127.0.0.1:3300 |
| `just probe [url]` | read the root DSE directly, bypassing backend and browser |
| `just deploy` | install to `~/.local/lib/ldap`; restarts `ldap.service` only if the backend binary changed (starts it if stopped); then `home-manager switch` if home-manager is installed and its built generation differs from the active one |

`cargo build` at the root builds **only** the backend (`default-members`).
The frontend is a wasm target.

The flake sees only files git knows - `git add -N` a new source file.

## Rules

- **Every setting is registered in `backend/src/settings.rs`** and read
  through `settings::var`. A test fails on a stray `env::var("LDAP_APP…")`;
  `ldap-backend print-env-template` is generated from the registry.
- **An unreachable server must never render as an empty list.** The backend
  answers 502 with the server's own message; the frontend keeps "backend
  unreachable", "directory error" and "empty result" as distinct states.
- **Credentials come from the environment only** (`~/.config/ldap/env`,
  chmod 600). Never a file in the repo, never anything Nix copies - store
  paths are world-readable.
- **The frontend's response types duplicate the backend's** deliberately
  (no shared crate). Every field `Option`, so drift degrades to a blank
  cell. Change the two together.
- **Modals should never scroll, if at all possible.** When the content
  does not fit, first let the modal grow, up to the whole window
  (`InfoButton { wide: true }`). Split it into tabs only if it still does
  not fit at full window size.
- **`dioxus` stays `=`-pinned to the dx in flake.nix**; bump both together.
  `dioxus-router` stays a caret range.

## Where the rest lives

Topic notes go in `docs/claude/`, one file per area, each self-contained.

| file in `docs/claude/` | read it before |
|---|---|
| *(none yet)* | |
