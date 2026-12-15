import {
  CircleCheck,
  CircleMinus,
  CircleX,
  Clock,
  Eye,
  FileDiff,
  GitMerge,
  GitPullRequest,
  GitPullRequestClosed,
  GitPullRequestDraft,
  UserCheck,
  type LucideIcon,
} from "lucide-react";
import type { CheckState, ChecksState, ReviewDecision } from "@/features/pulls/domain/types";
import { cn } from "@/shared/lib/utils";
import type { PullRequestShownState } from "../../domain/describePullRequest";

const CHECK_ICONS: Record<CheckState, { icon: LucideIcon; className: string }> = {
  failing: { icon: CircleX, className: "text-destructive" },
  pending: { icon: Clock, className: "text-warning" },
  passing: { icon: CircleCheck, className: "text-success" },
  skipped: { icon: CircleMinus, className: "text-muted-foreground" },
};

/** The CI icon of one check, or of the whole (`none`: nothing). Decorative: the text says it. */
export function CheckIcon({ state, className }: { state: CheckState | ChecksState; className?: string }) {
  if (state === "none") return null;
  const { icon: Icon, className: tone } = CHECK_ICONS[state];
  return <Icon aria-hidden data-tone={state} className={cn("size-3 shrink-0", tone, className)} />;
}

const REVIEW_ICONS: Record<ReviewDecision, { icon: LucideIcon; className: string }> = {
  approved: { icon: UserCheck, className: "text-success" },
  changesRequested: { icon: FileDiff, className: "text-warning" },
  reviewRequired: { icon: Eye, className: "text-muted-foreground" },
};

/** The review mark. Decorative: the text says it. */
export function ReviewIcon({ decision, className }: { decision: ReviewDecision; className?: string }) {
  const { icon: Icon, className: tone } = REVIEW_ICONS[decision];
  return <Icon aria-hidden className={cn("size-3 shrink-0", tone, className)} />;
}

const STATE_ICONS: Record<PullRequestShownState, { icon: LucideIcon; className: string }> = {
  open: { icon: GitPullRequest, className: "text-success" },
  draft: { icon: GitPullRequestDraft, className: "text-muted-foreground" },
  merged: { icon: GitMerge, className: "text-violet-500" },
  closed: { icon: GitPullRequestClosed, className: "text-destructive" },
};

/** The pull request's state as an icon. Decorative: the text says it. */
export function PullStateIcon({ state, className }: { state: PullRequestShownState; className?: string }) {
  const { icon: Icon, className: tone } = STATE_ICONS[state];
  return <Icon aria-hidden data-tone={state} className={cn("size-3 shrink-0", tone, className)} />;
}
