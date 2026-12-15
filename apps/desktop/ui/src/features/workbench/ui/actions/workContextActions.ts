import { useWorkContextStore } from "@/features/projects";
import { showProject, useSessionsStore } from "@/features/sessions";
import { activeContext } from "../stores/activeContext";

/**
 * Shows a worktree of a project in Files, Changes and Artifacts (the palette's worktrees): if the
 * active session is another project's, the project's first session becomes the active one; then the
 * project's context is pinned to the worktree under that selection (it counts while the selection
 * works in the main checkout, TECHNICAL.md §3.5 Context).
 */
export function showWorktree(projectId: string, path: string): void {
  const { sessions: open, activeId } = useSessionsStore.getState();
  if (open.find((s) => s.id === activeId)?.projectId !== projectId) showProject(projectId);
  const context = activeContext();
  useWorkContextStore.getState().pin(projectId, {
    path,
    sessionId: context?.sessionId ?? null,
    agentId: context?.agentId ?? null,
  });
}
