# M5a — Files

## Context
Agents change files all the time; the user needs to see the folder they work in, fix things by
hand and read the Markdown documents they produce, without leaving the app or losing an agent's
edit. M5a builds the Files module standalone, rooted at a folder the UI passes in (for now the
active project's root); following the session's cwd/worktree comes with M4.

## Behavior
- The Files tab lists the root lazily, one folder at a time, folders first, with a fixed icon per
  file type. Hidden entries and entries matched by `.gitignore` (and `.ignore`,
  `.git/info/exclude`) are hidden by default; a toggle shows them.
- From the tree the user creates files and folders, renames, moves (drag & drop), duplicates
  (`name copy`, `name copy 2`…) and deletes. Delete goes to the system trash, with confirmation for
  folders. Nothing ever replaces an existing entry.
- Nothing outside the root can be read, written, listed or changed: not through `..`, an absolute
  path or a symlink. A symlink inside the root can be renamed, moved or trashed as a link; its
  target is never touched. The root itself cannot be renamed, moved or deleted.
- Changes made by anyone else (agents, git, other editors) reach the tree within a second.
- Text files open in the editor with syntax highlighting; binary files and files over 5 MiB show
  a notice instead.
- `Ctrl+S` saves. If the file changed on disk since it was opened, the save is refused and a
  banner offers View diff / Reload / Overwrite; without local edits an external change reloads
  silently.
- `.md` files open rendered (GFM tables, task lists, highlighted code, relative images and links);
  `Ctrl+Shift+V` toggles the source.
- `Ctrl+Shift+P` finds a file by name under the root (fuzzy, best first).
- "Show in file manager" opens the desktop file manager on an entry.

## Acceptance Criteria
See PLAN.md › Acceptance (same lines).

## Key Decisions
- The root travels with every command; the backend keeps no "current root". `watch_root` returns
  the canonical root that `filesChangedEvent` carries.
- Path safety lives in one application service (`PathGuard`): the filesystem resolves the path
  (`..`, symlinks) and the result must be under the root's canonical path. Content operations
  follow symlinks; operations on an entry resolve its parent and act on the entry itself.
- Saving compares content hashes, not modification times: a `touch` is not a conflict. Overwrite
  is an explicit flag, never the absence of a version.
- The watcher installs one non-recursive inotify watch per folder the ignore rules do not match
  (`node_modules`, `target` and `.git` are never watched) and adds folders as they appear; events
  are debounced (150 ms quiet, 750 ms max) into one `FilesChanged` per burst.
- Delete uses the `trash` crate (freedesktop trash); nothing in the module deletes for good.
- New crates: `ignore` (listing and search honoring `.gitignore`), `notify` (watcher), `trash`
  (delete to trash), all named in TECHNICAL.md §2/§3.5.
