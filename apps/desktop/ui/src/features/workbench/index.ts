/**
 * The workbench feature (TECHNICAL.md §5, Layout): what fills the window — the sidebar (sessions by
 * project, their subagents, dragging a session), each open project's pane grid, the pane headers, the
 * pane shortcuts and the drop zones of a dragged session, the status bar's session summary, the
 * command palette and the shortcut sheet, the right panel's tabs and Project settings. It computes
 * the work context (TECHNICAL.md §3.5 Context) and passes it down: panels get it as a prop, the rest
 * reads it through the projects port it provides. It knows the kinds of pane other features
 * registered (`@/layout`), answers the layout ports while mounted, and is a sink: only the
 * composition root imports it.
 *
 * - `SessionWorkspace`: the center of the window (mounted while a project is open).
 * - `SessionSidebar`: the left sidebar (the work context's files, the sessions by project with their
 *   subagents); `slots` (`SessionSidebarSlots`) is what the composition root adds to it.
 * - `RIGHT_PANEL_TABS`: Changes, PRs, Subagents, Artifacts, Documents and Skills, each following the work context.
 * - `ProjectSettingsDialog`: Project settings; `pages` (`ProjectSettingsPages`) are its Artifacts and
 *   Run pages, which the composition root passes.
 * - `ActiveSessionStatus`: the status bar's part about the active session.
 * - `CommandPalette` (`Ctrl+Shift+K`) and `ShortcutSheet` (`F1`).
 * - What it puts in other features' slots, for the composition root to register: `CHANGES_SLOTS`
 *   (the reviews' diff and review bar in the diff pane and its window) and `EDITOR_SLOTS` (the code
 *   assistant, the changes' gutter and the conflict diff in the code editor).
 * - `registerSavedPaneLayouts()` (once, at startup): the layout ports read and save each project's
 *   saved arrangement while no grid is up.
 * - The work context for the root: `activeContext()` (now), `useActiveRoot()` (its folder, live) and
 *   `followWorkContext()` (mount once: the panels follow the active session's moves).
 */
export { ActiveSessionStatus } from "./ui/components/ActiveSessionStatus";
export { CHANGES_SLOTS } from "./ui/components/changesSlots";
export { CommandPalette } from "./ui/components/palette/CommandPalette";
export { EDITOR_SLOTS } from "./ui/components/editorSlots";
export { ProjectSettingsDialog } from "./ui/components/ProjectSettingsDialog";
export type { ProjectSettingsPageProps, ProjectSettingsPages } from "./ui/components/projectSettingsPages";
export { RIGHT_PANEL_TABS } from "./ui/components/rightPanelTabs";
export { SessionWorkspace } from "./ui/components/SessionWorkspace";
export { ShortcutSheet } from "./ui/components/ShortcutSheet";
export { SessionSidebar } from "./ui/components/sidebar/SessionSidebar";
export type { SessionRowMarkProps, SessionSidebarSlots } from "./ui/components/sidebar/sidebarSlots";
export { activeContext, useActiveRoot } from "./ui/stores/activeContext";
export { followWorkContext } from "./ui/actions/workContextFollowers";
export { registerSavedPaneLayouts } from "./ui/actions/paneGrid";
