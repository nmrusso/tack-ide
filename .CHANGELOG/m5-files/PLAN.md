# M5a — Files: explorer, editor, Markdown viewer

Goal: browse, manage and edit the files of a root folder from the right panel, with fixed icons, a CodeMirror editor that never silently overwrites agent changes, and a rendered Markdown viewer.

Doc refs: TECHNICAL.md §1.1 (R11–R13), §3.5 Files, §5 (Files, editor, Markdown, tree shortcuts).

Scope notes: built as a standalone module whose root is passed in (for now the active project root). Following the session's cwd/worktree and per-session file context come with the integration in M4. Runs in parallel with other tracks: keep composition-root edits minimal; UI strings in a module-local locale file (`src/files/i18n/{en,es}.ts`) registered with one line in the catalog.

## Acceptance
- [x] Given a root, When the Files tab opens, Then the tree lists it lazily, hides `.gitignore`d and hidden entries by default (toggle), with a fixed icon per file type. (Later: dot-files shown and git-ignored entries shown dimmed by default, each toggle remembered per project.)
- [x] Given the tree, When I create, rename, move (drag & drop), duplicate or delete (to trash, confirm for folders), Then the filesystem changes and the tree updates; nothing outside the root can be touched.
- [x] Given a file changed on disk by someone else, Then the tree updates within a second (debounced watcher).
- [x] Given a text file, When I open it, Then it opens in CodeMirror with syntax highlighting (TS/JS, SQL, PHP, Rust, Python, JSON, YAML, Markdown, HTML/CSS, shell); binary or too-large files show a notice instead.
- [x] Given an open file with edits, When I press `Ctrl+S`, Then it saves; if the file changed on disk since I opened it, saving is refused and a banner offers View diff / Reload / Overwrite. Without local edits, an external change reloads silently.
- [x] Given a `.md` file, When I open it, Then it renders (GFM tables, task lists, highlighted code blocks, relative images/links resolved); `Ctrl+Shift+V` toggles the source.
- [x] `Ctrl+Shift+P` finds a file by name within the root.
- [x] Gate green.

## Tasks
- [x] T1 Build the `files` module (backend) — agent: rust-feature-builder
  - Scope: `crates/files`: ports `FileSystem` (list dir lazily honoring .gitignore via `ignore`, read with `FileVersion` hash+mtime, size/binary detection), `FileOperations` (create file/dir, rename, move, duplicate, delete to trash via `trash`), `FileWatcher` (`notify`, debounced `FilesChanged`); path guard (canonical, inside root); use cases from §3.5 Files incl. `WriteFile` with expected version → `FileChangedSinceRead`; `FindFiles` (fuzzy by name, capped); Tauri commands + `files-changed` UI event (watch/unwatch a root).
  - Done when: application tests with fakes; infra tests on temp dirs (gitignore, trash, watcher, version conflict, path escape attempts); gate green.
- [x] T2 Build the Files UI (tree, icons, editor, Markdown) — agent: ui-feature-builder
  - Scope: `src/files/`: virtualized tree (`@tanstack/react-virtual`), `FileIcon` over a bundled Material Icon Theme SVG subset (MIT; include license file), context menu + scoped shortcuts (F2, Del, Ctrl+N, Ctrl+Shift+N, Ctrl+D) active only when the tree has focus, drag & drop move; `CodeEditor` (CodeMirror 6, `@codemirror/language-data`, dirty dot, Ctrl+S scoped to editor, conflict banner); `MarkdownViewer` (`react-markdown` + `remark-gfm` + `rehype-sanitize`, code blocks via `@lezer/highlight`); `Ctrl+Shift+P` file finder; editor opens as a split next to the terminal (terminal stays mounted); `Esc` back to terminal.
  - Depends on: T1
  - Done when: Vitest for tree ops, scoped shortcuts not firing in terminal, save/conflict flows, markdown toggle; gate green.

## Follow-ups (integration)
- Scoped asset protocol at runtime (Rust) for relative Markdown images.
- Tauri opener plugin for external links (Markdown, terminal links).
- Code-split the editor bundle.
