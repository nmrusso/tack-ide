# M6 — LSP bridge

Goal: basic language intelligence in the editor (go to definition, references, hover, diagnostics, completion) using open-source language servers started lazily per (root, language).

Doc refs: TECHNICAL.md §1.1 (R16), §2 (LSP row), §3.5 Language, §8 (LSP memory).

Scope notes: this track builds the backend bridge and a small UI integration package (`src/language/`) that exposes a CodeMirror extension factory; wiring it into the Files editor happens when M5a merges. UI strings in `src/language/i18n/{en,es}.ts`.

## Acceptance
- [x] Given a supported language server installed, When a file of that language is opened under a root, Then a server starts once for (root, language) and LSP messages flow both ways.
- [x] Given a server not installed, Then the app reports which one is missing and the command to install it, and never installs anything itself.
- [x] Given the last file of that language is closed, Then its server stops after a short grace period (default 30 s); at most K servers live at once (default 6, least recently used stops first).
- [x] Given the app exits, Then every server process is gone.
- [x] The language → command map is configurable (defaults from §3.5).
- [x] Gate green.

## Tasks
- [x] T1 Build the `language` module (backend) — agent: rust-feature-builder
  - Scope: `crates/language`: ports `LanguageServerLocator`, `LanguageServerLauncher` (stdio JSON-RPC framing `Content-Length`), use cases `OpenLanguageDocument`, `CloseLanguageDocument`, `ConnectLanguageServer`, `SendToLanguageServer`, `StopLanguageServer`, `ListLanguageServers`, document-driven stop (grace after the last document closes, reload re-registration) + LRU cap; Tauri commands with a `Channel` per server for server→client messages; shutdown kills all.
  - Done when: application tests with fakes; infra test with a tiny fake LSP server script (initialize round-trip, framing, stop after the last document closes, kill on shutdown); gate green.
- [x] T2 Build the LSP client integration (UI) — agent: ui-feature-builder
  - Scope: `src/language/`: a transport for `@codemirror/lsp-client` over the Tauri commands/channel; `languageExtensions(root, path)` factory returning the CodeMirror extensions (definition, references, hover, diagnostics, completion); missing-server notice component.
  - Depends on: T1
  - Done when: Vitest with a fake transport (initialize, hover, diagnostics rendering); gate green.

## Merge notes
- On merge with M1: feed the login-shell PATH into `PathLanguageServerLocator` (desktop launches miss ~/.cargo/bin, ~/.local/bin, npm global).
