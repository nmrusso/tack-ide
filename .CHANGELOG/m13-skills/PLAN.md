# M13 — Skills, commands and agents catalog

Goal: see every skill, slash command and agent definition available to a session — the user's own
(system) and the project's — and use them from the app.

Doc refs: TECHNICAL.md §3.5 Provider, §3.5 Files, §5 (right panel, palette).

Sources (Claude Code; verify current layouts on disk, read-only):
- User: `~/.claude/skills/<name>/SKILL.md`, `~/.claude/commands/**/*.md`, `~/.claude/agents/*.md`.
- Project: `<root>/.claude/skills/…`, `<root>/.claude/commands/…`, `<root>/.claude/agents/…` (the session's
  active worktree root, so a worktree's own copies are shown).
- Plugins: skills/commands/agents of enabled plugins (installed plugins dir + enabled list in settings) — namespaced `plugin:name`.
- Codex: `~/.codex/prompts/*.md` (custom prompts) and project `AGENTS.md` if present; skills if Codex has an equivalent dir.
- Frontmatter: `name`, `description`, `allowed-tools`, `model`, `argument-hint`, `disable-model-invocation`, etc. — parsed tolerantly.

## Acceptance
- [x] Given a session, Then a "Skills" tab (right panel) lists skills, commands and agents grouped by source (Project / User / Plugin `<name>` / Codex), each with name, description and source; search filters by name/description.
- [x] Given an item, Then its file renders as Markdown (frontmatter shown as a small table) and "Open in editor" opens it as a pane.
- [x] Given "Use in session", Then `/<name> ` (skills/commands; `plugin:name` when namespaced) is typed into the session's terminal without submitting; for agents, a prompt template "Use the <name> agent to …" is typed.
- [x] Given the palette (`Ctrl+Shift+K`), Then skills/commands are listed too and Enter types them into the active session.
- [x] Given files change (a skill added/edited), Then the list updates live.
- [x] Given a name defined in both project and user scope, Then both are listed with which one wins marked (project over user, as Claude Code resolves).
- [x] Gate green.

## Tasks
- [x] T1 Backend: catalog — agent: rust-feature-builder
  - Scope: new `catalog` module (crate): `CatalogItem {kind: skill|command|agent|prompt, name, qualified_name, description, source: project|user|plugin(name)|codex, path, frontmatter: map, shadowed_by?}`; pure frontmatter parser (YAML subset, tolerant); port `CatalogSources` (fs adapter reading the locations above, plugin discovery from Claude's plugin install metadata if readable); query `listCatalog({sessionId | root})`, `readCatalogItem({path})` (allow-listed to discovered paths only); watch via the Files contract (watch_entries on the catalog dirs) → `catalog-changed`; `typeIntoSession` reuses the sessions `SendToSession` contract if present, else adds `TypeIntoSession {session_id, text}` (no submit).
  - Done when: parser tests, fs adapter tests on fixtures under the scratchpad (fake HOME), precedence tests, watch test, bindings regenerated, gate green. Never read the real ~/.claude or ~/.codex in tests.
- [x] T2 UI: Skills tab + palette — agent: ui-feature-builder
  - Depends on: T1.
  - Done when: Vitest under StrictMode; headless screenshots; gate green.
