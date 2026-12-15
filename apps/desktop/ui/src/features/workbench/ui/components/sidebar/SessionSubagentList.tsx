import { ChevronDown, ChevronRight, X } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  activeRuns,
  AgentStatusMark,
  AgentWorktree,
  agentLabel,
  agentStatusText,
  isAgentActive,
  isAgentFlagged,
  showSubagent,
  useAgentsStore,
  useSessionAgents,
  type AgentRun,
} from "@/features/agents";
import { SessionInboxBadge, useWaitingText } from "@/features/inbox";
import { PullRequestBadge } from "@/features/pulls";
import { readableNameStyle, useSessionsStore } from "@/features/sessions";
import { useNow } from "@/shared/hooks/useNow";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { RowDetails } from "./RowDetails";
import { useSessionSidebarSlots } from "./sidebarSlots";

/** The deepest a row is indented. */
const MAX_DEPTH = 3;

interface SubagentRowProps {
  run: AgentRun;
  depth: number;
  selected: boolean;
  now: number;
}

/**
 * One subagent under its session: its state's mark, name (its description, else its type, else
 * "Subagent"), the requests it has waiting in the inbox and, when not the main one, the worktree it
 * works in, then its branch's pull request (when it has one), below the name when they do not fit beside
 * it. One that waits for the user says so, and what for, under its name. A click selects it (see
 * `showSubagent`). A finished one has a clear button over the row's end (on hover or focus).
 */
function SubagentRow({ run, depth, selected, now }: SubagentRowProps) {
  const { t, i18n } = useTranslation();
  const name = agentLabel(t, run);
  const state = run.status.state;
  const asks = useWaitingText(run.sessionId, run.id);
  const status = agentStatusText(t, i18n.language, run, now);
  const waiting = state === "waiting" ? (asks ?? status) : null;
  const projectId = useSessionsStore((s) => s.sessions.find((x) => x.id === run.sessionId)?.projectId);
  const clearLabel = t("agents.sidebar.clear", { name });
  const { RowMark } = useSessionSidebarSlots();
  return (
    <li
      data-agent-id={run.id}
      style={depth > 0 ? { paddingLeft: `${depth * 0.75}rem` } : undefined}
      // Beside a name with its request below, the details stay by the name.
      className={cn("group/subagent relative flex min-w-0 flex-wrap gap-x-1", waiting === null ? "items-center" : "items-start")}
    >
      <button
        type="button"
        aria-current={selected ? "true" : undefined}
        title={t("agents.sidebar.tooltip", { name, status: waiting ?? status })}
        data-status={state}
        // Never under ~16 characters of its name (plus its mark): the details wrap first.
        style={readableNameStyle(name)}
        onClick={() => {
          showSubagent(run.sessionId, run.id);
        }}
        className={cn(
          "flex min-w-[calc(var(--name-chars)*0.95ch+1.625rem)] grow-[3] basis-[calc(var(--name-chars)*0.95ch+1.625rem)] items-start gap-1.5 rounded-sm px-1 py-px text-left text-xs text-muted-foreground hover:text-foreground aria-[current=true]:bg-accent aria-[current=true]:text-foreground",
          (waiting !== null || isAgentFlagged(run)) && "text-foreground",
        )}
      >
        <AgentStatusMark state={state} className="h-4" />
        <span className="flex min-w-0 flex-col">
          <span className="truncate">{name}</span>
          {waiting !== null && <span className="line-clamp-2 text-[11px] break-words text-warning">{waiting}</span>}
        </span>
      </button>
      <SessionInboxBadge sessionId={run.sessionId} agentId={run.id} className="ml-auto" />
      <RowDetails place={<AgentWorktree run={run} />} className="pr-0.5">
        {RowMark && <RowMark sessionId={run.sessionId} subagentId={run.id} className="px-0.5" />}
        {run.activeWorktree && <PullRequestBadge projectId={projectId} path={run.activeWorktree} className="shrink-0" />}
      </RowDetails>
      {!isAgentActive(run) && (
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label={clearLabel}
          title={clearLabel}
          onClick={() => {
            void useAgentsStore.getState().dismiss(run.sessionId, run.id);
          }}
          // Over the row's end, so it takes no room from the name while hidden.
          className="absolute top-px right-0 size-4 bg-sidebar opacity-0 group-hover/subagent:opacity-100 focus-visible:opacity-100"
        >
          <X aria-hidden />
        </Button>
      )}
    </li>
  );
}

/**
 * A session's subagents, nested under its sidebar row (TECHNICAL.md §3.5, Subagents in the
 * sidebar): the running ones always shown, the ones that wait for the user first; the finished ones folded in an "N finished" group,
 * collapsed until opened (a selected finished one stays visible), with "Clear finished" next to it
 * (on hover or focus). Nothing while it has none.
 */
export function SessionSubagentList({ sessionId, sessionLabel }: { sessionId: string; sessionLabel: string }) {
  const { t } = useTranslation();
  const runs = useSessionAgents(sessionId);
  const selectedId = useAgentsStore((s) => (s.selected?.sessionId === sessionId ? s.selected.agentId : null));
  const [open, setOpen] = useState(false);
  const finishedId = useId();
  // Only the rows' tooltips use it: a coarse clock is enough.
  const now = useNow(15_000);

  useEffect(() => {
    useAgentsStore.getState().ensureLoaded(sessionId);
  }, [sessionId]);

  if (runs.length === 0) return null;
  const running = activeRuns(runs);
  const finished = runs.filter((run) => !isAgentActive(run));
  const shownFinished = open ? finished : finished.filter((run) => run.id === selectedId);
  const row = (run: AgentRun, depth: number) => (
    <SubagentRow key={run.id} run={run} depth={Math.min(depth, MAX_DEPTH)} selected={run.id === selectedId} now={now} />
  );

  return (
    <ul
      aria-label={t("agents.sidebar.label", { session: sessionLabel })}
      className="ml-3 flex flex-col border-l border-border pl-1.5"
    >
      {running.map(({ run, depth }) => row(run, depth))}
      {finished.length > 0 && (
        <li className="flex flex-col">
          <div className="group/finished flex items-center gap-1">
            <button
              type="button"
              aria-expanded={open}
              aria-controls={finishedId}
              onClick={() => {
                setOpen((value) => !value);
              }}
              className="flex items-center gap-1 rounded-sm px-0.5 text-[11px] text-muted-foreground hover:text-foreground"
            >
              {open ? <ChevronDown aria-hidden className="size-3" /> : <ChevronRight aria-hidden className="size-3" />}
              {t("agents.sidebar.finished", { count: finished.length })}
            </button>
            <button
              type="button"
              aria-label={t("agents.sidebar.clearFinishedOf", { session: sessionLabel })}
              title={t("agents.sidebar.clearFinishedOf", { session: sessionLabel })}
              onClick={() => {
                void useAgentsStore.getState().dismissFinished(sessionId);
              }}
              className="rounded-sm px-0.5 text-[11px] text-muted-foreground opacity-0 group-hover/finished:opacity-100 hover:text-foreground focus-visible:opacity-100"
            >
              {t("agents.sidebar.clearFinished")}
            </button>
          </div>
          {shownFinished.length > 0 && (
            <ul
              id={finishedId}
              aria-label={t("agents.sidebar.finishedLabel", { session: sessionLabel })}
              className="flex flex-col"
            >
              {shownFinished.map((run) => row(run, 0))}
            </ul>
          )}
        </li>
      )}
    </ul>
  );
}
