import type { TFunction } from "i18next";
import type { AgentRun } from "./types";
import { agentTitle, isAgentActive } from "@/features/agents/domain/agentRuns";
import { formatDuration } from "@/shared/lib/format";

/** `"Bash: pnpm test"`, or the bare name when the input has no summary. */
function toolText(tool: { name: string; summary: string }): string {
  return tool.summary ? `${tool.name}: ${tool.summary}` : tool.name;
}

/** The run's title, or `"Subagent"` when it has neither description nor type. */
export function agentLabel(t: TFunction, run: AgentRun): string {
  return agentTitle(run) ?? t("agents.run.fallback");
}

/**
 * What the run is doing, for its row: its current tool and for how long, how long it has been
 * waiting for the user, stalled or silent, or how it ended.
 */
export function agentStatusText(t: TFunction, language: string, run: AgentRun, now: number): string {
  const since = (at: number | null) => formatDuration(now - (at ?? now), language);
  const { status } = run;
  switch (status.state) {
    case "running":
      return run.currentTool
        ? t("agents.run.currentTool", { tool: toolText(run.currentTool), elapsed: since(run.currentTool.since) })
        : t("agents.status.running");
    case "waiting":
      return t("agents.status.waiting", { elapsed: since(status.since) });
    case "stalled":
      return t("agents.status.stalled", { elapsed: since(status.since), tool: toolText(status.tool) });
    case "silent":
      return t("agents.status.silent", { elapsed: since(status.since) });
    case "done":
      return t("agents.status.done");
    case "failed":
      return t("agents.status.failed", { reason: status.reason });
  }
}

/** How long the run has been going (or went, once finished); `null` when its start is unknown. */
export function agentElapsed(run: AgentRun, now: number): number | null {
  if (run.startedAt === null) return null;
  const end = run.finishedAt ?? (isAgentActive(run) ? now : (run.lastActivityAt ?? now));
  return end - run.startedAt;
}
