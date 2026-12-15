import { GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import { worktreeContaining, worktreeName } from "@/features/projects/domain/worktrees";
import { useProjectWorktrees } from "@/features/projects/ui/stores/worktreesStore";
import { cn } from "@/shared/lib/utils";

interface WorktreeLabelProps {
  projectId: string | null | undefined;
  /** A folder the work landed in; `null`: nothing attributed yet. */
  path: string | null | undefined;
  /** Accessible name and tooltip, given `{{name}}`. */
  labelKey: "projects.worktrees.session.worksIn" | "projects.worktrees.session.workedIn" | "projects.worktrees.agent.worksIn";
  className?: string;
}

/**
 * A compact branch label of the linked worktree `path` is in (sidebar session, saved session and subagent rows, the
 * Subagents tab): nothing for the main worktree or a folder outside the project's worktrees. Truncates
 * before the row's name does.
 */
export function WorktreeLabel({ projectId, path, labelKey, className }: WorktreeLabelProps) {
  const { t } = useTranslation();
  const worktrees = useProjectWorktrees(projectId);
  const worktree = path ? worktreeContaining(worktrees, path) : undefined;
  if (!worktree || worktree.isMain) return null;
  const name = worktreeName(worktree);
  const label = t(labelKey, { name });
  return (
    <span
      aria-label={label}
      title={label}
      className={cn(
        "flex max-w-16 min-w-3 shrink-[20] items-center gap-0.5 text-[10px] text-muted-foreground",
        className,
      )}
    >
      <GitBranch aria-hidden className="size-3 shrink-0" />
      <span aria-hidden className="truncate font-mono">
        {name}
      </span>
    </span>
  );
}
