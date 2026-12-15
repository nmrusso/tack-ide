import { RefreshCw } from "lucide-react";
import { useEffect, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { ChangesView } from "@/features/changes/domain/types";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import type { WorkContext } from "@/features/projects";
import { useCompactLabels } from "@/shared/hooks/useCompactLabels";
import { PartBoundary, useAppearanceStore } from "@/features/layout";
import { Button } from "@/shared/ui/atoms/button";
import { NO_CHANGES_SLOTS, type ChangesSlots } from "./changesSlots";
import { RepositoryOverview } from "./RepositoryOverview";
import { useChangesEvents } from "../hooks/useChangesEvents";
import { WorktreeChanges } from "./WorktreeChanges";
import { WorktreeCompare } from "./WorktreeCompare";

const VIEWS: readonly ChangesView[] = ["worktree", "overview", "compare"];

/**
 * This worktree | All worktrees | Compare. Where the names do not fit (Settings → Appearance,
 * "Compact panel tabs": Auto, or On) they shorten to This | All | Compare, the full name staying the
 * accessible label and tooltip.
 */
function ChangesToolbar() {
  const { t } = useTranslation();
  const current = useChangesStore((s) => s.view);
  const setView = useChangesStore((s) => s.setView);
  const busy = useChangesStore((s) => s.changesStatus === "loading" || s.overviewStatus === "loading");
  const { compact, containerRef, measureRef } = useCompactLabels(useAppearanceStore((s) => s.compactPanelTabs));

  return (
    <div className="flex items-center gap-1">
      <div ref={containerRef} role="group" aria-label={t("changes.panel.views.label")} className="relative flex min-w-0 flex-1 flex-wrap gap-0.5">
        {VIEWS.map((view) => {
          const label = t(`changes.panel.views.${view}`);
          return (
            <Button
              key={view}
              variant={current === view ? "secondary" : "ghost"}
              size="xs"
              aria-pressed={current === view}
              aria-label={compact ? label : undefined}
              title={compact ? label : undefined}
              onClick={() => {
                setView(view);
              }}
            >
              {compact ? t(`changes.panel.views.short.${view}`) : label}
            </Button>
          );
        })}
        {/* The full names at their natural width: they shorten when these do not fit. */}
        <div ref={measureRef} aria-hidden className="pointer-events-none invisible absolute top-0 left-0 flex w-max gap-0.5 text-xs font-medium whitespace-nowrap">
          {VIEWS.map((view) => (
            <span key={view} className="px-2">
              {t(`changes.panel.views.${view}`)}
            </span>
          ))}
        </div>
      </div>
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={t("changes.panel.refresh")}
        title={t("changes.panel.refresh")}
        onClick={() => void useChangesStore.getState().refresh()}
      >
        <RefreshCw aria-hidden className={busy ? "animate-spin" : undefined} />
      </Button>
    </div>
  );
}

interface ChangesPanelProps {
  /** The work context the panel shows (the workbench passes it; `null` with no project open). */
  context: WorkContext | null;
  /** The work context selector, in the panel's header. */
  contextSelector?: ReactNode;
  /** What the workbench adds above the lists (the pull request's line, the review of the worktree shown). */
  slots?: ChangesSlots;
}

/**
 * Content of the right panel's Changes tab: the changes of the work context (the context selector in
 * its header: Auto follows where the active session works; else the active project's root), every worktree of its repository, or two worktrees compared.
 * Switching sessions switches it at once. Selecting a file opens its diff in a pane beside the focused
 * one. The files are what the tab is for: what sits above them (the pull request of the context's
 * branch, the review of the worktree shown, the base branch) takes one line each.
 */
export function ChangesPanel({ context, contextSelector, slots = NO_CHANGES_SLOTS }: ChangesPanelProps) {
  const { t } = useTranslation();
  const directory = context?.cwd ?? null;
  const view = useChangesStore((s) => s.view);
  const { Review, PullRequest } = slots;
  // The review is of the worktree shown (its root, as the changes report it).
  const reviewRoot = useChangesStore((s) => s.changes?.root ?? null);
  const changes = useChangesStore((s) => s.changes);
  useChangesEvents();

  useEffect(() => {
    useChangesStore.getState().show(directory);
  }, [directory]);

  if (context === null || directory === null) {
    return <p className="text-xs text-muted-foreground">{t("changes.panel.noProject")}</p>;
  }

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex justify-end empty:hidden">{contextSelector}</div>
      <ChangesToolbar />
      {PullRequest && (
        <PartBoundary part="part" resetKeys={[context.projectId, directory]}>
          <PullRequest projectId={context.projectId} directory={directory} />
        </PartBoundary>
      )}
      {reviewRoot !== null && Review && (
        <PartBoundary part="part" resetKeys={[reviewRoot]}>
          <Review worktreePath={reviewRoot} />
        </PartBoundary>
      )}
      <PartBoundary part="part" resetKeys={[changes, view]}>
        {view === "worktree" && <WorktreeChanges />}
        {view === "overview" && <RepositoryOverview />}
        {view === "compare" && <WorktreeCompare />}
      </PartBoundary>
    </div>
  );
}
