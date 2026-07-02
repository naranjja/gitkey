<div align="center">

# 🔑 Gitkey

**A friendly desktop app for SSH keys, Git identities, and painless `git push`**

Local-first · Cross-platform · Built with Tauri v2 + Rust + React

<br />

![Gitkey Profiles page — manage GitHub, GitLab, and other Git identities](./public/screenshot.png)

*Profiles page — manage GitHub, GitLab, and other Git identities side by side*

<br />

🚀 **Get started in minutes** — no terminal wizardry required  
🔐 **Your private keys stay on your machine** — never uploaded  
🌐 **Works with GitHub, GitLab, Bitbucket & more**

</div>

---

## ✨ What is Gitkey?

Gitkey helps you manage the stuff that makes Git over SSH work:

- 🔑 **SSH keys** in `~/.ssh`
- 🛡️ **SSH agent** — see what's loaded, load/unload keys
- 👤 **Profiles** — link a key to a host alias like `github-personal` or `gitlab-work`
- 📦 **Repositories** — point a local repo at the right identity
- ✅ **Connection tests** — verify your setup before you `git push`

Perfect if you've ever hit `Permission denied (publickey)` and weren't sure why.

---

## 🎯 Features

| | |
|---|---|
| 🔍 **Key scanner** | List keys in `~/.ssh` with fingerprints & labels (private keys hidden by default) |
| ✨ **Key generator** | Create ed25519 / RSA 4096 pairs via `ssh-keygen` |
| 🛡️ **Agent manager** | Start the agent, load/unload keys — no manual `ssh-add` |
| 📝 **SSH config** | Managed `~/.ssh/config` blocks with automatic backups |
| 👤 **Identity profiles** | Keys + host aliases + optional Git `user.name` / `user.email` |
| 📂 **Git repos** | Inspect remotes, preview & apply identity changes |
| 🧪 **Diagnostics** | `ssh -T` tests with clear, beginner-friendly results |
| 🪟 **Windows-friendly** | One-click fix so Git uses the same SSH as your agent |

---

## 🧭 Guided setup

Open **Get started** and walk through six steps:

1. 🛡️ Start the SSH agent  
2. 🔑 Create an SSH key  
3. 📤 Add your public key to your Git host  
4. 👤 Create a profile & link the key  
5. 🧪 Load the key and test the connection  
6. 🪟 Fix Git SSH on Windows (if needed)  

Then `git push` should just work. ✅

---

## 📋 Prerequisites

| Tool | Notes |
|------|-------|
| [Node.js](https://nodejs.org/) 20+ | Frontend tooling |
| [pnpm](https://pnpm.io/) | Package manager |
| [Rust](https://www.rust-lang.org/tools/install) | Tauri backend |
| [Tauri prerequisites](https://tauri.app/start/prerequisites/) | Platform-specific deps |
| OpenSSH + Git | `ssh`, `ssh-add`, `ssh-keygen`, `git` on PATH |

---

## 🛠️ Development

```bash
pnpm install
pnpm tauri dev
```

> 💡 **Tip:** If you see `cargo metadata ... program not found` right after installing Rust, restart your terminal — or just run the command above. The `pnpm tauri` script prepends `%USERPROFILE%\.cargo\bin` to PATH on Windows automatically.

---

## 📦 Build

```bash
pnpm tauri build
```

Installers land in `src-tauri/target/release/bundle/`.

---

## 🗂️ Project layout

```
gitkey/
├── src/                    # React UI (pages, components, API)
├── src-tauri/
│   ├── src/commands/       # Tauri command handlers
│   ├── src/services/       # SSH, git, filesystem, subprocess logic
│   └── src/models/         # Serde types shared with the frontend
└── public/
    └── screenshot.png      # App screenshot for docs
```

---

## 🔒 Security

- 🦀 All subprocess calls run in **Rust** with an allowlisted set of tools  
- 🙈 Private keys are **never** sent to the UI unless you explicitly reveal them  
- 📁 SSH keys stay in `~/.ssh` — profile metadata lives in your app config dir  
- 💾 SSH config changes create **timestamped backups** before writing  

---

## 🧱 Tech stack

`Tauri v2` · `Rust` · `React` · `TypeScript` · `Tailwind CSS` · `pnpm`

---

<div align="center">

**Made for humans who just want to push code.** 🚀

</div>
