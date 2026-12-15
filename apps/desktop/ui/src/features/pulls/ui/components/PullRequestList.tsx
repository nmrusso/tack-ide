import { useTranslation } from "react-i18next";
import type { WorkContext } from "@/features/projects";
import type { PullRequestGroup } from "@/features/pulls/domain/pullRequestOrder";
import { usePullsStore } from "@/features/pulls/ui/stores/pullsStore";
import { SectionHeading, type SectionTone } from "@/shared/ui/atoms/section-heading";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";
import { AvailabilityHint } from "./AvailabilityHint";
import { PullRequestRow } from "./PullRequestRow";
import { RefreshPullRequest } from "./RefreshPullRequest";
import { useProjectPullRequests } from "../hooks/useProjectPullRequests";
import type { PullRequestLookup } from "../hooks/usePullRequest";

const GROUP_TONES: Record<PullRequestGroup, SectionTone> = {
  attention: "amber",
  ready: "green",
  progress: "blue",
  settled: "slate",
};

interface PullRequestListProps {
  context: WorkContext;
  /** What is known about the branch of the context. */
  current: PullRequestLookup;
}

/**
 * The pull requests of every session and subagent of the context's project, the ones that need the user
 * first, then those ready to merge, in progress and settled. Above them, that the context's branch has
 * none yet; under them, why GitHub cannot be asked, or that a worktree could not be read.
 */
export function PullRequestList({ context, current }: PullRequestListProps) {
  const { t } = useTranslation();
  const { groups, isLoading, unavailable, failed } = useProjectPullRequests(context.projectId);
  const { root, lookup, view } = current;
  // The context may be where no session works (the project's folder).
  const hints = new Set([...unavailable, ...(view && view.availability !== "ok" ? [view.availability] : [])]);
  const failure =
    failed ?? (root !== null && lookup?.state === "failed" ? { error: lookup.error ?? "unexpected", paths: [root] } : null);
  const hasNone = root !== null && view?.status === null && view.availability === "ok";
  const isEmpty = groups.length === 0 && hints.size === 0 && failure === null && !hasNone;

  return (
    <div aria-label={t("pulls.panel.label")} role="region" aria-busy={isLoading} className="flex flex-col gap-3 text-xs">
      {hasNone && (
        <div className="flex min-w-0 items-center gap-1 text-muted-foreground">
          <p className="min-w-0 break-words">{t("pulls.panel.none", { branch: view.branch })}</p>
          <RefreshPullRequest root={root} className="-my-0.5 size-5 shrink-0" />
        </div>
      )}
      {groups.map(({ group, entries }) => (
        <div key={group} data-pull-group={group} className="flex flex-col gap-1">
          <SectionHeading tone={GROUP_TONES[group]} count={entries.length} className="tracking-normal normal-case">
            {t(`pulls.panel.groups.${group}`)}
          </SectionHeading>
          <ul aria-label={t(`pulls.panel.groups.${group}`)} className="flex flex-col gap-0.5">
            {entries.map((entry) => (
              <PullRequestRow key={entry.key} entry={entry} />
            ))}
          </ul>
        </div>
      ))}
      {isEmpty && (
        <PanelStatus state={isLoading ? "loading" : "empty"}>{t(isLoading ? "pulls.panel.loading" : "pulls.panel.empty")}</PanelStatus>
      )}
      {[...hints].map((availability) => (
        <AvailabilityHint key={availability} availability={availability} />
      ))}
      {failure && (
        <PanelStatus
          state="error"
          retry={{
            label: t("pulls.panel.retry"),
            onRetry: () => {
              for (const path of failure.paths) void usePullsStore.getState().refresh(path);
            },
          }}
        >
          {t(`pulls.errors.${failure.error}`)}
        </PanelStatus>
      )}
    </div>
  );
}
