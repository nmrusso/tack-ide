import { TriangleAlert } from "lucide-react";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { WorktreeChangesView_Serialize } from "@/bindings";
import { isOnBaseBranch } from "@/features/changes/domain/changeSets";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { onBranchDiff, uncommittedDiff } from "@/features/changes/domain/diffSources";
import { PathText } from "@/shared/ui/atoms/path-text";
import { SectionHeading } from "@/shared/ui/atoms/section-heading";
import { ChangesStatusMessage } from "./ChangesStatusMessage";
import { FileChangeList } from "./FileChangeList";

function WorktreeGroup({ entry, atRisk }: { entry: WorktreeChangesView_Serialize; atRisk: ReadonlySet<string> }) {
  const { t } = useTranslation();
  const { worktree, changes } = entry;
  return (
    <li aria-label={worktree.root} className="flex flex-col gap-2 rounded-md border border-border p-2">
      <div className="flex min-w-0 flex-col">
        <span className="flex items-center gap-2 text-xs font-semibold">
          <span className="truncate">{worktree.branch ?? t("changes.overview.detached")}</span>
          {worktree.main && (
            <span className="shrink-0 font-normal text-muted-foreground">{t("changes.overview.primary")}</span>
          )}
        </span>
        <code className="flex min-w-0 text-xs text-muted-foreground">
          <PathText path={worktree.root} className="font-mono" />
        </code>
      </div>
      {changes === null ? (
        <p className="text-xs text-muted-foreground">{t("changes.overview.unavailable")}</p>
      ) : (
        <>
          <FileChangeList
            title={t("changes.groups.uncommitted")}
            tone="amber"
            files={changes.uncommitted}
            sourceOf={(file) => uncommittedDiff(changes, file)}
            atRisk={atRisk}
          />
          {!isOnBaseBranch(changes) && (
            <FileChangeList
              title={t("changes.groups.onBranch")}
              tone="blue"
              files={changes.onBranch}
              sourceOf={(file) => onBranchDiff(changes, file)}
              atRisk={atRisk}
            />
          )}
        </>
      )}
    </li>
  );
}

/** Every worktree of the repository with its changes; files changed in two or more are at risk. */
export function RepositoryOverview() {
  const { t } = useTranslation();
  const overview = useChangesStore((s) => s.overview);
  const status = useChangesStore((s) => s.overviewStatus);
  const error = useChangesStore((s) => s.overviewError);
  const atRisk = useMemo(() => new Set(overview?.atRiskFiles.map((f) => f.path)), [overview]);

  if (!overview) {
    return (
      <ChangesStatusMessage
        status={status}
        error={error}
        onRetry={() => void useChangesStore.getState().loadOverview()}
      />
    );
  }

  return (
    <div className="flex flex-col gap-3">
      <section className="flex flex-col gap-1">
        <SectionHeading tone="rose">{t("changes.overview.atRiskTitle")}</SectionHeading>
        {overview.atRiskFiles.length === 0 ? (
          <p className="text-xs text-muted-foreground">{t("changes.overview.noneAtRisk")}</p>
        ) : (
          <>
            <p className="text-xs text-muted-foreground">{t("changes.overview.atRiskHelp")}</p>
            <ul aria-label={t("changes.overview.atRiskTitle")} data-zebra="" className="flex flex-col">
              {overview.atRiskFiles.map((file) => (
                <li
                  key={file.path}
                  title={file.worktrees.join("\n")}
                  className="flex items-center gap-2 px-1.5 py-0.5 text-xs"
                >
                  <TriangleAlert aria-hidden className="size-3.5 shrink-0 text-warning" />
                  <PathText path={file.path} title={[file.path, ...file.worktrees].join("\n")} className="flex-1 font-mono" />
                  <span className="shrink-0 text-muted-foreground">
                    {t("changes.overview.atRiskIn", { count: file.worktrees.length })}
                  </span>
                </li>
              ))}
            </ul>
          </>
        )}
      </section>
      <ul aria-label={t("changes.overview.label")} className="flex flex-col gap-2">
        {overview.worktrees.map((entry) => (
          <WorktreeGroup key={entry.worktree.root} entry={entry} atRisk={atRisk} />
        ))}
      </ul>
    </div>
  );
}
