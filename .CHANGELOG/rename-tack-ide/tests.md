# Rename to Tack IDE — tests

## Test Scenarios
| Id | Layer | Given / When / Then | Test file |
|---|---|---|---|
| S1 | app + UI | Given the app config and i18n, When read, Then productName, window title and `app.name` are "Tack IDE" | (T1); `apps/desktop/ui/src/app/i18n/i18n.test.ts` |
| S2 | app | Given the bundle config and the hook lookup, When resolved, Then the main binary is `tack-ide` and `tack-hook` is found next to it | (T1) |
| S3 | hook + providers | Given a session env, When the hook runs, Then it uses `TACK_HOOK_SOCKET` / the `tack-ide` runtime folder and `TACK_SESSION_ID` | (T1) |
| S4 | app | Given an old data folder only, When the migration runs, Then it is moved whole to the new folder | `apps/desktop/src-tauri/tests/legacy_data.rs` |
| S5 | app | Given the old instance lock held, When the migration runs, Then nothing moves and startup fails with a "close the old app" error | `apps/desktop/src-tauri/tests/legacy_data.rs` (+ `tests/instance_lock.rs`) |
| S6 | app | Given both folders, When the migration runs, Then nothing moves and the new one is used | `apps/desktop/src-tauri/tests/legacy_data.rs` |
| S7 | app | Given a move that fails, When the migration runs, Then the old folder is intact and the error is reported | `apps/desktop/src-tauri/tests/legacy_data.rs` |
| S8 | UI | Given `ai-sessions-ide.*` keys in storage, When the app starts, Then they are copied to `tack-ide.*` without overwriting existing keys and the old keys are removed | `apps/desktop/ui/src/shared/adapters/legacyPreferences.test.ts` |
| S9 | app | Given old-identifier webview folders and none for the new one, When the migration runs, Then they are moved | `apps/desktop/src-tauri/tests/legacy_data.rs` |
| S10 | repo | Given the repo, When grepped for the old names, Then only migration code/tests/docs and `.CHANGELOG/` hit | `crates/arch-tests/tests/no_old_names.rs` |

## Coverage Notes
- Migration tests use temp folders and injected base dirs; they never touch the real `~/.local/share`.
- S10 may be enforced by an arch-test with an allow-list of paths.
