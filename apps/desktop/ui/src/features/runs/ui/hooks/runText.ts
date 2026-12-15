import type { TFunction } from "i18next";
import { useTranslation } from "react-i18next";
import { agentLabel, useAgentsStore } from "@/features/agents";
import { useProjectWorktrees, worktreeContaining, worktreeName } from "@/features/projects";
import type { RunView } from "@/features/runs/domain/types";
import { sessionLabel, useSessionsStore } from "@/features/sessions";
import { baseName } from "@/shared/lib/paths";
import type { StatusDotTone } from "@/shared/ui/atoms/status-dot";

/** What a run is doing, in words: running, stopping, restarting, how it ended. */
export function runStatusText(t: TFunction, run: Pick<RunView, "status" | "exitCode" | "failure">): string {
  switch (run.status) {
    case "running":
      return t("runs.status.running");
    case "stopping":
      return t("runs.status.stopping");
    case "restarting":
      return t("runs.status.restarting");
    case "exited":
      return run.exitCode === null ? t("runs.status.exitedNoCode") : t("runs.status.exited", { code: run.exitCode });
    case "stopped":
      return t("runs.status.stopped");
    case "failed":
      return run.failure ? t("runs.status.failed", { reason: run.failure }) : t("runs.status.failedNoReason");
  }
}

/** A run's status as a dot's tone. */
export const RUN_STATUS_TONE: Readonly<Record<RunView["status"], StatusDotTone>> = {
  running: "success",
  stopping: "warning",
  restarting: "warning",
  exited: "muted",
  stopped: "muted",
  failed: "danger",
};

/** Tailwind color of a run's status dot, for the preview pane until it renders a `StatusDot`. */
export const RUN_STATUS_DOT: Readonly<Record<RunView["status"], string>> = {
  running: "bg-success",
  stopping: "bg-warning",
  restarting: "bg-warning",
  exited: "bg-muted-foreground",
  stopped: "bg-muted-foreground",
  failed: "bg-destructive",
};

/** What a worktree is called (its branch, else its folder), live. */
export function useWorktreeLabel(projectId: string | null, path: string): string {
  const worktrees = useProjectWorktrees(projectId);
  const worktree = worktreeContaining(worktrees, path);
  return worktree ? worktreeName(worktree) : baseName(path);
}

/** The subagent's name, or `null` when it is not (or no longer) known. */
function useSubagentLabel(sessionId: string, subagentId: string | null): string | null {
  const { t } = useTranslation();
  const run = useAgentsStore((s) =>
    subagentId === null ? undefined : s.runs[sessionId]?.find((agent) => agent.id === subagentId),
  );
  if (subagentId === null) return null;
  return run ? agentLabel(t, run) : t("agents.run.unnamed", { id: subagentId });
}

/** Who a run belongs to: its session's name, and its subagent's when it is one's. */
export function useRunOwner(run: Pick<RunView, "sessionId" | "subagentId">): {
  session: string;
  subagent: string | null;
  text: string;
} {
  const { t } = useTranslation();
  const sessionView = useSessionsStore((s) => s.sessions.find((x) => x.id === run.sessionId));
  const session = sessionView ? sessionLabel(t, sessionView) : run.sessionId;
  const subagent = useSubagentLabel(run.sessionId, run.subagentId);
  const text = subagent === null ? t("runs.owner.session", { session }) : t("runs.owner.subagent", { session, subagent });
  return { session, subagent, text };
}

/** The session a run's messages go to (its own, while open), live; `null` once it is closed. */
export function useRunSession(run: Pick<RunView, "sessionId">): { id: string; name: string } | null {
  const { t } = useTranslation();
  const session = useSessionsStore((s) => s.sessions.find((x) => x.id === run.sessionId));
  return session ? { id: session.id, name: sessionLabel(t, session) } : null;
}

/** A URL without its scheme, for a chip (`localhost:5173/`). */
export function shortUrl(url: string): string {
  return url.replace(/^https?:\/\//, "");
}

/** The title of a run's pane (its header and the pane's region name): configuration · worktree. */
export function useRunTitle(run: RunView | undefined): string {
  const { t } = useTranslation();
  const worktree = useWorktreeLabel(run?.projectId ?? null, run?.worktree ?? "");
  return run ? t("runs.pane.title", { name: run.name, worktree }) : t("runs.pane.gone");
}
