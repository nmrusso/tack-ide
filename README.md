<p align="center"><img src="apps/desktop/src-tauri/icons/tack-ide.svg" alt="" width="96" height="96"></p>

# Tack IDE

**Run every agent. Lose track of none.**

Tack IDE is a desktop app for Linux, macOS and Windows to run and supervise many [Claude Code](https://www.anthropic.com/claude-code)
and [Codex](https://github.com/openai/codex) sessions at once. Every session gets a name, a real
terminal and a live status, so you know which agent is working, which one is waiting for you, and what
each one changed.

![Several agents working side by side](site/media/flow-multi-agent.gif)

> **Status:** early. Linux (x86_64), macOS (Apple Silicon and Intel) and Windows 10/11 (x64).

## Install

Download the latest version from [Releases](https://github.com/nmrusso/tack-ide/releases/latest):

- **AppImage**: `chmod +x tack-ide_*_amd64.AppImage`, then run it. Updates arrive in the app; you
  confirm each one.
- **.deb** (Debian, Ubuntu and derivatives): `sudo apt install ./tack-ide_*_amd64.deb`. Updates come
  with the package.
- **.dmg** (macOS, Apple Silicon and Intel): open it and drag Tack IDE to Applications. It is not
  signed by Apple yet: on first launch choose Done, then System Settings → Privacy & Security → Open
  Anyway, or run `xattr -dr com.apple.quarantine "/Applications/Tack IDE.app"`. Updates arrive in
  the app.
- **-setup.exe** (Windows 10/11, x64): run `tack-ide_*_x64-setup.exe`. It installs for your user
  only, with no admin rights. Until the installer is signed, SmartScreen asks first: choose More
  info, then Run anyway. Updates arrive in the app.

Tack IDE runs the real `claude` and `codex` CLIs: install at least one and log in first.

## What it does

- **Your CLIs, unchanged.** The real `claude` and `codex` in embedded terminals, with your login,
  settings and skills. No API key.
- **Status from the CLIs' own hooks.** Working, waiting or idle, for each session and its subagents.
- **Inbox.** Every question and permission request in one place. Claude Code requests are answered
  there; a Codex session is opened so you answer in its terminal.
- **Review and send back.** Read a session's changes as a side-by-side diff, comment on the lines, and
  send the comments to its prompt as one review.
- **Worktrees when you want them.** A session starts in the project folder; give it its own worktree
  and branch if it needs one.
- **Preview.** Open your dev server's page, mark an element and tell the agent what to change.
- **Sessions that come back.** Reopen the app and resume each conversation, or save a layout as a set.
- **Local only.** No account, no server, no telemetry.

Opening a folder is not trusting it. Until you trust a project, the app does not start the language
servers that would run its code, nor the commands its git configuration names.

## Build from source

You need Linux, `git`, Node.js 22, [pnpm](https://pnpm.io) 10, [Rust](https://rustup.rs) 1.95 or
newer, and Tauri's system packages. On Debian or Ubuntu:

```bash
sudo apt install build-essential curl wget file patchelf libssl-dev libxdo-dev \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
```

Then:

```bash
pnpm install
pnpm dev                        # run it
pnpm -C apps/desktop build      # or build the .deb and the AppImage
```

To use it you also need at least one agent CLI installed and signed in. The GitHub CLI (`gh`, for pull
request status) and language servers are optional.

## Development

- `pnpm gate` runs everything that must pass: formatting, clippy, the Rust tests (architecture rules
  included), TypeScript, ESLint and Vitest.
- [docs/TECHNICAL.md](docs/TECHNICAL.md) is the design: Rust crates with a hexagonal architecture, one
  per module, and a React UI.
- [docs/RELEASING.md](docs/RELEASING.md) explains how a release is built and signed.
- [site/](site/README.md) holds the project's page and how its images are captured.

## License

[Apache-2.0](LICENSE).

Tack IDE is an independent project, not affiliated with or endorsed by Anthropic or OpenAI.
