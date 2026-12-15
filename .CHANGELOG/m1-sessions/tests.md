# M1 — Tests

## Test Scenarios
| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| S1 | infra | Providers on a temp PATH: found with version, missing, `--version` hangs → timeout | — |
| S2 | domain | LaunchPlan builds `claude --session-id <uuid> [--name <n>]` and `codex` | — |
| S3 | application | OpenProject: dir ok, non-dir rejected, same root twice returns the same project | — |
| S4 | application | CreateSession → Starting → Running; TerminalExited → Exited(code); closed session immutable | — |
| S5 | domain | SessionName: trimmed, 1–60 chars | — |
| S6 | integration | Session with a fake provider binary runs in the project root with the planned args | — |
| S7 | UI | Welcome → Open folder → project in sidebar; `Ctrl+Shift+O` opens another | — |
| S8 | UI | New-session dialog: unavailable providers disabled; created tab focused | — |
| S9 | UI | Rename inline via double-click/F2 with validation | — |
| S10 | UI | `Alt+N`, `Ctrl+Tab`, click → switch + focus; `Ctrl+Shift+W` → close + dispose | — |
| S11 | UI | Exited session shows code and Restart works | — |
| S12 | gate | `arch-check` green | — |
| S13 | UI | Layout: no tab bar; left sidebar = file tree slot over the sessions list (resizable), grouped by project; right panel Changes \| Agents \| Artifacts | `src/App.test.tsx`, `sessions/components/workspace.test.tsx` |
| S14 | UI | Sidebar click shows the session in the focused pane and focuses its terminal; the replaced one is parked (same xterm, WebGL released) | `sessions/components/workspace.test.tsx` |
| S15 | UI | Drop a session on a pane edge splits (left/right/top/bottom), in the middle replaces; another project's session is refused; zone from pointer position | `sessions/components/workspace.test.tsx` |
| S16 | UI | A session never shows in two panes: showing/dropping it again focuses its pane | `sessions/components/workspace.test.tsx` |
| S17 | UI | Closing a pane (button or `Ctrl+Shift+X`) never closes the session; a closed session's pane goes or shows the session taking over | `sessions/components/workspace.test.tsx` |
| S18 | UI | xterm identity across moves and swaps: re-parented, opened once, never disposed; only shown terminals hold WebGL | `sessions/components/workspace.test.tsx`, `terminals/components/terminalPool.test.ts`, `xtermFactory.test.ts` |
| S19 | UI | Pane shortcuts: split right/down, focus by direction, close pane, `Alt+N`/`Ctrl+Shift+T` into the focused pane, also from inside the terminal | `sessions/components/workspace.test.tsx` |
| S20 | UI | Shortcut overrides: an override changes dispatch, terminal passthrough and every hint; an empty override unbinds | `shared/shortcuts/shortcuts.test.tsx`, `dispatcher.test.ts`, `sessions/components/workspace.test.tsx` |
| S21 | UI | Layout saved per project and restored after a reload; gone sessions leave empty panes; unreadable storage ignored; closing a project keeps it | `sessions/components/workspace.test.tsx` |
| S22 | UI | Rename inline from the pane header (double-click, `F2`) or the sidebar; drag to reorder within a project only; pane resize refits and resizes the PTY (debounced) | `sessions/components/workspace.test.tsx`, `sessions/components/sessions.test.tsx` |

## Coverage Notes
Real `claude`/`codex` are never launched by tests; fake scripts stand in for them.
Pane drag and drop is exercised through the pane-grid API (`dropSession`, `swapPanes`, `closePane`), not
real pointer drags over dockview; jsdom does not lay out, so focus-by-direction stubs the pane boxes.
Sidebar drags stub `document.elementFromPoint`.
