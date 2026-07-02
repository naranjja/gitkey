# Gitkey

Local-first cross-platform Git Identity Manager built with Tauri v2, Rust, React, TypeScript, Tailwind CSS, and shadcn-style UI components.

## Features (MVP)

- Scan `~/.ssh` and list keys with fingerprints (private key contents hidden by default)
- Create ed25519 / RSA 4096 key pairs via `ssh-keygen`
- SSH agent status, load/unload keys
- Parse and edit `~/.ssh/config` with managed Gitkey blocks and timestamped backups
- Inspect Git repos, preview and apply remote URL / local `user.name` / `user.email` changes
- SSH connection tests (`ssh -T`) with classified results
- Identity profiles linking keys, Host aliases, agent actions, tests, and repo apply

## Prerequisites

- [Node.js](https://nodejs.org/) 20+
- [pnpm](https://pnpm.io/)
- [Rust](https://www.rust-lang.org/tools/install)
- [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS
- OpenSSH (`ssh`, `ssh-add`, `ssh-keygen`) and `git` on PATH

## Development

```bash
pnpm install
pnpm tauri dev
```

If you see `cargo metadata ... program not found` right after installing Rust, either **restart your terminal** or run the command above as-is — the `pnpm tauri` script prepends `%USERPROFILE%\.cargo\bin` to PATH automatically.

## Build

```bash
pnpm tauri build
```

## Project layout

- `src-tauri/src/commands/` — Tauri command handlers
- `src-tauri/src/services/` — filesystem, subprocess, parsing logic
- `src-tauri/src/models/` — serde types shared with the frontend
- `src/` — React UI (pages, components, API wrappers)

## Security notes

- All subprocess execution stays in Rust with an allowlisted set of tools
- Private keys are not sent to the UI unless explicitly revealed with confirmation
- Profile metadata is stored under your app config directory; SSH keys remain in `~/.ssh`
