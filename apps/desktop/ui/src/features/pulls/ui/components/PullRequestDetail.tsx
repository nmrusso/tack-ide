import { ExternalLink as ExternalLinkIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { PullRequest, PullRequestStatus } from "@/features/pulls/domain/types";
import { openExternal } from "@/shared/adapters/opener";
import { ExternalLink } from "@/shared/ui/molecules/external-link";
import { isOpen, shownState } from "../../domain/describePullRequest";
import { CopyPullRequestLink } from "./CopyPullRequestLink";
import { PullRequestChecks } from "./PullRequestChecks";
import { PullRequestFiles } from "./PullRequestFiles";
import { PullStateIcon, ReviewIcon } from "./PullRequestIcons";
import { PullRequestNeeds } from "./PullRequestNeeds";

/** Its state, its branches and, while open, where its review and its conflicts stand when they ask for nothing. */
function Facts({ status }: { status: PullRequestStatus }) {
  const { t } = useTranslation();
  const state = shownState(status);
  return (
    <div className="flex min-w-0 flex-wrap items-center gap-x-2.5 gap-y-0.5 text-muted-foreground">
      <span className="inline-flex shrink-0 items-center gap-1 rounded-sm bg-muted px-1 py-px text-[11px] text-foreground">
        <PullStateIcon state={state} />
        {t(`pulls.state.${state}`)}
      </span>
      <span className="min-w-0 font-mono text-[11px] break-all">
        {t("pulls.detail.branches", { head: status.headBranch, base: status.baseBranch })}
      </span>
      {isOpen(status) && status.reviewDecision && status.reviewDecision !== "changesRequested" && (
        <span className="inline-flex items-center gap-1">
          <ReviewIcon decision={status.reviewDecision} />
          {t(`pulls.review.${status.reviewDecision}`)}
        </span>
      )}
      {isOpen(status) && status.mergeable !== "conflicting" && <span>{t(`pulls.mergeable.${status.mergeable}`)}</span>}
    </div>
  );
}

interface PullRequestDetailProps {
  projectId: string;
  /** The worktree whose branch it is. */
  root: string;
  pull: PullRequest;
  status: PullRequestStatus;
}

/**
 * One pull request (TECHNICAL.md §3.5 Pull requests): its title (opens in the browser; a button copies
 * its address), state and branches; what needs the user; its files as pushed; last, its checks.
 */
export function PullRequestDetail({ projectId, root, pull, status }: PullRequestDetailProps) {
  const { t } = useTranslation();
  return (
    <article aria-label={t("pulls.detail.label", { number: status.number })} className="flex flex-col gap-3">
      <div className="flex flex-col gap-1">
        <div className="flex min-w-0 items-start gap-1">
          <ExternalLink href={status.url} onOpen={openExternal} className="min-w-0 text-sm font-medium break-words text-foreground">
            {t("pulls.detail.title", { number: status.number, title: status.title })}
            <ExternalLinkIcon aria-hidden className="ml-1 inline size-3 align-[-1px]" />
          </ExternalLink>
          <CopyPullRequestLink status={status} className="size-5" />
        </div>
        <Facts status={status} />
      </div>
      <PullRequestNeeds status={status} />
      <PullRequestFiles projectId={projectId} root={root} repo={pull.repo} status={status} />
      <PullRequestChecks status={status} />
    </article>
  );
}
