# m16-code-assist — feature notes

## T1 Backend (assist module)

Module `crates/assist` (TECHNICAL.md §3.5 Assistant). Settings → Assistant lives in `crates/settings`
(section `assistant`, shape 1).

### CLI flags, confirmed from `--help` (no real prompt was run)

`claude 2.1.346` (`claude --help`):

- `-p/--print`; prompt read from stdin when no positional prompt is given.
- `--output-format stream-json` (only with `--print`); `--verbose`; `--include-partial-messages`
  (only with `--print` and `stream-json`: `stream_event` lines with `content_block_delta` /
  `text_delta`).
- `--tools <tools...>` (built-in tools available: `""`, `default` or names), `--allowedTools`,
  `--disallowedTools` (comma or space separated).
- `--permission-mode` choices: `acceptEdits`, `auto`, `bypassPermissions`, `manual`, `dontAsk`,
  `plan`. Used: `dontAsk`.
- `--model <model>` (alias or full name), `--no-session-persistence` (only with `--print`),
  `--strict-mcp-config`, `--safe-mode` (CLAUDE.md, skills, plugins, hooks, MCP off; auth, model and
  built-in tools work). Not used: `--bare` (forces API-key auth, breaks subscription logins).

`codex-cli 0.169.0` (`codex exec --help`):

- `codex exec [OPTIONS] [PROMPT]`; `-` (or no prompt) reads the prompt from stdin.
- `--json` (JSONL events on stdout), `--color never`, `-s/--sandbox read-only`,
  `--skip-git-repo-check`, `--ephemeral` (no session files), `-C/--cd <DIR>`, `-m/--model`,
  `-c key=value` (used: `project_doc_max_bytes=0` to skip AGENTS.md without project context).

Event shapes (fixtures in `crates/assist/tests/infrastructure/fixtures/*.jsonl`) follow the
documented stream formats; they were not recorded from live runs.

### Contracts for the UI (generated in `bindings.ts`)

- `commands.startAssist(StartAssistCommand) → AssistStartedView { requestId }`, rejects with
  `AssistCommandError { kind: AssistErrorKind, message }`.
- `commands.cancelAssist({ requestId }) → null`.
- `events.assistProgress` (`assist-progress`): `AssistProgressEvent`.
- `AppSettingsView.assistant: AssistantSettingsView`, `UpdateSettingsCommand.assistant?:
  AssistantSettingsPatch`, `SettingsSectionView` gains `"assistant"`.

## T2 UI (editor assistant, Settings → Assistant)

- Module `apps/desktop/ui/src/assist/` (`api`, `store`, `components`, `i18n`). `useCodeAssist({ root, path, view })`
  plugs into `CodeEditor`: a CodeMirror extension (block widget under the target's last line, target /
  removed line marks, keys at `Prec.highest`) and a React panel portaled into the widget.
- Keys (registry): `assist.open` `Ctrl+K` (scope `editor`; CodeMirror binds `Ctrl-k` only in its macOS
  Emacs keymap, and the terminal never sees it), new scope `assist`: `assist.send` `Enter`,
  `assist.accept` `Ctrl+Enter`, `assist.dismiss` `Esc` (cancel running → prompt, else reject / close).
- A selection is widened to whole lines; the result replaces that range (mapped through edits) as one
  isolated undo step. The removed lines are marked in place and the proposal is shown under them.
- The store attaches one `assist-progress` listener and awaits it before `startAssist`; events whose id
  has not arrived yet are buffered. Cancel returns to the prompt with the instruction.
- `MarkdownContent` gained `codeBlockActions` (buttons under each fenced block) for the Ask answer.
