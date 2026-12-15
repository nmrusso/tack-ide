import { useTranslation } from "react-i18next";
import type { ContextPullRequestProps } from "@/features/changes";
import type { PullRequest, PullRequestStatus } from "@/features/pulls/domain/types";
import { showPullRequest } from "@/features/pulls/ui/actions/showPullRequest";
import { cn } from "@/shared/lib/utils";
import { checksSummaryText, isOpen, pushStateText, shownState } from "../../domain/describePullRequest";
import { CopyPullRequestLink } from "./CopyPullRequestLink";
import { CheckIcon, PullStateIcon } from "./PullRequestIcons";
import { usePullRequest } from "../hooks/usePullRequest";
import { usePushState } from "../hooks/usePushedFiles";

interface LineProps {
  projectId: string;
  root: string;
  repo: PullRequest["repo"];
  status: PullRequestStatus;
}

function Line({ projectId, root, repo, status }: LineProps) {
  const { t, i18n } = useTranslation();
  const pushed = usePushState(projectId, root, repo, status);
  const open = isOpen(status);
  const state = shownState(status);
  const checks = status.checksSummary.state;
  const pushState = open && pushed ? pushStateText(t, i18n.language, pushed) : null;
  const facts = [t(`pulls.state.${state}`), open && checksSummaryText(t, i18n.language, status.checksSummary), pushState];
  const label = t("pulls.line.open", { number: status.number, facts: facts.filter(Boolean).join(", ") });

  return (
    <div className="flex min-w-0 items-center gap-1 text-xs">
      <button
        type="button"
        aria-label={label}
        title={`${label}\n${status.title}`}
        onClick={showPullRequest}
        className="flex min-w-0 items-center gap-1 rounded-sm py-0.5 text-left outline-none hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50"
      >
        {open && checks !== "none" ? <CheckIcon state={checks} /> : <PullStateIcon state={state} />}
        <span className="shrink-0 font-mono">{t("pulls.badge.number", { number: status.number })}</span>
        <span className={cn("min-w-0 truncate", pushState === null ? "text-muted-foreground" : "text-warning")}>
          {pushState ?? status.title}
        </span>
      </button>
      <CopyPullRequestLink status={status} className="-my-0.5 size-5" />
    </div>
  );
}

/**
 * The pull request of the branch Changes shows, in one line above its files: its checks (or how it
 * ended), its number, and what the branch here and the pushed one do not share, else its title. A click
 * opens it in the PRs tab; a button copies its address. Nothing without one.
 */
export function PullRequestLine({ projectId, directory }: ContextPullRequestProps) {
  const { root, view } = usePullRequest(projectId, directory);
  if (root === null || !view?.status) return null;
  return <Line projectId={projectId} root={root} repo={view.repo} status={view.status} />;
}
