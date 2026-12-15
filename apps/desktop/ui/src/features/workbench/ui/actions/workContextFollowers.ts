import { forgetTreeContext, remapOpenFiles } from "@/features/files";
import { sessionContextKey, useWorkContextStore } from "@/features/projects";
import { findSession, onSessionMoved, useSessionLocationStore } from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { onSessionClosed } from "@/shared/lib/sessionClosed";
import { showToast } from "@/shared/state/toasts";
import { activeContext } from "../stores/activeContext";

/**
 * The session's main agent moved to `to`. If it is the session the panels follow (active, no subagent
 * selected) they follow it: a worktree picked to look at is dropped (its open editors stay where they
 * are), else the open editors follow it to the same relative paths; an unsaved one stays on the old
 * folder, with a warning. Runs before the new location is recorded.
 */
export function followSessionMove(sessionId: string, to: string): void {
  const session = findSession(sessionId);
  const context = activeContext();
  if (!session || context?.sessionId !== sessionId || context.agentId !== null) return;
  if (context.pinned) {
    useWorkContextStore.getState().follow(session.projectId);
    return;
  }
  const from = useSessionLocationStore.getState().locations[sessionId]?.cwd ?? session.cwd;
  if (from === to) return;
  void remapOpenFiles(from, to).then((kept) => {
    for (const file of kept) {
      showToast(i18n.t("projects.worktrees.moved.keptUnsaved", { name: file.name, folder: from }), "warning");
    }
  });
}

/**
 * Mount once at the app's root: the panels follow the active session's moves, and a closed session's
 * remembered file tree is forgotten. Returns the function that stops both.
 */
export function followWorkContext(): () => void {
  const stopMoves = onSessionMoved(followSessionMove);
  const stopClosed = onSessionClosed((sessionId) => {
    forgetTreeContext(sessionContextKey(sessionId));
  });
  return () => {
    stopMoves();
    stopClosed();
  };
}
