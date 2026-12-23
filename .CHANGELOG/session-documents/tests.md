# Tests

## Test Scenarios
- D1 (Rust application) a written document is listed once, newest first; source code is not; a subagent's goes to its session
- D2 (Rust domain) paths in an answer: absolute, `~`, relative, backticks with spaces, links, line suffixes, punctuation; (application) only existing documents
- D3 (Rust application) a change in a Codex session's folder while it works
- D4 (Rust infrastructure) saved and read back, capped per session, gone with the session; (application) a missing file is marked
- D5 (UI) the list, its empty state and a missing file
- D6 (UI) the count of new ones, cleared by opening the tab, per session
- D7 (UI) inside the project: `openFile`; outside: the read-only pane per kind
- D8 (UI) arrows and buttons move between images and stop at the ends
- D9 (UI) the system's program for what cannot be shown; the menu's actions
- D10 (UI) links over rows wrapped by the terminal and by the CLI; a click outside the project opens the read-only pane
- D11 (Rust application, infrastructure) a path not listed is refused, a listed path replaced by a link is refused, no write exists

## Test Files
- T1 (D1–D4, D11, the backend of D7, D9, D10), under `crates/documents/`: inline in `src/domain/` (kinds, the list of a session,
  paths in an answer, spellings, network paths, programs), `tests/application/` (`record_reported_documents`, `codex_folder`,
  `record_printed_path`, `access`, `forget_gone_sessions`), `tests/infrastructure/` (`sqlite_documents`, `local_document_files`,
  `real_modules` with a fake Codex in a real PTY), `tests/presentation/event_handlers.rs`. Elsewhere:
  `crates/files/tests/application/other_modules.rs`, `crates/storage/tests/embedded_migrations.rs`,
  `crates/providers/tests/infrastructure/claude_hook_contract.rs`, inline in `claude_tool_use.rs` and `watched_roots.rs`.
- T2 (D10, the rows of a cut path), under `apps/desktop/ui/src/features/terminals/`: `domain/pathLinks.test.ts` (rows as Claude Code
  2.1.356 and Codex 0.179.0 drew them at 80 columns for a synthetic answer), `adapters/xtermLinks.test.ts` (the real xterm).
- T3 (D5–D10), under `apps/desktop/ui/src/`: `features/documents/` (`domain/documentList.test.ts`, `ui/stores/documentsStore.test.ts`,
  `ui/stores/thumbnailsStore.test.ts`, `ui/actions/documentActions.test.ts`, `ui/components/documents.test.tsx`: the tab, the count
  and the pane), `features/sessions/ui/components/SessionPane.test.tsx` (a clicked path), `shared/ui/molecules/image-view.test.tsx`,
  `app/App.test.tsx` (the shortcut, the pane in the real grid, the terminal). Extended: `shared/lib/localLink.test.ts`,
  `shared/ui/organisms/dock-panel.test.tsx` (a badge), `shared/shortcuts/shortcuts.test.tsx`, `features/files/domain/csv.test.ts`,
  `features/workbench/ui/components/rightPanelTabs.test.tsx`, `app/errorKinds.test.ts`, `app/featureEvents.test.ts`,
  `demo/backend/world.test.ts`. After the review: `shared/lib/imageSize.test.ts`, `features/documents/adapters/thumbnail.test.ts`,
  `features/documents/domain/systemDocuments.test.ts` (the same extensions as the backend) and
  `features/terminals/domain/pathLinks.test.ts` (names in any language and with signs, on one row and cut over two).
