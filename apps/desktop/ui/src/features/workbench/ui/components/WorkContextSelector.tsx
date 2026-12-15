import { GitBranch, Pin } from "lucide-react";
import { useTranslation } from "react-i18next";
import { agentLabel, useAgentsStore } from "@/features/agents";
import {
  useProjectWorktrees,
  useWorkContextStore,
  worktreeContaining,
  worktreeName,
  type ProjectWorktree,
  type WorkContext,
} from "@/features/projects";
import { sessionLabel, useSessionsStore } from "@/features/sessions";
import { cn } from "@/shared/lib/utils";
import { StatusDot } from "@/shared/ui/atoms/status-dot";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { baseName } from "@/shared/lib/paths";
import { useActiveWorktrees } from "../stores/activeContext";
import { useLocationOrigin } from "../hooks/locationOrigin";

const AUTO = "auto";

/** Each worktree once (by folder), in git's order: the main one first. */
function distinct(worktrees: readonly ProjectWorktree[]): ProjectWorktree[] {
  const seen = new Set<string>();
  return worktrees.filter((worktree) => {
    const key = worktree.path.replace(/\/$/, "");
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

/** What a folder is called: its worktree's name, else the folder's own. */
function nameOf(worktrees: readonly ProjectWorktree[], path: string): string {
  const worktree = worktreeContaining(worktrees, path);
  return worktree ? worktreeName(worktree) : baseName(path);
}

/**
 * The work context selector (TECHNICAL.md §3.5 Context) for the Files, Changes and Artifacts
 * headers. Mostly a label: while the selection (the session, or its selected subagent) works in a
 * linked worktree it only names that worktree. While it works in the main checkout it offers Auto
 * or any of the project's worktrees (each once, those where work happens now marked): a pick is a
 * pin, with "Back to <session>" to return to Auto; selecting a session or subagent drops it. On the
 * session's own location its tooltip also says what placed the session there and when.
 * Hidden for a project with no linked worktrees (nothing to choose). Shows the `context` it is given
 * (the workbench's work context).
 */
export function WorkContextSelector({ context, className }: { context: WorkContext | null; className?: string }) {
  const { t } = useTranslation();
  const projectId = context?.projectId ?? null;
  const worktrees = distinct(useProjectWorktrees(projectId));
  const active = useActiveWorktrees(projectId);
  const owner = useOwnerName(context?.sessionId ?? null, context?.agentId ?? null);
  const pin = useWorkContextStore((s) => s.pin);
  const follow = useWorkContextStore((s) => s.follow);
  const origin = useLocationOrigin(context);
  const withOrigin = (tooltip: string) => (origin === null ? tooltip : `${tooltip}\n${origin}`);
  if (!context || projectId === null || (worktrees.length < 2 && !context.pinned)) return null;

  const name = nameOf(worktrees, context.cwd);
  if (context.locked) {
    const label = t("projects.worktrees.context.trigger", { name });
    return (
      <div className={cn("flex min-w-0 items-center justify-end", className)}>
        <span
          aria-label={label}
          title={withOrigin(t("projects.worktrees.context.lockedTooltip", { owner: owner ?? name, name }))}
          data-locked
          className="flex h-6 max-w-44 min-w-0 items-center gap-1 rounded-md border border-transparent px-2 text-xs"
        >
          <GitBranch aria-hidden className="size-3.5 shrink-0" />
          <span aria-hidden className="truncate font-mono">
            {name}
          </span>
        </span>
      </div>
    );
  }

  const summary = context.pinned ? t("projects.worktrees.context.pinned", { name }) : t("projects.worktrees.context.autoNow", { name });
  const tooltip = context.pinned
    ? t("projects.worktrees.context.pinnedTooltip", { name })
    : withOrigin(t("projects.worktrees.context.autoTooltip", { name }));
  const selection = { sessionId: context.sessionId, agentId: context.agentId };

  return (
    <div className={cn("flex min-w-0 flex-wrap items-center justify-end gap-x-1.5 gap-y-0.5", className)}>
      {context.pinned && (
        <button
          type="button"
          title={t("projects.worktrees.context.backTooltip", { name: context.autoCwd === null ? name : nameOf(worktrees, context.autoCwd) })}
          onClick={() => {
            follow(projectId);
          }}
          className="shrink-0 truncate rounded-sm px-0.5 text-[11px] font-medium text-sky-500 hover:underline"
        >
          {owner === null ? t("projects.worktrees.context.backToAuto") : t("projects.worktrees.context.backTo", { name: owner })}
        </button>
      )}
      <Select
        value={context.pinned ? context.cwd : AUTO}
        onValueChange={(value) => {
          if (value === AUTO) follow(projectId);
          else pin(projectId, { path: value, ...selection });
        }}
      >
        <SelectTrigger
          size="xs"
          aria-label={t("projects.worktrees.context.trigger", { name: summary })}
          title={tooltip}
          data-pinned={context.pinned}
          className={cn(
            "w-auto max-w-44 gap-1",
            context.pinned && "border-warning/60 bg-warning/10 text-foreground",
          )}
        >
          <SelectValue>
            <span className="flex min-w-0 items-center gap-1">
              {context.pinned ? (
                <>
                  <Pin aria-hidden className="text-warning" />
                  <span className="shrink-0 font-medium">{t("projects.worktrees.context.pinnedBadge")}</span>
                  <span className="truncate font-mono">{name}</span>
                </>
              ) : (
                <>
                  <GitBranch aria-hidden />
                  <span className="truncate">{t("projects.worktrees.context.autoNow", { name })}</span>
                </>
              )}
            </span>
          </SelectValue>
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={AUTO}>{t("projects.worktrees.context.auto")}</SelectItem>
          {worktrees.map((worktree) => (
            <SelectItem key={worktree.path} value={worktree.path} title={worktree.path}>
              <span className="flex min-w-0 items-center gap-1.5">
                <span className="truncate">{worktreeName(worktree)}</span>
                {active.has(worktree.path) && (
                  <span className="flex items-center gap-1 text-[10px] text-sky-500">
                    <StatusDot tone="info" />
                    {t("projects.worktrees.context.active")}
                  </span>
                )}
              </span>
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}

/** What the selection is called: the selected subagent's label, else the session's; `null` with no session. */
function useOwnerName(sessionId: string | null, agentId: string | null): string | null {
  const { t } = useTranslation();
  const session = useSessionsStore((s) => (sessionId ? s.sessions.find((x) => x.id === sessionId) : undefined));
  const run = useAgentsStore((s) => (sessionId && agentId ? s.runs[sessionId]?.find((r) => r.id === agentId) : undefined));
  if (run) return agentLabel(t, run);
  return session ? sessionLabel(t, session) : null;
}
