import { ArrowDown, ArrowLeft, TriangleAlert } from "lucide-react";
import { useId, useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { AgentRun } from "@/features/agents/domain/types";
import { agentTypeOf, isAgentFlagged, isAgentWaiting } from "@/features/agents/domain/agentRuns";
import { useNow } from "@/shared/hooks/useNow";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { AgentStatusMark } from "./AgentStatusMark";
import { AgentWorktree } from "./AgentWorktree";
import { ClearSubagentButton } from "./ClearSubagentButton";
import type { RequestNotice } from "./requestNotice";
import { formatDuration } from "@/shared/lib/format";
import { agentElapsed, agentLabel, agentStatusText } from "../../domain/describeAgentRun";
import { SubagentTimeline, TimelineMarkdown, type MarkdownTarget } from "./SubagentTimeline";
import type { TimelineItem } from "../../domain/transcriptTimeline";
import { useAgentTranscript, type TranscriptStatus } from "../hooks/useAgentTranscript";
import { useStickToBottom } from "../hooks/useStickToBottom";

export interface SubagentViewProps extends MarkdownTarget {
  run: AgentRun;
  /** Back to the list of subagents: the selection goes and the watch stops. */
  onClose: () => void;
  RequestNotice?: RequestNotice | undefined;
}

function TranscriptNotice({ status, empty }: { status: TranscriptStatus; empty: boolean }) {
  const { t } = useTranslation();
  const muted = "py-1 text-xs text-muted-foreground";
  switch (status) {
    case "loading":
      return <p className={muted}>{t("agents.view.loading")}</p>;
    case "unavailable":
      return <p className={muted}>{t("agents.view.unavailable")}</p>;
    case "failed":
      return (
        <p role="alert" className="py-1 text-xs text-destructive">
          {t("agents.view.failed")}
        </p>
      );
    case "live":
      return empty ? <p className={muted}>{t("agents.view.empty")}</p> : null;
  }
}

/** The view's header: who it is, how it is doing (its request when it waits for
 * the user, a warning when stalled or silent), where it works. */
function SubagentHeader({ run, onClose, RequestNotice }: Pick<SubagentViewProps, "run" | "onClose" | "RequestNotice">) {
  const { t, i18n } = useTranslation();
  const now = useNow();
  const name = agentLabel(t, run);
  const flagged = isAgentFlagged(run);
  const elapsed = agentElapsed(run, now);
  const status = agentStatusText(t, i18n.language, run, now);
  const title = agentTypeOf(run) ?? name;

  return (
    <div role="group" aria-label={t("agents.view.about", { name })} className="flex flex-col gap-1.5 border-b border-border pb-2">
      <div className="flex min-w-0 items-start gap-1">
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label={t("agents.view.close")}
          title={t("agents.view.close")}
          onClick={onClose}
        >
          <ArrowLeft aria-hidden />
        </Button>
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-sm font-semibold text-foreground">{title}</h2>
          {run.description && agentTypeOf(run) && (
            <p className="truncate text-xs text-muted-foreground" title={run.description}>
              {run.description}
            </p>
          )}
        </div>
        <ClearSubagentButton run={run} />
      </div>
      <div className="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1 pl-1 text-xs text-muted-foreground">
        <span className="flex min-w-0 items-center gap-1.5" data-status={run.status.state}>
          <AgentStatusMark state={run.status.state} />
          {!flagged && <span className="truncate font-mono">{status}</span>}
        </span>
        {elapsed !== null && <span>{t("agents.run.elapsed", { elapsed: formatDuration(elapsed, i18n.language) })}</span>}
        <span>{t("agents.run.tools", { count: run.toolCount })}</span>
        <AgentWorktree run={run} className="max-w-40" />
      </div>
      {RequestNotice && isAgentWaiting(run) && <RequestNotice sessionId={run.sessionId} agentId={run.id} />}
      {flagged && (
        <p
          role="alert"
          className={cn(
            "flex items-center gap-1.5 rounded-sm border px-2 py-1 font-mono text-xs text-foreground",
            run.status.state === "silent" ? "border-destructive/60 bg-destructive/10" : "border-warning/60 bg-warning/10",
          )}
        >
          <TriangleAlert aria-hidden className="size-3.5 shrink-0" />
          {status}
        </p>
      )}
    </div>
  );
}

/** The timeline's items, without the last message when it is the final one shown apart. */
function shownItems(items: readonly TimelineItem[], lastMessage: string | null): readonly TimelineItem[] {
  const last = items.at(-1);
  if (lastMessage !== null && last?.kind === "message" && last.text.trim() === lastMessage.trim()) {
    return items.slice(0, -1);
  }
  return items;
}

/**
 * The selected subagent in the Subagents tab (TECHNICAL.md §3.5 Agents, UI): a read-only, live view
 * of its work — a header (type, description, status, time, worktree, stall/silent warning) and its
 * timeline (prompt, messages as Markdown, tool calls with folded results), its final message
 * highlighted once it finishes. Follows the newest lines until the user scrolls up ("Jump to
 * latest" goes back).
 */
export function SubagentView({ run, onClose, root, onOpenFile, RequestNotice }: SubagentViewProps) {
  const { t } = useTranslation();
  const { status, timeline } = useAgentTranscript(run.sessionId, run.id, run.hasTranscript);
  const items = useMemo(() => shownItems(timeline.items, run.lastMessage), [timeline.items, run.lastMessage]);
  const finalId = useId();
  const name = agentLabel(t, run);
  const target = useMemo(() => ({ root, onOpenFile }), [root, onOpenFile]);
  const { ref, following, onScroll, jumpToLatest, stick } = useStickToBottom<HTMLDivElement>(
    `${timeline.entryCount}:${run.lastMessage ?? ""}`,
  );

  return (
    <div data-subagent-view={run.id} className="flex min-h-0 flex-1 flex-col gap-2 text-xs">
      <SubagentHeader run={run} onClose={onClose} RequestNotice={RequestNotice} />
      <div className="relative min-h-0 flex-1">
        <div
          ref={ref}
          role="log"
          aria-label={t("agents.view.timeline", { name })}
          tabIndex={0}
          onScroll={onScroll}
          className="h-full overflow-y-auto pr-1 outline-none"
        >
          <SubagentTimeline
            label={t("agents.view.timeline", { name })}
            items={items}
            target={target}
            scroller={ref}
            onResize={stick}
          />
          <TranscriptNotice status={status} empty={timeline.entryCount === 0} />
          {run.lastMessage && (
            <section
              aria-labelledby={finalId}
              className={cn(
                "mt-3 rounded-md border px-3 py-2",
                run.status.state === "failed" ? "border-destructive/60 bg-destructive/5" : "border-success/60 bg-success/5",
              )}
            >
              <h3 id={finalId} className="mb-1 text-xs font-semibold text-foreground">
                {t("agents.view.finalMessage")}
              </h3>
              <TimelineMarkdown text={run.lastMessage} target={target} />
            </section>
          )}
        </div>
        {!following && (
          <Button
            size="xs"
            variant="secondary"
            onClick={jumpToLatest}
            className="absolute right-2 bottom-2 shadow-md"
          >
            <ArrowDown aria-hidden />
            {t("agents.view.jumpToLatest")}
          </Button>
        )}
      </div>
    </div>
  );
}
