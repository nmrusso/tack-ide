# Feedback from the first outside user

Goal: the whole UI can be made bigger and light, the file tree can show only what changed, both side panels can
disappear completely, starting a session asks less, a session nobody wrote to comes back after a restart, and the AppImage no longer
breaks the programs run in its sessions.
Doc refs: TECHNICAL.md §3.5 (Files, Changes, Preview, Provider, Settings), §4.2, §5 (Layout, shortcuts)

## Acceptance
- [x] S1 Given Settings → Appearance, When the user picks an interface size (80–200 %), Then the whole window (panels, menus, dialogs, editor, terminals) scales at once, without a restart.
- [x] S2 Given a chosen interface size, When the app starts again or the diff is popped out into its window, Then it has that size.
- [x] S3 Given an interface size other than 100 %, When a run's preview is open, Then the page sits exactly over its slot, also after a resize.
- [x] S4 Given an interface size other than 100 %, When a terminal is on screen, Then its text is sharp, and its columns and rows fit the pane.
- [x] S5 Given the command palette, When the user runs Zoom in, Zoom out or Reset zoom, Then the size changes one step or goes back to 100 %; on macOS `⌘+`, `⌘-` and `⌘0` do the same.
- [x] S6 Given the file tree, When the user presses the "Only changes" button, Then it lists only the new, modified and conflicted files of the worktree with the folders that lead to them, all expanded, in their git colors.
- [x] S7 Given the tree showing only changes, When the user clicks a file, Then the normal file opens in the editor, not its diff.
- [x] S8 Given the tree showing only changes, When a file changes, is reverted or committed, or the context moves to another worktree, Then the list follows on its own; with nothing changed it says so.
- [x] S9 Given the tree showing only changes, When the user presses the button again, Then the full tree is back with the folders that were expanded before.
- [x] S10 Given a side panel, When its border is dragged well below its minimum width, Then the panel disappears completely, with no rail; dragged back in the same gesture, it returns.
- [x] S11 Given a hidden side panel, When the pointer reaches that edge of the window, Then a handle shows there; a click brings the panel back at its last width and a drag brings it back at the width dragged to.
- [x] S12 Given a hidden side panel, When the user uses the keyboard, Then its shortcut, its status bar button and `Enter` on the edge handle bring it back.
- [x] S13 Given a Claude session with no message ever sent, When the app restarts and restores it, Then it opens as an empty session with the same name, folder and options, with no "No conversation found" error.
- [x] S14 Given a Claude session with a conversation, or one whose conversation files cannot be looked up, When it is restored, Then it is resumed as today.
- [x] S15 Given the app running as an AppImage, When a session, terminal, run or language server starts, Then it gets none of the AppImage's variables or folders (`python3` and `git fetch` work) and keeps the user's own values.
- [x] S16 Given no interface size chosen (Automatic, the default), When the app starts or its window moves to another monitor, Then the size follows that monitor's usable resolution: 100 % on a laptop, bigger on a large monitor the system does not scale; a size the user picks always wins.
- [x] S17 Given New session opened from a project, When the dialog shows, Then it has no project field and its title names the project; opened from anywhere else, it asks for the project.
- [x] S18 Given the New session dialog, When it shows, Then it has no name field; the session gets its default name ("Claude 1") and is renamed later from its row or pane.
- [x] S19 Given Settings → Appearance, When the user picks a theme (Dark, the default; Light; System), Then the whole app changes at once: panels, dialogs, pane grid, editor, diff, Markdown, code blocks and the terminals already open; System follows the OS while the app runs.
- [x] S20 Given a chosen theme, When the app starts again or the diff is popped out, Then it opens in that theme, with no flash of the other one.
- [x] S21 Given the light theme, When any text or status color shows, Then it reads well (AA, 4.5:1 for text), the terminal's 16 colors included; terminal colors the user set win in both themes.
- [x] S22 Given terminal colors where the user set only the background, or only the text, When that leaves the other one unreadable in the theme shown, Then the color the user did not set is taken from the theme that reads on it; the ones they set never change.
- [x] S23 Given a subagent that ended without a `SubagentStop`, When its `Agent` call answers that it completed, or its `.meta.json` says it finished, Then it shows as done, with the time it really ended, and never as silent.
- [x] S24 Given a stalled or silent subagent, When the user clears it, Then it leaves the lists and the alerts; if it works again it is listed again.

## Tasks
- [x] T1 Restore a Claude session that has no conversation — agent: rust-feature-builder
  - Scope: crates/providers (new port next to `ProviderSessionLocator`, its filesystem adapter, `PlanLaunchHandler`, wiring), composition root. S13, S14
  - Contract: the port answers exists / missing / unknown for a Claude session id. It looks for `<id>.jsonl` in every folder under `$CLAUDE_CONFIG_DIR/projects` (default `~/.claude/projects`), from the login environment. Resume + missing → plan a new session with the **same id** (`--session-id`). No `projects` folder in an existing config folder counts as missing. Unknown (config folder absent, or anything unreadable) → resume. Codex is untouched.
  - Depends on: — (parallel with T2, T3, T4)
  - Done when: S13, S14 tests; §3.5 Provider and §4.2 updated; gate green
