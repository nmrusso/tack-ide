# M16 — Code assistant in the editor, on the Claude Code / Codex harness

Goal: from the editor, ask the agent to change or explain code in place — select code (or put the cursor),
press a shortcut, type an instruction — and get a diff to accept or reject, or an explanation. It runs on
the user's own Claude Code (`claude -p`) or Codex (`codex exec`), so it uses their subscription, CLAUDE.md /
AGENTS.md, skills and settings. No new API keys.

Decisions (user, 2026-12-14): harness-based assistant first; ghost-text autocomplete (needs a fast model:
API Haiku or a local model) is a later, optional milestone.

Doc refs: TECHNICAL.md §3.5 Provider, Files (editor), Settings, §5.

## Acceptance
- [x] Given a file open in the editor, When I press the assist shortcut (default `Ctrl+K`, check the keymap for clashes; rebindable), Then an inline prompt opens at the selection/cursor with modes Edit (default) and Ask.
- [x] Given Edit with a selection, Then the agent receives the file path, language, the selection with line numbers, surrounding context, and the instruction; it runs read-only (it may read/grep other files of the project but never writes); the result is shown as an inline diff over the selection with Accept (`Ctrl+Enter`) / Reject (`Esc`) / Retry with a follow-up.
- [x] Given Edit with no selection, Then the result is inserted at the cursor (shown as an added block to accept/reject).
- [x] Given Ask, Then the answer streams as Markdown in a popover/side card anchored to the selection; code blocks have "Insert at cursor" / "Replace selection".
- [x] Given `@path` in the instruction, Then those files are added as context (completion of paths from the project tree).
- [x] Given a running request, Then progress shows (streaming text, "reading X"), it can be cancelled, and it times out with a clear error; errors (CLI missing, not logged in, rate limit) say what to do.
- [x] Given Settings → Assistant, Then I choose provider (Claude / Codex), model (e.g. claude haiku/sonnet, codex default), and whether project instructions/skills are loaded; per-request provider override in the prompt.
- [x] Accepted changes go through the normal editor buffer (undoable, dirty state, save as usual); the assistant never writes to disk itself.
- [x] The working directory is the file's worktree root, so CLAUDE.md/AGENTS.md and skills of that worktree apply.
- [x] Gate green.

## Tasks
- [x] T1 Backend: assist module — agent: rust-feature-builder
  - Scope: new `assist` module (crate). Domain: `AssistRequest {mode: edit|ask, root, file_path, language, selection {start_line, end_line, text}|cursor, context_before/after, instruction, mentions[], provider, model?}`; prompt composer (pure) producing a strict output contract for Edit (only the replacement code between unique markers, no prose) and Markdown for Ask; response parser (tolerant: strips fences, detects missing markers → error kind). Port `AssistEngine` with adapters: `ClaudeHeadless` (`claude -p` with streaming JSON output, read-only tools only — Read/Grep/Glob, no Edit/Write/Bash —, chosen model, cwd = worktree root) and `CodexExec` (`codex exec` with JSON events, read-only sandbox). Verify the exact flags with `claude --help` / `codex exec --help` (help output only; do NOT run real prompts). Process: login-shell PATH like sessions do, timeout, cancel kills the process group, stdout streaming → events. Commands: `startAssist(request)` → `{requestId}`, `cancelAssist({requestId})`; events `assist-progress {requestId, kind: text|tool|done|error, ...}`; result `{replacement?|markdown?}`; error kinds: cliMissing, notAuthenticated, rateLimited, timeout, cancelled, badOutput, failed. Settings: an `assistant` section (provider, model per provider, load project context: bool, timeout) via the settings contract. Mentions resolved through the Files contract (allow-listed roots).
  - Done when: composer/parser unit tests, adapter tests against fake `claude`/`codex` scripts emitting recorded-shape JSON streams (incl. errors, slow output, cancel), settings tests, bindings regenerated, gate green. Never run real claude/codex in tests.
- [x] T2 UI: inline prompt, diff preview, Ask card, @mentions, settings page — agent: ui-feature-builder
  - Depends on: T1.
  - Done when: Vitest under StrictMode; headless screenshots; gate green.
