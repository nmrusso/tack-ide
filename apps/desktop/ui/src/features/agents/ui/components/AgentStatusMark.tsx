import { Check, CircleDashed, CircleX, TriangleAlert, type LucideIcon } from "lucide-react";
import type { AgentRun } from "@/features/agents/domain/types";
import { cn } from "@/shared/lib/utils";
import { StatusDot, type StatusDotStyle } from "@/shared/ui/atoms/status-dot";

type AgentState = AgentRun["status"]["state"];

/** At work, or waiting for the user: a dot, as a session's. Anything else: an icon of its own. */
const MARKS: Readonly<Record<AgentState, StatusDotStyle | { icon: LucideIcon; className: string }>> = {
  running: { tone: "info", pulse: true },
  waiting: { tone: "warning", halo: true },
  stalled: { icon: TriangleAlert, className: "text-warning" },
  silent: { icon: CircleDashed, className: "text-destructive" },
  done: { icon: Check, className: "text-success" },
  failed: { icon: CircleX, className: "text-destructive" },
};

interface AgentStatusMarkProps {
  state: AgentState;
  className?: string;
}

/**
 * A subagent's state at a glance, told apart by its shape and not only by its color: working pulses,
 * waiting for the user has a session's ring, the others have their icon. Decorative: the row or the
 * header it is in says the state in words.
 */
export function AgentStatusMark({ state, className }: AgentStatusMarkProps) {
  const mark = MARKS[state];
  return (
    <span aria-hidden data-agent-state={state} className={cn("inline-flex size-3 shrink-0 items-center justify-center", className)}>
      {"icon" in mark ? <mark.icon className={cn("size-3", mark.className)} /> : <StatusDot size="md" {...mark} />}
    </span>
  );
}
