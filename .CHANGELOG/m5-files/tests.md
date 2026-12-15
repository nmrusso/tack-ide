# M5a — Tests

## Test Scenarios
| Id | Layer | Given / When / Then | Test file |
| -- | ----- | ------------------- | --------- |
| S1 | domain | `FileRoot` contains itself and what is under it, not siblings sharing a prefix (`/app-old`) | `crates/files/src/domain/model/file_root.rs` |
| S2 | domain | `EntryName` is one component (no `/`, `..`, empty, >255 B); copy names `a copy.txt`, `a copy 2.txt`, `src copy`, `.env copy` | `crates/files/src/domain/model/entry_name.rs` |
| S3 | domain | `FileVersion` hash: same bytes same hash whatever the mtime; different bytes differ | `crates/files/src/domain/model/file_version.rs` |
| S4 | domain | UTF-8 → text; NUL or invalid UTF-8 → binary; > 5 MiB → too large | `crates/files/src/domain/model/file_contents.rs` |
| S5 | domain | Visibility with/without hidden and ignored; tree order folders first, case-insensitive | `crates/files/src/domain/model/directory_entry.rs` |
| S6 | domain | Changed paths deduplicated, `.git` and outside dropped, too many or lost track → root | `crates/files/src/domain/model/changed_paths.rs` |
| S7 | domain | Watch refcount: first acquire starts, last release stops | `crates/files/src/domain/model/watched_roots.rs` |
| S8 | domain | Fuzzy match: in-order chars, exact name wins, name beats folders, shorter wins ties | `crates/files/src/domain/services/fuzzy_file_matcher.rs` |
| S9 | application | ListDirectory: one level, folders first, hidden/ignored filtered unless toggled and flagged; symlinks flagged; root must be an absolute existing folder | `crates/files/tests/application/list_directory.rs` |
| S10 | application | ReadFile: text with version; binary and too-large notices; folder/missing rejected | `crates/files/tests/application/read_file.rs` |
| S11 | application | WriteFile: saves over the version read; changed on disk → `FileChangedSinceRead` and disk untouched; touch is not a conflict; explicit overwrite; never creates | `crates/files/tests/application/write_file.rs` |
| S12 | application | CreateFile/CreateDirectory: created; never replaces; names validated; parent must be a folder | `crates/files/tests/application/create_entries.rs` |
| S13 | application | RenameEntry: in place, folders with content, never replaces, same name no-op, symlink renamed as link | `crates/files/tests/application/rename_entry.rs` |
| S14 | application | MoveEntry: into a folder, up to root, not into itself, own folder no-op, never replaces, target must be a folder | `crates/files/tests/application/move_entry.rs` |
| S15 | application | DuplicateEntry: `copy` names, folders recursively, root refused | `crates/files/tests/application/duplicate_entry.rs` |
| S16 | application | DeleteEntry: to trash; symlink trashed itself, target intact; root refused in every spelling | `crates/files/tests/application/delete_entry.rs` |
| S17 | application | FindFiles: best first with relative paths, hidden/ignored toggles, capped, no match empty | `crates/files/tests/application/find_files.rs` |
| S18 | application | WatchRoot/UnwatchRoot: canonical root returned, refcounted, failed watch retryable, vanished root unwatchable | `crates/files/tests/application/watch_root.rs` |
| S19 | application | RevealInSystem: entry or root shown; outside refused | `crates/files/tests/application/reveal_in_system.rs` |
| S20 | application | Path escapes (`..`, absolute, symlink to outside, prefix sibling) refused for read, write, list, create, rename, move (from and into), duplicate, delete; nothing changes | `crates/files/tests/application/path_safety.rs` |
| S21 | infra | Real listing: `.gitignore` (also without git), parents' rules in subfolders, anchored patterns, `.git/info/exclude`, `.git` hidden not ignored, symlinks typed by target, broken links | `crates/files/tests/infrastructure/real_listing.rs` |
| S22 | infra | Real read/write: version conflict on disk, overwrite, permissions kept, binary, sparse too-large file, write never creates | `crates/files/tests/infrastructure/real_files.rs` |
| S23 | infra | Real create/rename/move/duplicate: never replaces, not into itself, folder copy with symlinks as links | `crates/files/tests/infrastructure/real_operations.rs` |
| S24 | infra | Real escape attempts through `..`, absolute paths and symlinks refused; root reached through a symlink is its real folder | `crates/files/tests/infrastructure/path_escapes.rs` |
| S25 | infra | Delete to the freedesktop trash (isolated `XDG_DATA_HOME` in a child process): files, folders and links trashed with `.trashinfo`, link target intact | `crates/files/tests/infrastructure/trash.rs` |
| S26 | infra | Watcher: external change reported < 1 s; new folders watched; ignored and `.git` folders not reported; unwatch stops reports | `crates/files/tests/infrastructure/watcher.rs` |
| S27 | contract | `bindings.ts` matches the registered commands and `filesChangedEvent` | `apps/desktop/src-tauri/tests/bindings.rs` |
| S28 | UI | Tree: lazy expand, hidden/ignored toggle, icons, context menu and scoped shortcuts (not firing in the terminal; `F2` in the tree does not rename the session), drag & drop move, delete confirm for folders, watcher refresh | `apps/desktop/ui/src/files/components/FileTreePanel.test.tsx`, `apps/desktop/ui/src/files/store/fileTreeStore.test.ts`, `apps/desktop/ui/src/files/components/icons/iconName.test.ts`, `apps/desktop/ui/src/shared/shortcuts/shortcuts.test.ts` |
| S29 | UI | Editor: highlighting, dirty dot, `Ctrl+S`, conflict banner (View diff / Reload / Overwrite), silent reload without local edits, binary/too-large notice, `Esc` back to the terminal only when clean, LSP extension slot, split next to a terminal that stays mounted, confirm before closing unsaved | `apps/desktop/ui/src/files/components/editor/CodeEditor.test.tsx`, `apps/desktop/ui/src/files/store/editorStore.test.ts`, `apps/desktop/ui/src/files/components/EditorSplit.test.tsx`, `apps/desktop/ui/src/App.test.tsx` |
| S30 | UI | Markdown rendered by default (GFM tables, task lists, highlighted code, raw HTML dropped), `Ctrl+Shift+V` toggles source, relative links open in the app, external links never navigate the window, relative images resolved (placeholder) | `apps/desktop/ui/src/files/components/markdown/MarkdownViewer.test.tsx`, `apps/desktop/ui/src/files/store/paths.test.ts` |
| S31 | UI | `Ctrl+Shift+P` file finder: fuzzy results best first with the tree's toggles, arrows + `Enter` open with focus, no results, disabled without a root | `apps/desktop/ui/src/files/components/FileFinderDialog.test.tsx` |
| S32 | gate | `arch-check` green | — |

## Coverage Notes
Infrastructure tests use temporary directories only. The real trash runs in a child test process
whose `XDG_DATA_HOME` is inside its temporary directory, so the user's trash is never touched. The
desktop file manager is never opened by tests (`RevealInSystem` is covered with a fake; the
`dbus-send`/`xdg-open` adapter has no automated test).

UI tests mock `files/api/filesApi` only. jsdom lays nothing out: the tree tests stub `clientHeight`
so the virtualizer renders rows, and editor tests install `shared/testing/codeMirrorDom` (empty
Range geometry). Edits reach CodeMirror as transactions on its view; keys are dispatched on its
content element. Relative Markdown images render as a placeholder carrying the resolved path:
showing them needs Tauri's asset protocol scoped to the opened roots at runtime (Rust), not config.
