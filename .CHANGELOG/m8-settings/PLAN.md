# M8 — Settings and polish

Goal: a Settings screen (General, Terminal/Appearance, Keyboard, Language servers), import from Ghostty,
the `Ctrl+Shift+K` command palette and the `F1` shortcut sheet — all driven by one shortcut registry with
user overrides.

Doc refs: TECHNICAL.md R5, §3.5 Settings, §3.5 Language (server mapping), §5 (Shortcuts, rule for global
shortcuts, palette, Waiting first), §6.1 (versioned stored JSON), §8 (M8 row).

Scope notes: base `integration` 16105a6. Settings are app-wide (per-project settings stay in projects).
The shortcut registry and overrides map already exist in the UI (M1 T6); M8 persists overrides in the
backend and adds the editor.

## Acceptance
- [x] Given Settings → Terminal, When the font family/size, theme, cursor style/blink or scrollback change, Then every open terminal updates live and the value survives a restart.
- [x] Given Settings → General, Then UI language, default shell (used by new sessions' login environment), default worktree mode for new projects, LSP idle grace, and stall thresholds can be changed and persist.
- [x] Given `~/.config/ghostty/config` (and its `config-file` includes), When "Import from Ghostty" is used, Then `font-family`, `font-size`, `theme` (built-in name or file) and palette/background/foreground/cursor colors are mapped, shown as a preview and applied only after confirming; unknown keys are listed as skipped.
- [x] Given Settings → Keyboard, Then every action is listed with its effective binding; recording a combination shows conflicts in the same scope and warns when a global binding breaks the terminal rule; actions can be unbound, reset one/all, export/import JSON; overrides persist (versioned).
- [x] Given `Ctrl+Shift+K`, Then the palette lists actions (with effective bindings), sessions (Waiting first), projects, worktrees and recent files; Enter runs/jumps.
- [x] Given `F1`, Then a sheet lists every shortcut by group with effective bindings, searchable.
- [x] Given Settings → Language servers, Then the language → command mapping can be edited and persists.
- [x] Gate green.

## Tasks
- [x] T1 Settings backend — agent: rust-feature-builder
  - Scope: `settings` module: `AppSettings` (versioned JSON, `schema_version`, pure upgrade fns): terminal (font family/size, theme name + colors, cursor, scrollback), general (shell, default worktree mode, LSP idle grace, stall thresholds), keybindings overrides (`actionId → binding | null`), language server mapping. Use cases `GetSettings`, `UpdateSettings` (partial patch, validated), `ResetSettings(section)`, `ImportGhosttyConfig` (pure parser in domain: `key = value`, comments, `config-file` includes with cycle guard, `palette = N=#rrggbb`; built-in theme names resolved from Ghostty's themes dir if present, else reported) returning a preview, `ApplyGhosttyImport`. Event `settings-changed`. Consumers read settings through the contract: sessions (shell), projects (default worktree mode on open), language (grace, mapping), agents (stall thresholds) — live where cheap, next use otherwise.
  - Done when: domain tests (validation, upgrades, Ghostty parser incl. includes/palette/unknown keys), handler tests, migration test if a table changes, bindings regenerated, gate green.
- [x] T2 Settings UI, keyboard editor, palette, F1 — agent: ui-feature-builder
  - Depends on: T1
  - Scope: Settings view (open with `Ctrl+,`-equivalent allowed by the terminal rule — use `Ctrl+Shift+,` — and from the status bar): General, Terminal (live preview), Keyboard (recorder, conflicts, terminal-rule warning, unbind, reset, import/export JSON), Language servers; Ghostty import dialog with preview; xterm reads terminal settings live; registry applies backend overrides; `cmdk` palette (`Ctrl+Shift+K`); `F1` sheet; i18n en+es.
  - Done when: Vitest under StrictMode per scenario; headless screenshots; gate green.
