# m16-code-assist — tests

| Scenario | Test file |
|---|---|
| Settings → Assistant: defaults, update, empty model = CLI default, model/timeout rules, reset, camelCase | `crates/settings/tests/application/assistant_settings.rs`, `crates/settings/src/domain/model/assistant_settings.rs` |
| Assistant section saved versioned and survives a restart | `crates/settings/tests/infrastructure/app_settings.rs` |
| Request rules (instruction, target, context, language, model, mentions, follow-up, unique markers) | `crates/assist/src/domain/model/assist_request.rs`, `code_selection.rs`, `assist_target.rs` |
| Prompt: file, language, selection lines / cursor, context, mentions, follow-up, read-only, strict Edit format, Markdown for Ask, fences | `crates/assist/src/domain/services/assist_prompt_composer.rs` |
| Answer parsing: markers, prose and fences dropped, CRLF, last pair, empty replacement, missing markers = badOutput, Ask Markdown | `crates/assist/src/domain/services/assist_response_parser.rs` |
| Edit with selection runs on the settings provider/model/timeout/context in the root; overrides | `crates/assist/tests/application/start_assist.rs` |
| Progress streams with the request id; Edit ends with the replacement, Ask with Markdown; nothing after the last step | `crates/assist/tests/application/start_assist.rs` |
| `@` mentions read once from the root; missing / binary / outside / too many refused; root known and holding the file | `crates/assist/tests/application/start_assist.rs` |
| CLI missing refuses `startAssist`; cancel one / unknown / malformed; cancel all waits for the runs | `crates/assist/tests/application/start_assist.rs`, `cancel_assist.rs` |
| `claude -p` adapter: exact flags, cwd, stdin, env (login env, no session vars), streaming, no-delta messages, auth / rate limit / execution / stderr errors, CLI missing, login PATH, cancel and timeout kill the group | `crates/assist/tests/infrastructure/claude_headless.rs` |
| `codex exec` adapter: exact flags, stdin, last message answers, transient error, failed turn, not logged in, model / no project context, cancel | `crates/assist/tests/infrastructure/codex_exec.rs` |
| Project files: canonical root, file inside root (symlink out refused), mentions text only and bounded | `crates/assist/tests/infrastructure/project_files.rs` |
| Whole module wired with in-memory settings and a fake CLI on the login PATH | `crates/assist/tests/infrastructure/module_wiring.rs` |
| Committed bindings match the commands | `apps/desktop/src-tauri/tests/bindings.rs` |
| Target from the editor: selection widened to whole lines (1-based, inclusive), cursor line/column, context on each side | `apps/desktop/ui/src/assist/store/assistTarget.test.ts` |
| `@` mentions: the one being typed, completion, every path once without punctuation | `apps/desktop/ui/src/assist/store/mentions.test.ts` |
| Request flow: listens before `startAssist`, early events kept, text / tool / done / error, bad answer, command errors, cancel (also before the id), follow-up, retry, close cancels, one listener | `apps/desktop/ui/src/assist/store/assistStore.test.ts` |
| `Ctrl+K` opens the prompt under the selection / at the cursor (Edit default, keyboard in it), `Esc` back to the editor (not the terminal), rebinding, key hints | `apps/desktop/ui/src/assist/components/codeAssist.test.tsx` |
| Sends file, language, target, context, instruction; progress ("Reading X"), `Esc` / Cancel, provider override, Ask mode | `apps/desktop/ui/src/assist/components/codeAssist.test.tsx` |
| `@` completion from the project sent as mentions; `Esc` closes only the list | `apps/desktop/ui/src/assist/components/codeAssist.test.tsx` |
| Edit result as an inline diff; `Ctrl+Enter` (panel or editor) puts it in the buffer — undoable, dirty; `Esc` rejects; cursor insert as an added block; follow-up carries the previous attempt | `apps/desktop/ui/src/assist/components/codeAssist.test.tsx` |
| Ask answer streams as Markdown; code blocks Replace selection / Insert at cursor; no Replace without a selection | `apps/desktop/ui/src/assist/components/codeAssist.test.tsx` |
| Errors say what to do (log in, install, wait), Try again, Edit the instruction, Assistant settings; Spanish | `apps/desktop/ui/src/assist/components/codeAssist.test.tsx` |
| `Ctrl+K` is editor-scoped (the terminal keeps it); the assistant's scope keys | `apps/desktop/ui/src/shared/shortcuts/shortcuts.test.tsx` |
| Settings → Assistant: defaults, save provider / models / context / timeout, empty model = CLI default, refused field named, reset; Keyboard lists the assistant; Spanish page list | `apps/desktop/ui/src/settings/components/SettingsDialog.test.tsx`, `settingsErrorText.test.ts` |
