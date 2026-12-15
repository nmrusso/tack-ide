# m17-run-preview — tests

| Scenario | Test file |
|---|---|
| T1 Run configurations detected in a worktree (package scripts, Cargo bins, Makefile, Compose) | `crates/runs/tests/application/configurations.rs`, `crates/runs/tests/infrastructure/real_modules.rs` |
| T1 User configuration saved, overriding a detected one, deleted; kept across restarts; read-only DB refuses | `crates/runs/tests/application/configurations.rs`, `crates/runs/tests/infrastructure/real_modules.rs` |
| T1 Start a run in a session's terminal; one per (configuration, worktree) | `crates/runs/tests/application/runs.rs` |
| T1 Default port when free, else the next free one, never another run's | `crates/runs/tests/application/runs.rs`, `crates/runs/tests/infrastructure/real_modules.rs` |
| T1 URL found in the output | `crates/runs/tests/application/runs.rs`, `crates/runs/tests/infrastructure/real_modules.rs` |
| T1 Stop ends the process group (stopped); an exit reports its code | `crates/runs/tests/application/runs.rs`, `crates/runs/tests/infrastructure/real_modules.rs`, `crates/runs/tests/presentation/event_handlers.rs` |
| T1 Restart keeps the run and its port; stop all; forget an ended run; output replay | `crates/runs/tests/application/runs.rs` |
| T1 Preview opens on a run's URL with its worktree's profile; refuses non-loopback and the app's origin | `crates/runs/tests/application/previews.rs` |
| T1 Previews move, navigate, hide while suspended, close | `crates/runs/tests/application/previews.rs` |
| T1 Picks accepted only while picking, validated, captured natively; region and cancel | `crates/runs/tests/application/previews.rs` |
| T1 Snapshots saved under the data folder; only they are read or sent | `crates/runs/tests/application/previews.rs`, `crates/runs/tests/infrastructure/real_modules.rs` |
| T1 Annotations typed into the session prompt (not submitted); a subagent's go to its parent, named | `crates/runs/tests/application/annotations.rs` |
| T1 Preview capability: picks only, preview webviews, loopback; app permissions scoped to `main` | `apps/desktop/src-tauri/tests/capabilities.rs` |
| T1 Native keys named for the shortcut registry | `apps/desktop/src-tauri/tests/preview_host.rs` |
| T1 Migration creates `run_configurations` | `crates/storage/tests/embedded_migrations.rs` |
| T1 Monorepo workspace packages (pnpm-workspace.yaml, `workspaces`, turbo.json), capped, no node_modules | `crates/runs/src/domain/services/workspace_detector.rs`, `crates/runs/tests/application/configurations.rs`, `crates/runs/tests/infrastructure/real_modules.rs` |
| T1 Run configurations belong to a project (FK, cascade, one per key) | `crates/storage/tests/embedded_migrations.rs` |
| T2 Run menu lists the context's configurations (monorepo packages too) and Edit configurations… opens Project settings → Run | `apps/desktop/ui/src/runs/components/runs.test.tsx` |
| T2 Run starts in the session's worktree, or the selected subagent's with its id; the run pane opens below, the session keeps the keyboard | `apps/desktop/ui/src/runs/components/runs.test.tsx` |
| T2 F5 / Shift+F5 start and stop the context's run; run shortcuts global, terminal-safe, conflict-free | `apps/desktop/ui/src/runs/components/runs.test.tsx` |
| T2 Run pane: its own xterm takes input only while live; status, exit code, port, URL chip; Stop / Restart (re-attached) / Open preview; a forgotten run loses its pane | `apps/desktop/ui/src/runs/components/runs.test.tsx` |
| T2 Sidebar Running: live count, one row per run (owner, URL, uptime/status), Stop / Restart / Forget / Stop all; click focuses the run (owner, terminal, preview) | `apps/desktop/ui/src/runs/components/runs.test.tsx` |
| T2 Session and subagent rows show a running indicator | `apps/desktop/ui/src/runs/components/runs.test.tsx` |
| T2 Preview opens over its slot (CSS px bounds), follows resizes, hides while an overlay is open | `apps/desktop/ui/src/runs/components/runs.test.tsx`, `apps/desktop/ui/src/shared/layout/overlays.test.tsx` |
| T2 Preview follows the context: a subagent with no run offers "Start <config> here"; an ended run closes its page and offers Start again | `apps/desktop/ui/src/runs/components/runs.test.tsx` |
| T2 URL bar and back/forward/reload; navigation state comes back | `apps/desktop/ui/src/runs/components/runs.test.tsx` |
| T2 Element / Capture picks become annotations (thumbnail, selector, size, source, note); Send to session (subagent's to its parent, named) with delivered/queued toast | `apps/desktop/ui/src/runs/components/runs.test.tsx`, `apps/desktop/ui/src/runs/store/previewsStore.test.ts` |
| T2 Esc stops picking; app shortcuts pressed in the page run through the registry | `apps/desktop/ui/src/runs/components/runs.test.tsx` |
| T2 Project settings → Run: list, add (command, folder, env, port, URL pattern), validation, delete | `apps/desktop/ui/src/runs/components/runs.test.tsx`, `apps/desktop/ui/src/runs/components/runConfigurationForm.test.ts` |
| T2 Run context (worktree root, subagent's worktree, pinned), run selection and configurations store | `apps/desktop/ui/src/runs/store/runsStore.test.ts` |
