import { CircleAlert, MessageSquare } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { attentionReasons, type AttentionReason } from "@/features/pulls/domain/pullRequestOrder";
import type { PullRequestStatus } from "@/features/pulls/domain/types";
import { SectionHeading } from "@/shared/ui/atoms/section-heading";
import { CheckIcon, ReviewIcon } from "./PullRequestIcons";

/** What an open pull request needs of the user, one line each; nothing when it needs nothing. */
export function PullRequestNeeds({ status }: { status: PullRequestStatus }) {
  const { t } = useTranslation();
  const reasons = attentionReasons(status);
  if (status.state !== "open" || reasons.length === 0) return null;

  const failing = status.checks.filter((check) => check.state === "failing").map((check) => check.name);
  const lines: Record<AttentionReason, { icon: ReactNode; text: string }> = {
    checks: {
      icon: <CheckIcon state="failing" />,
      text: t("pulls.detail.failingChecks", { count: status.checksSummary.failing, names: failing.join(", ") }),
    },
    threads: {
      icon: <MessageSquare aria-hidden className="size-3 shrink-0 text-warning" />,
      text: t("pulls.threads", { count: status.unresolvedThreads ?? 0 }),
    },
    conflicts: {
      icon: <CircleAlert aria-hidden className="size-3 shrink-0 text-destructive" />,
      text: t("pulls.mergeable.conflicting", { base: status.baseBranch }),
    },
    review: { icon: <ReviewIcon decision="changesRequested" />, text: t("pulls.review.changesRequested") },
  };
  const title = t("pulls.panel.groups.attention");
  return (
    <div className="flex flex-col gap-1">
      <SectionHeading tone="amber" count={reasons.length} className="tracking-normal normal-case">
        {title}
      </SectionHeading>
      <ul aria-label={title} className="flex flex-col gap-0.5">
        {reasons.map((reason) => (
          <li key={reason} className="flex min-w-0 items-start gap-1.5 px-1 [&>svg]:mt-0.5">
            {lines[reason].icon}
            <span className="min-w-0 break-words">{lines[reason].text}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
