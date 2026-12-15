import { GitPullRequest } from "lucide-react";
import { useTranslation } from "react-i18next";
import { cn } from "@/shared/lib/utils";
import { Badge } from "@/shared/ui/atoms/badge";
import { isOpen, pullRequestTooltip, shownState } from "../../domain/describePullRequest";
import { CheckIcon, PullStateIcon, ReviewIcon } from "./PullRequestIcons";
import { usePullRequest } from "../hooks/usePullRequest";

/** The icon's tone (`data-tone`) for an open pull request without checks. */
const NO_CHECKS = "none";

const NUMBER_TONE = {
  open: "text-foreground/80",
  draft: "text-muted-foreground",
  merged: "text-violet-500",
  closed: "text-muted-foreground line-through",
} as const;

interface PullRequestBadgeProps {
  projectId: string | null | undefined;
  /** Where the row's work happens (its active worktree, else its folder). */
  path: string | null | undefined;
  className?: string;
}

/**
 * A row's pull request at a glance (sidebar session and subagent rows): one icon — for an open one
 * colored by its CI (failing / pending / passing; a plain pull request icon without checks), for a
 * merged or closed one its state — and `#N`, always readable, then a mark when its review approved it
 * or asked for changes. On a narrow row that mark is all that gives way: it wraps out of the badge's
 * one-line box. The tooltip (and accessible name) says it all in words. Not a control: on hover the
 * row's end is its Close button; the details are in the PRs tab once the row is selected, with
 * the list of them all. Nothing while not known, on the default branch, without a pull request or while
 * GitHub cannot be asked.
 */
export function PullRequestBadge({ projectId, path, className }: PullRequestBadgeProps) {
  const { t, i18n } = useTranslation();
  const { view } = usePullRequest(projectId, path);
  const status = view?.status;
  if (!status) return null;
  const state = shownState(status);
  const open = isOpen(status);
  const checks = status.checksSummary.state;
  // A review still missing is most of them: only a decision is marked.
  const reviewed = open && status.reviewDecision !== "reviewRequired" ? status.reviewDecision : null;
  const label = pullRequestTooltip(t, i18n.language, status);
  return (
    <Badge
      size="xs"
      role="img"
      aria-label={label}
      title={label}
      data-state={state}
      data-checks={open ? checks : undefined}
      data-review={open ? (status.reviewDecision ?? undefined) : undefined}
      className={cn(
        // One line high and wrapping, never narrower than the icon and `#N` (its longest part): the
        // review mark drops out of view when the row has no room for it.
        "flex h-4 max-w-fit min-w-min shrink-[10] flex-wrap content-start gap-x-0.5 gap-y-4 overflow-hidden px-0.5 font-mono",
        className,
      )}
    >
      <span className="inline-flex shrink-0 items-center gap-0.5 whitespace-nowrap">
        {!open ? (
          <PullStateIcon state={state} />
        ) : checks === "none" ? (
          <GitPullRequest aria-hidden data-tone={NO_CHECKS} className="size-3 shrink-0 text-muted-foreground" />
        ) : (
          <CheckIcon state={checks} />
        )}
        <span className={NUMBER_TONE[state]}>{t("pulls.badge.number", { number: status.number })}</span>
      </span>
      {reviewed && (
        <span data-collapsible="" className="inline-flex h-4 items-center">
          <ReviewIcon decision={reviewed} />
        </span>
      )}
    </Badge>
  );
}
