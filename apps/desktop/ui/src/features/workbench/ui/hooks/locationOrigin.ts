import type { TFunction } from "i18next";
import { useTranslation } from "react-i18next";
import { useProjectWorktrees, worktreeContaining, worktreeName, type LocationOrigin, type WorkContext } from "@/features/projects";
import { formatClockTime } from "@/shared/lib/relativeTime";
import { baseName } from "@/shared/lib/paths";

/** What a folder is called: its worktree's name, else the folder's own. */
function placeName(worktrees: Parameters<typeof worktreeContaining>[0], path: string): string {
  const worktree = worktreeContaining(worktrees, path);
  return worktree ? worktreeName(worktree) : baseName(path);
}

/** Why a session is where it is, without the time: its launch, a restore, its agent's own move. */
function why(t: TFunction, origin: LocationOrigin, name: string): string {
  const { source } = origin;
  switch (source.kind) {
    case "launched":
      return t("projects.worktrees.context.origin.launched");
    case "restored":
      return t("projects.worktrees.context.origin.restored");
    case "processDirectory":
      return t("projects.worktrees.context.origin.process", { name });
    case "agent":
      switch (source.tool) {
        case "Bash":
          return t("projects.worktrees.context.origin.cd", { name });
        case "EnterWorktree":
          return t("projects.worktrees.context.origin.enterWorktree", { name });
        case "ExitWorktree":
          return t("projects.worktrees.context.origin.exitWorktree", { name });
        case null:
          return t("projects.worktrees.context.origin.agent", { name });
        default:
          return t("projects.worktrees.context.origin.tool", { name, tool: source.tool });
      }
  }
}

/**
 * Why the context is where it is, for tooltips (TECHNICAL.md §3.5 Project, "Following the session"):
 * "Moved by the session's agent: cd into ABC-1 · 10:42", "Restored location: where the session was
 * launched · 10:42". `null` while the context is not the session's own location (a subagent is
 * selected, a worktree is pinned) or the backend has not said yet.
 */
export function useLocationOrigin(context: WorkContext | null): string | null {
  const { t, i18n } = useTranslation();
  const worktrees = useProjectWorktrees(context?.projectId);
  if (!context?.origin) return null;
  const text = why(t, context.origin, placeName(worktrees, context.cwd));
  const { since } = context.origin;
  return since === null ? text : t("projects.worktrees.context.origin.at", { why: text, time: formatClockTime(since, i18n.language) });
}
