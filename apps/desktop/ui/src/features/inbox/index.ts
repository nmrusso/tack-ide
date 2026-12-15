/**
 * Public API of the inbox module, for other modules.
 *
 * - `SessionInboxBadge`: the requests a session (or one of its subagents) has waiting; a click opens them.
 * - `SubagentRequestBar`: over a session's terminal, the request one of its subagents has for the user.
 * - `SubagentRequestNotice`, `useWaitingText(sessionId, agentId)`: what a waiting subagent asks for.
 * - For the composition root: `useInbox()` (its wiring, mount once), `InboxDialog` (`Ctrl+Shift+A`,
 *   mounted once) and `InboxButton` (the status bar's counter).
 */
export { SessionInboxBadge } from "./ui/components/SessionInboxBadge";
export { SubagentRequestBar } from "./ui/components/SubagentRequestBar";
export { SubagentRequestNotice } from "./ui/components/SubagentRequestNotice";
export { useWaitingText } from "./ui/hooks/useWaitingText";
export { useInbox } from "./ui/hooks/useInbox";
export { InboxDialog } from "./ui/components/InboxDialog";
export { InboxButton } from "./ui/components/InboxButton";
