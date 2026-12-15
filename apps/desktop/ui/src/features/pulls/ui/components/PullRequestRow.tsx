import { Bot, ExternalLink as ExternalLinkIcon, SquareTerminal } from "lucide-react";
import { useTranslation } from "react-i18next";
import { agentLabel, showSession, showSubagent, useAgentsStore } from "@/features/agents";
import type { PullRequestEntry, PullRequestWorker } from "@/features/pulls/domain/projectPullRequests";
import type { PullRequestStatus } from "@/features/pulls/domain/types";
import { showPullRequest } from "@/features/pulls/ui/actions/showPullRequest";
import { sessionLabel, useSessionsStore } from "@/features/sessions";
import { openExternal } from "@/shared/adapters/opener";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { checksSummaryText, isOpen, shownState } from "../../domain/describePullRequest";
import { CopyPullRequestLink } from "./CopyPullRequestLink";
import { CheckIcon, PullStateIcon, ReviewIcon } from "./PullRequestIcons";

/** As a click on the worker's sidebar row, with this tab in front: every tab follows to its worktree, this one to its pull request. */
function goTo({ sessionId, agentId }: PullRequestWorker): void {
  if (agentId === null) showSession(sessionId);
  else showSubagent(sessionId, agentId);
  showPullRequest();
}

/** Who works on it: the subagent by its description first (a narrow row cuts the end), and the session. */
function WorkerName({ worker }: { worker: PullRequestWorker }) {
  const { t } = useTranslation();
  const session = useSessionsStore((s) => s.sessions.find((x) => x.id === worker.sessionId));
  const run = useAgentsStore((s) => s.runs[worker.sessionId]?.find((x) => x.id === worker.agentId));
  const sessionName = session ? sessionLabel(t, session) : "";
  const name = run
    ? t(worker.isActive ? "pulls.panel.subagent" : "pulls.panel.endedSubagent", { session: sessionName, agent: agentLabel(t, run) })
    : sessionName;
  const Icon = run ? Bot : SquareTerminal;
  return (
    <span title={name} className="flex min-w-0 items-center gap-1">
      <Icon aria-hidden className="size-3 shrink-0" />
      <span className="min-w-0 truncate">{name}</span>
    </span>
  );
}

/** Its state, its checks and what is left of its review, each as an icon and words or words alone. */
function Facts({ status }: { status: PullRequestStatus }) {
  const { t, i18n } = useTranslation();
  const state = t(`pulls.state.${shownState(status)}`);
  if (!isOpen(status)) return <span>{state}</span>;
  return (
    <span className="flex flex-wrap items-center gap-x-2">
      <span>{state}</span>
      <span className="inline-flex items-center gap-1">
        <CheckIcon state={status.checksSummary.state} />
        {checksSummaryText(t, i18n.language, status.checksSummary)}
      </span>
      {status.reviewDecision && (
        <span className="inline-flex items-center gap-1">
          <ReviewIcon decision={status.reviewDecision} />
          {t(`pulls.review.${status.reviewDecision}`)}
        </span>
      )}
      {status.unresolvedThreads !== null && status.unresolvedThreads > 0 && (
        <span className="text-warning">{t("pulls.threads", { count: status.unresolvedThreads })}</span>
      )}
      {status.mergeable === "conflicting" && (
        <span className="text-destructive">{t("pulls.mergeable.conflicting", { base: status.baseBranch })}</span>
      )}
    </span>
  );
}

const FOCUS = "outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50";

/**
 * One pull request of the PRs tab: number, title, state, checks, review, threads, conflicts and who
 * works on it. The row selects that session or subagent and shows its pull request; the others on the branch have a button each.
 * Its end copies its address and opens it in the browser.
 */
export function PullRequestRow({ entry }: { entry: PullRequestEntry }) {
  const { t } = useTranslation();
  const { status, worker, others } = entry;
  const activeId = useSessionsStore((s) => s.activeId);
  const selected = useAgentsStore((s) => s.selected);
  const isShown = ({ sessionId, agentId }: PullRequestWorker) =>
    sessionId === activeId && agentId === (selected?.sessionId === sessionId ? selected.agentId : null);
  const openLabel = t("pulls.panel.open", { number: status.number });
  const settled = !isOpen(status);

  return (
    <li
      data-pull-request={status.number}
      data-state={shownState(status)}
      className="flex min-w-0 flex-col rounded-md text-xs text-muted-foreground hover:bg-accent/50 has-[[aria-current=true]]:bg-accent"
    >
      <div className="flex min-w-0 items-start">
        <button
          type="button"
          aria-current={isShown(worker) ? "true" : undefined}
          onClick={() => {
            goTo(worker);
          }}
          className={cn("flex min-w-0 flex-1 items-start gap-1.5 rounded-md px-1.5 py-1 text-left", FOCUS)}
        >
          <PullStateIcon state={shownState(status)} className="mt-0.5" />
          <span className="flex min-w-0 flex-1 flex-col gap-0.5">
            <span
              title={status.title}
              className={cn("line-clamp-2 break-words", settled ? "text-muted-foreground" : "font-medium text-foreground")}
            >
              {t("pulls.detail.title", { number: status.number, title: status.title })}
            </span>
            <Facts status={status} />
            <WorkerName worker={worker} />
          </span>
        </button>
        <span className="flex shrink-0 items-center pt-0.5 pr-0.5">
          <CopyPullRequestLink status={status} />
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={openLabel}
            title={openLabel}
            onClick={() => void openExternal(status.url)}
            className="text-muted-foreground hover:text-foreground"
          >
            <ExternalLinkIcon aria-hidden />
          </Button>
        </span>
      </div>
      {others.length > 0 && (
        <ul aria-label={t("pulls.panel.others")} className="flex min-w-0 flex-col pb-1 pl-6">
          {others.map((other) => (
            <li key={`${other.sessionId} ${other.agentId ?? ""}`} className="flex min-w-0">
              <button
                type="button"
                aria-current={isShown(other) ? "true" : undefined}
                onClick={() => {
                  goTo(other);
                }}
                className={cn("flex min-w-0 rounded-sm text-left hover:text-foreground aria-[current=true]:text-foreground", FOCUS)}
              >
                <WorkerName worker={other} />
              </button>
            </li>
          ))}
        </ul>
      )}
    </li>
  );
}
