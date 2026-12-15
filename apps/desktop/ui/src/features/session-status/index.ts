/**
 * Public API of the session-status module, for other modules.
 *
 * - `sessionStatusTone(status, subagents)`: how a session looks (`waiting`, `working`, `background`…), from its
 *   own status and what its subagents do (`SubagentsActivity`). `SessionStatusBadge` draws it as a dot or a badge;
 *   the agents feature's `SessionActivityBadge` gives it the subagents.
 * - `useSessionActivity(port)`: the app root's wiring of session activity (the active session told to
 *   the backend, OS notification clicks, `Ctrl+Shift+J`, the notification texts); `port`
 *   (`ActiveSessionPort`) is the active session, which sessions provide.
 * - `sessionStatusLabel(t, status, subagents)`, `sessionEndText(t, status)`, `launchFailureText(t, failure)`: a
 *   status's label, why a session ended, why its CLI could not start (in the UI language).
 * - `onFocusSession(listener)`: a click on a session's OS notification.
 */
export { SessionStatusBadge } from "./ui/components/SessionStatusBadge";
export {
  launchFailureText,
  sessionEndText,
  sessionStatusLabel,
  sessionStatusTone,
  type SubagentsActivity,
} from "./domain/describeSessionStatus";
export { useSessionActivity } from "./ui/hooks/useSessionActivity";
export type { ActiveSessionPort } from "./domain/types";
export { onFocusSession } from "./adapters/sessionStatusApi";
