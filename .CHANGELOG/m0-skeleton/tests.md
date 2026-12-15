# M0 — Tests

## Test Scenarios
| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| S1 | e2e (manual) | Given the repo, when `tauri dev` runs, then one tab with `$SHELL` opens | manual — pending |
| S2 | UI | Given a terminal tab, when it is activated or clicked, then the xterm instance has focus | `apps/desktop/ui/src/terminals/components/TerminalArea.test.tsx` |
| S3 | UI + infra | Given a resize, then `resizeTerminal` is sent only on change and retried on failure; the PTY reports the new size | `TerminalArea.test.tsx`; `crates/terminals/tests/infrastructure/real_pty.rs` |
| S4 | infra + root | Given running shells (and background jobs, also of shells that already exited), when the app exits or gets SIGTERM/SIGINT/SIGHUP, then no process is left | `apps/desktop/src-tauri/tests/shutdown.rs`, `tests/signals.rs`; `real_pty.rs` |
| S5 | arch | Given a fixture that breaks a rule (one per rule), then arch-tests fail naming the rule and file | `crates/arch-tests/tests/fixtures.rs` |
| S6 | gate | Given the repo, `arch-check` is green | `crates/arch-tests/tests/real_tree.rs` + gate |
| S7 | infra | Many small writes reach the PTY in order | `real_pty.rs` (`many_small_writes_reach_the_pty_in_order`); `TerminalArea.test.tsx` (write queue) |
| S8 | UI | Global shortcuts reach the app; plain `Ctrl+<key>` and `Esc` stay in the terminal; no global shortcut is a plain `Ctrl+<key>` | `src/shared/shortcuts/shortcuts.test.ts`, `TerminalArea.test.tsx` |

## Coverage Notes
S1 is manual until there is an e2e harness (tauri-driver + Xvfb are not installed). Tauri's own step from
`AppHandle::exit` to `RunEvent::Exit` is not covered by the mock runtime.