- [x] T2 Keep the AppImage's environment out of what the app starts — agent: rust-feature-builder
  - Scope: apps/desktop/src-tauri/src/launcher_traces.rs and its tests; every other place that starts a program with the app's own environment. S15
  - Contract: with `APPDIR` set, folders under it leave every list variable (`PATH`, `LD_LIBRARY_PATH`, `XDG_DATA_DIRS`, `PYTHONPATH`, `PERLLIB`, `GST_*`, `QT_PLUGIN_PATH`…), a variable that only points into it is removed, and so are `APPDIR`, `APPIMAGE`, `ARGV0`, `OWD`. The app's own process keeps them (updater and relaunch read `APPIMAGE`).
  - Depends on: — (parallel with T1, T3, T4)
  - Done when: S15 tests; gate green; checked in a built AppImage
- [x] T3 Interface size — agent: ui-feature-builder
  - Scope: ui features layout (`appearanceStore`), settings (Appearance page), runs (`previewHost`), terminals (`xtermFactory`), the diff window; shared/adapters (webview zoom); shortcut registry; `core:webview:allow-set-webview-zoom` in `capabilities/default.json` and `diff-window.json`. S1–S5, S16
  - Contract: the webview's native zoom (`setZoom`), saved with the Appearance preferences as `auto` or a percentage. Automatic reads the monitor's logical height (physical / scale factor, so a scaled HiDPI screen counts once): below 1400 → 100 %, from 1400 → 125 %, from 2000 → 150 %. Preview bounds go to the backend multiplied by it (the native view is placed in window pixels). No default key on Linux and Windows: `Ctrl+Shift+-` is a control character of the shell.
  - Depends on: — (parallel with T1, T2, T4)
  - Done when: S1–S5, S16 tests; §3.5 Settings and Preview, §5 updated; gate green; S3 and S4 checked in the real app at 80, 150 and 200 %
- [x] T4 Only changes in the file tree — agent: ui-feature-builder
  - Scope: ui feature files (`FileTreeToolbar`, `FileTree`, `domain/fileTree`, `visibilityStorage`), workbench where it passes the status. S6–S9
  - Contract: rows are built from the worktree status the tree's colors already read (`GitDecorations.files`), not from folder listings, so no folder has to be loaded. Kept per project like the hidden and ignored toggles, which do not apply meanwhile. A status cut at 5000 entries says so.
  - Depends on: — (parallel with T1, T2, T3)
  - Done when: S6–S9 tests; §3.5 Files updated; gate green
- [x] T5 Side panels that disappear completely — agent: ui-feature-builder
  - Scope: ui feature layout (`panelLayout`, `AppShell`, `PanelRail` replaced by the edge handle), shared/ui/templates (`app-shell`, `panel-resize-handle`), runs (`PreviewSlot`). S10–S12
  - Contract: a hidden panel takes 0 px. The splitter stays mounted while it is dragged across the threshold (half the minimum width). A native preview leaves the edge handle's strip free: it is drawn over the page and would swallow the pointer.
  - Depends on: T3 (both touch the layout stores and the preview's geometry)
  - Done when: S10–S12 tests; §5 Layout updated; gate green
- [x] T6 New session asks less — agent: ui-feature-builder
  - Scope: ui feature sessions (`NewSessionForm`, `useNewSessionForm`, `NewSessionDialog`, `sessionsUiStore`, i18n). S17, S18
  - Contract: the form always sends `name: null`. The suggested name stays only as the source of the worktree name's template; the worktree name field stays for projects that create one. First focus: the chosen provider. A refusal about the name can no longer come from this dialog.
  - Depends on: — (parallel with T1–T4)
  - Done when: S17, S18 tests; §3.5 Session (Default name) updated; gate green
- [x] T8 Light theme — agent: ui-feature-builder
  - Scope: ui features layout (`appearanceStore`), settings (Appearance page), terminals (`terminalAppearance`, `xtermFactory`), changes (`diffEditorFactory`), workbench (`ProjectPaneGrid`), shared/lib/codemirror, markdown.css, index.css, index.html, the diff window. S19–S21
  - Contract: the theme is the `dark` class on `<html>` (the light tokens already exist in `index.css`), saved with the Appearance preferences. Every color fixed for dark (CodeMirror themes with `dark: true`, the one-dark highlight, dockview's `color-scheme`, xterm's `APP_THEME`) gets its light counterpart and switches live, without remounting terminals or editors.
  - Depends on: T3 (same store, settings page and terminal factory); parallel with T5
  - Done when: S19–S21 tests; §3.5 Settings and §5 updated; gate green; every panel and dialog looked at in light in the real app
- [x] T7 Review of the whole diff, full gate — agent: arch-reviewer
  - Depends on: T1–T6, T8
- [x] T9 Readable terminal when only one color was set — agent: ui-feature-builder
  - Scope: ui feature terminals (`terminalAppearance`), the terminal settings preview. S22
  - Depends on: T8
  - Done when: S22 tests; gate green
- [x] T10 End of a subagent without its stop hook, clearing a stalled one — agent: rust-feature-builder
  - Scope: crates `agents`, `providers` (the `Agent` call's answer). S23, the backend of S24
  - Depends on: — (parallel with T11)
  - Done when: S23, S24 tests; TECHNICAL.md §3.5 Agents; gate green
- [x] T11 Clear button on stalled and silent subagents — agent: ui-feature-builder
  - Scope: ui feature agents (sidebar rows, Subagents tab, session menu). The UI of S24
  - Depends on: — (`DismissAgent` keeps its contract)
  - Done when: S24 tests; en + es; gate green
