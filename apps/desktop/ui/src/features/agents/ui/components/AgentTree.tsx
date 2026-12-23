import { useTranslation } from "react-i18next";
import type { AgentRun } from "@/features/agents/domain/types";
import { agentTypeOf, buildAgentTree, isAgentClearable, isAgentFlagged, isAgentWaiting, type AgentNode } from "@/features/agents/domain/agentRuns";
import { useNow } from "@/shared/hooks/useNow";
import { cn } from "@/shared/lib/utils";
import { AgentStatusMark } from "./AgentStatusMark";
import { AgentWorktree } from "./AgentWorktree";
import { ClearSubagentButton } from "./ClearSubagentButton";
import type { RequestNotice } from "./requestNotice";
import { formatDuration } from "@/shared/lib/format";
import { agentElapsed, agentLabel, agentStatusText } from "../../domain/describeAgentRun";

interface AgentTreeProps {
  runs: readonly AgentRun[];
  onSelect: (agentId: string) => void;
  RequestNotice?: RequestNotice | undefined;
}

/** The session → subagents tree, with live times. */
export function AgentTree({ runs, onSelect, RequestNotice }: AgentTreeProps) {
  const { t } = useTranslation();
  const now = useNow();
  return (
    <AgentList
      label={t("agents.panel.label")}
      nodes={buildAgentTree(runs)}
      now={now}
      onSelect={onSelect}
      RequestNotice={RequestNotice}
    />
  );
}

interface AgentListProps {
  label: string;
  nodes: readonly AgentNode[];
  now: number;
  onSelect: (agentId: string) => void;
  RequestNotice: RequestNotice | undefined;
}

function AgentList({ label, nodes, now, onSelect, RequestNotice }: AgentListProps) {
  const { t } = useTranslation();
  return (
    <ul aria-label={label} data-zebra="" className="flex flex-col gap-0.5">
      {nodes.map(({ run, children }) => (
        <li key={run.id} className="flex flex-col gap-1">
          <AgentRow run={run} now={now} onSelect={onSelect} RequestNotice={RequestNotice} />
          {children.length > 0 && (
            <div className="ml-3 border-l border-border pl-2">
              <AgentList label={agentLabel(t, run)} nodes={children} now={now} onSelect={onSelect} RequestNotice={RequestNotice} />
            </div>
          )}
        </li>
      ))}
    </ul>
  );
}

const STATUS_ROW: Partial<Record<AgentRun["status"]["state"], string>> = {
  stalled: "border-warning/60 bg-warning/10",
  silent: "border-destructive/60 bg-destructive/10",
};

interface AgentRowProps extends Pick<AgentListProps, "now" | "onSelect" | "RequestNotice"> {
  run: AgentRun;
}

/** A subagent: the row selects it (its transcript); what it asks for and the worktree it works in show below; its clear button, over the row's corner. */
function AgentRow({ run, now, onSelect, RequestNotice }: AgentRowProps) {
  return (
    <div className="group/subagent relative flex flex-col">
      <AgentRowButton run={run} now={now} onSelect={onSelect} />
      <ClearSubagentButton run={run} inRow className="absolute top-0.5 right-0.5" />
      {RequestNotice && isAgentWaiting(run) && <RequestNotice sessionId={run.sessionId} agentId={run.id} className="my-1 ml-5" />}
      <div className="pl-5">
        <AgentWorktree run={run} className="max-w-full" />
      </div>
    </div>
  );
}

function AgentRowButton({ run, now, onSelect }: Omit<AgentRowProps, "RequestNotice">) {
  const { t, i18n } = useTranslation();
  const flagged = isAgentFlagged(run);
  const elapsed = agentElapsed(run, now);
  const state = run.status.state;
  return (
    <button
      type="button"
      data-status={state}
      data-alert={flagged}
      onClick={() => {
        onSelect(run.id);
      }}
      className={cn(
        "flex w-full flex-col gap-0.5 rounded-md border border-transparent px-2 py-1 text-left text-xs hover:bg-accent",
        // Room for its clear button.
        isAgentClearable(run) && "pr-8",
        STATUS_ROW[state],
      )}
    >
      <span className="flex w-full items-center gap-1.5">
        <AgentStatusMark state={state} />
        <span className="truncate font-medium text-foreground">{agentTypeOf(run) ?? agentLabel(t, run)}</span>
        {elapsed !== null && (
          <span className="ml-auto shrink-0 text-muted-foreground">
            {t("agents.run.elapsed", { elapsed: formatDuration(elapsed, i18n.language) })}
          </span>
        )}
      </span>
      {run.description && agentTypeOf(run) && <span className="truncate text-muted-foreground">{run.description}</span>}
      <span className={cn("truncate font-mono", flagged ? "text-foreground" : "text-muted-foreground")}>
        {agentStatusText(t, i18n.language, run, now)}
      </span>
      <span className="text-muted-foreground">{t("agents.run.tools", { count: run.toolCount })}</span>
    </button>
  );
}
