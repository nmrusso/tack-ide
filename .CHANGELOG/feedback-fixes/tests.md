# Tests

## Test Scenarios
- S1 (UI) picking a size saves it and applies the zoom; an invalid saved size reads as 100 %
- S2 (UI) startup and the diff window apply the saved size; a change reaches the open diff window
- S3 (UI) preview bounds are the slot's rect times the size, and are sent again when the size changes
- S4 (UI) a size change refits the terminals and redraws them at the new density; by hand: sharp at 80, 150 and 200 %
- S5 (UI) palette actions step, stop at the limits and reset; the Mac keys are bound, Linux and Windows have none
- S6 (UI domain) rows from a status: folders in between, order, root below the worktree's root, deleted files left out
- S6 (UI) the button filters the tree and says its state (`aria-pressed`)
- S7 (UI) a click opens the file through `onOpenFile`
- S8 (UI) a new status changes the rows; an empty one shows the message; another root shows its own changes
- S9 (UI) leaving the filter gives back the expanded folders
- S10 (UI domain) the collapse threshold; (UI) a drag past it hides the panel at 0 px, and back shows it again
- S11 (UI) the edge handle: click gives the last width, drag the dragged one; a preview leaves its strip free
- S12 (UI) shortcut, status bar button and `Enter` on the handle; focus returns to the terminal on hiding
- S13 (Rust application) resume of a missing conversation plans `--session-id` with the same id, name, options and hook — `crates/providers/tests/application/plan_launch.rs`; the rule itself: `crates/providers/src/domain/types/launch_mode.rs`; with a real PTY, `crates/sessions/tests/infrastructure/activity_status.rs`
- S13 (Rust domain) a new id (`/clear`, restart) has no conversation seen — `crates/sessions/src/domain/model/session/tests.rs`
- S13 (Rust infrastructure) a projects folder without the file is missing, and so is a Claude folder with no projects folder; the file in any project's folder exists — `crates/providers/tests/infrastructure/claude_conversation_locator.rs`
- S14 (Rust application, infrastructure) exists and unknown plan `--resume`; an absent Claude folder or an unreadable one is unknown, and so is a project or conversation linked to something gone; Codex never asks — the same three files in `crates/providers`
- S14 (Rust domain, application) a turn started or a resumed conversation, of the session's own id, is seen, and a seen one is resumed without asking — `crates/sessions/src/domain/model/session/tests.rs`, `crates/sessions/tests/application/restore_sessions.rs`, `crates/providers/tests/application/plan_launch.rs`
- S14 (Rust infrastructure) a wrapper's conversation, not in `~/.claude`, is resumed after a restart — `crates/sessions/tests/infrastructure/activity_status.rs`; what was seen survives a restart, parking and saving for later, and an older row or set entry has none — `sqlite_sessions.rs`, `sqlite_session_sets.rs` there; the migration — `crates/storage/tests/embedded_migrations.rs`
- S15 (Rust root) AppImage variables and folders go, the user's stay, nothing changes without `APPDIR`
  - `crates/process/tests/app_image.rs` (the rule, and real children that inherit an AppImage's environment)
  - `apps/desktop/src-tauri/tests/app/launcher_traces.rs`, `deferred_environment.rs` (the cache of an older version), `relaunch.rs`
  - `apps/desktop/src-tauri/tests/app/open_web_page.rs`, `capabilities.rs`; `apps/desktop/ui/src/shared/adapters/opener.test.ts` (links in the browser)
- S15 by hand: `python3 -c 1` and `git fetch` in a session of a built AppImage
- S16 (UI domain) size from the monitor's logical height, at each threshold and with a scale factor; (UI) follows a monitor change, a chosen size does not
- S17 (UI) from a project: no field, the project in the title, the session created there; from elsewhere: the field, the active project chosen; the project it opened for gone: the field, and the refusal still shown — `sessions/ui/components/sessions.test.tsx`, `sessionLaunch.test.tsx`, `sessions/ui/hooks/useNewSessionForm.test.ts`, `app/integration.test.tsx`
- S18 (UI) no name field, `name: null` sent; the worktree name still follows the template — `sessions/ui/components/sessions.test.tsx`, `NewSessionDialog.worktree.test.tsx`, `sessions/ui/hooks/useNewSessionForm.test.ts`
- S18 (UI) the keyboard opens on the chosen provider and Enter creates; providers still detecting, detected again, or none available — `sessions/ui/components/sessions.test.tsx`
- S19 (UI) picking a theme sets the class; System follows `prefers-color-scheme` live; open terminals, editors and diffs restyle without a remount
- S20 (UI) startup and the diff window apply the saved theme before the first paint
- S21 (UI) contrast of the light tokens and the light ANSI palette (computed); the user's terminal colors win in both themes
- S22 (UI domain) a dark or light background alone, a text color alone, both set, none set, in both themes; the 16 colors follow the background
- S23 (Rust domain, application) the `Agent` call completed, or only launched it in the background; the `.meta.json` says finished; resumed after that
- S24 (Rust domain) a stalled and a silent one cleared, a working or waiting one refused, listed again when it works; (UI) the button in the sidebar and the tab

## Coverage Notes
- macOS is not tested by hand (no machine): zoom and the edge handle there rely on the automated tests and a tryout.
- Test file paths are added by each task.

## Test Files
- T4 (S6–S9), under `apps/desktop/ui/src/features/`: `files/domain/changedRows.test.ts` (S6),
  `files/ui/components/FileTreePanel.test.tsx` (S6–S9, "only changes"), `files/ui/stores/fileTreeStore.test.ts` (S9),
  `files/adapters/visibilityStorage.test.ts` (S6, kept per project), `changes/domain/fileStatusDecorations.test.ts` (S6, S8)
- T3 (S1–S5, S16), under `apps/desktop/ui/src/`: `features/layout/domain/interfaceSize.test.ts` (S1, S5, S16),
  `features/layout/ui/actions/interfaceSize.test.tsx` (S1, S2, S5, S16), `features/layout/ui/stores/persistedShape.test.ts`
  (S1), `features/settings/ui/components/SettingsDialog.test.tsx` (S1), `app/main.test.tsx` (S2), `app/App.test.tsx`
  (S5, palette), `shared/adapters/windowMonitor.test.ts` (S16), `shared/adapters/webviewZoom.test.ts` (S4, density),
  `features/workbench/ui/components/workspace.test.tsx` (S4, refit on a pane's new size),
  `features/runs/domain/previewLayout.test.ts` and `features/runs/ui/components/runs.test.tsx` (S3),
  `shared/shortcuts/shortcuts.test.tsx` (S5, the `+` key). `apps/desktop/src-tauri/tests/app/capabilities.rs` (S1, S2: the permission).
- T3 by hand, Linux (WebKitGTK 2.52, the debug app on a virtual display with two monitors): S3 and S4 at 80, 150 and 200 %.
- T5 (S10–S12), under `apps/desktop/ui/src/`: `features/layout/domain/panelLayout.test.ts` (S10, S11: threshold, last
  width, strips), `features/layout/ui/components/AppShell.test.tsx` (S10–S12), `shared/ui/templates/app-shell.test.tsx` and
  `shared/ui/atoms/resize-handle.test.tsx` (S10, S11: one splitter in both states, click or drag),
  `features/runs/domain/previewLayout.test.ts` and `features/runs/ui/components/runs.test.tsx` (S11: the preview leaves the strip free)
- T8 (S19–S21), under `apps/desktop/ui/src/`: `features/layout/domain/theme.test.ts` (S19), `features/layout/ui/actions/theme.test.ts`
  (S19, S20: the class, System live, the first-paint script), `features/layout/ui/stores/persistedShape.test.ts` (S19),
  `features/settings/ui/components/SettingsDialog.test.tsx` (S19), `app/main.test.tsx` (S20), `app/appStyles.test.ts` (S19, S21: tokens),
  `shared/lib/codemirror/colorScheme.test.ts` (S19, open editors), `features/changes/adapters/diffEditorFactory.test.ts` (S19, open diffs),
  `features/terminals/adapters/xtermFactory.test.ts` (S19, open terminals), `features/terminals/domain/terminalAppearance.test.ts` (S21).
  `apps/desktop/src-tauri/tests/app/window_theme.rs` (S20: the window's background).
- T8 by hand, Linux (WebKitGTK, the debug app on a virtual display): S19 on an open session, editor, diff and popped-out diff; S20 at
  startup with each theme and the system in the other one, sampling the window's pixels; S21 on every panel and dialog a synthetic
  project reaches.
- T10 (S23, S24), under `crates/agents/`: `src/domain/model/session_agents/tests.rs` (S23, S24: every rule),
  `tests/application/unreported_ends.rs` (S23: the `Agent` call's answer, the record on the disk, a late stop, resumed after),
  `tests/application/dismiss_agents.rs` (S24), `tests/infrastructure/transcript_reader.rs` (S23, `finished` in the `.meta.json`).
  `crates/providers/tests/infrastructure/claude_hook_contract.rs` and `crates/providers/src/domain/types/claude_agent_answer.rs`
  (S23: the answer's shapes)
- T9 (S22), under `apps/desktop/ui/src/`: `features/terminals/domain/terminalAppearance.test.ts`,
  `features/terminals/adapters/xtermFactory.test.ts` (an open terminal), `features/settings/ui/components/SettingsDialog.test.tsx` (the preview).
- T11 (S24, UI), under `apps/desktop/ui/`: `src/features/agents/domain/agentRuns.test.ts` (which ones can be cleared),
  `src/features/agents/ui/stores/agentsStore.test.ts` (cleared, refused, back when it works),
  `src/features/agents/ui/components/SubagentsPanel.test.tsx` (the tab's rows and live view),
  `src/features/workbench/ui/components/sidebar/SessionSidebar.test.tsx` (sidebar, counter, alert, selection),
  `demo/backend/world.test.ts` (the demo's rule).
