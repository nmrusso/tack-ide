/**
 * Public API of the sessions module, for other modules.
 *
 * - `activateSession(id)`: shows a session with its terminal focused; its project becomes the active
 *   one and a worktree picked under another session is dropped (TECHNICAL.md §3.5 Context).
 * - `focusActiveSession()`: gives the keyboard back to the active session's terminal.
 * - `useSidebarOrder()`: the open sessions as the sidebar lists them (by project, then tab order).
 * - `sessionsOfProject(projectId)`: a project's open sessions, in that order.
 * - `showRestoredSessions(restored)`: once the startup restore finishes, the open projects are read
 *   again and the first restored session takes the keyboard.
 * - `sessionErrorText(t, kind)`: why a session action was refused, in the UI language.
 * - `firstSessionOf(projectId)`: the session a project shows first.
 * - `findSession(id)`: the open session with that id, if any.
 * - `sendToSession(id, text)`: types text into a session's prompt (never submitted) and focuses its
 *   terminal; a refusal shows as a toast. `inputBlocker(target)` (with `InputTarget`, `InputBlocker`):
 *   why a session cannot take text now.
 * - `activeSessionPort`: the active session as session-status reads it (the composition root passes it).
 * - Where sessions work: `useSessionLocationStore`, `sessionLocationOf(session, location)`,
 *   `sessionWorktreeOf(session, location)` (the worktree it works in: its pull request's, kept while it is
 *   back in the main checkout) and `onSessionMoved(listener)` (a session's main agent moved; the
 *   workbench's panels follow).
 * - For the workbench (the pane grid and its headers, the sidebar, the palette and the status bar):
 *   - the sessions stores (`useSessionsStore`, `sidebarOrder`, `useSessionsUiStore`,
 *     `useSessionDragStore`);
 *   - a session's pane (`SessionPane`), its header's and its row's parts (`DangerousFlag`,
 *     `SessionRenameInput`, `useSessionLabel`, `sessionLabel`, `sessionStatusText`,
 *     `readableNameStyle`);
 *   - what a click, a menu or a drag does (`showProject`, `closeSession`, `restartSession`,
 *     `reorderSessions`, `focusAfterMenu`, `openNewSessionDialog()`) and a project's session actions
 *     (`NewSessionInProjectButton`, `ProjectSessionMenuItems`).
 * - For session sets: `restoreSession(id)`, `startSessionFresh(id)`, `handleSessionChange(change)`,
 *   `validateSessionName(name)` and `toSessionErrorKind(error)` (with `SessionErrorKind`).
 * - For the composition root: `useSessions()` (its wiring, mount once), `NewSessionDialog` and
 *   `RestoreSessionsDialog`.
 */
export {
  activateSession,
  firstSessionOf,
  focusActiveSession,
  sessionsOfProject,
  showProject,
} from "./ui/actions/workContextActions";
export {
  closeSession,
  focusAfterMenu,
  handleSessionChange,
  openNewSessionDialog,
  reorderSessions,
  restartSession,
  restoreSession,
  showRestoredSessions,
  startSessionFresh,
  toSessionErrorKind,
} from "./ui/actions/sessionActions";
export { validateSessionName } from "./domain/sessionName";
export type { SessionErrorKind, SessionView } from "./domain/types";
export { sessionErrorText, sessionLabel, sessionStatusText } from "./ui/i18n/sessionText";
export { useSessionLabel } from "./ui/hooks/useSessionLabel";
export { readableNameStyle } from "./ui/components/readableNameStyle";
export { useSidebarOrder } from "./ui/hooks/useSidebarOrder";
export { sendToSession } from "./ui/actions/sendToSession";
export { inputBlocker, type InputBlocker, type InputTarget } from "./domain/input";
export { activeSessionPort } from "./ui/actions/activeSessionPort";
export { DangerousFlag } from "./ui/components/DangerousFlag";
export { NewSessionInProjectButton, ProjectSessionMenuItems } from "./ui/components/ProjectSessionActions";
export { SessionPane } from "./ui/components/SessionPane";
export { SessionRenameInput } from "./ui/components/SessionRenameInput";
export { useSessionDragStore, type SessionDropTarget } from "./ui/stores/sessionDragStore";
export { useSessionLocationStore } from "./ui/stores/sessionLocationStore";
export { sessionLocationOf, sessionWorktreeOf, type LocatedSession } from "./domain/sessionLocation";
export { onSessionMoved } from "./ui/stores/sessionMoves";
export { findSession, useSessionsStore } from "./ui/stores/sessionsStore";
export { sidebarOrder } from "./domain/sidebarOrder";
export { useSessionsUiStore } from "./ui/stores/sessionsUiStore";
export { useSessions } from "./ui/hooks/useSessions";
export { NewSessionDialog } from "./ui/components/NewSessionDialog";
export { RestoreSessionsDialog } from "./ui/components/RestoreSessionsDialog";
