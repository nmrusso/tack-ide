import { ArrowLeft } from "lucide-react";
import { useLayoutEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import type { WorkContext } from "@/features/projects";
import { contextId, usePullsViewStore } from "@/features/pulls/ui/stores/pullsViewStore";
import { Button } from "@/shared/ui/atoms/button";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";
import { PullRequestDetail } from "./PullRequestDetail";
import { PullRequestList } from "./PullRequestList";
import { RefreshPullRequest } from "./RefreshPullRequest";
import { usePullRequest } from "../hooks/usePullRequest";

function ContextPullRequests({ context }: { context: WorkContext }) {
  const { t } = useTranslation();
  const current = usePullRequest(context.projectId, context.cwd);
  const { root, lookup, view } = current;
  const isListed = usePullsViewStore((s) => s.listedFor === contextId(context));
  const isLoading = lookup === undefined || lookup.state === "loading";
  const showsDetail = !isListed && root !== null && (isLoading || (view?.status ?? null) !== null);

  const panelRef = useRef<HTMLDivElement>(null);
  const backRef = useRef<HTMLButtonElement>(null);
  const shownRef = useRef(showsDetail);
  // Going from one to the other removes what was pressed: the keyboard goes on beside it, unless it
  // went to the terminal of the session the row selected.
  useLayoutEffect(() => {
    if (shownRef.current === showsDetail) return;
    shownRef.current = showsDetail;
    if (document.activeElement !== document.body) return;
    const row = panelRef.current?.querySelector<HTMLElement>("[data-pull-request] [aria-current=true]");
    (showsDetail ? backRef.current : (row ?? panelRef.current))?.focus();
  }, [showsDetail]);

  return (
    <div ref={panelRef} tabIndex={-1} className="outline-none">
      {showsDetail ? (
        <div className="flex flex-col gap-2 text-xs">
          <div className="flex items-center justify-between">
            <Button
              ref={backRef}
              variant="ghost"
              size="xs"
              onClick={() => {
                usePullsViewStore.getState().showList(context);
              }}
              className="-ml-1.5 text-muted-foreground hover:text-foreground"
            >
              <ArrowLeft aria-hidden />
              {t("pulls.detail.back")}
            </Button>
            <RefreshPullRequest root={root} />
          </div>
          {view?.status ? (
            <PullRequestDetail key={view.status.url} projectId={context.projectId} root={root} pull={view} status={view.status} />
          ) : (
            <PanelStatus state="loading">{t("pulls.detail.loading")}</PanelStatus>
          )}
        </div>
      ) : (
        <PullRequestList context={context} current={current} />
      )}
    </div>
  );
}

/**
 * Content of the right panel's PRs tab (TECHNICAL.md §3.5 Pull requests): the pull request of the work
 * context (the selected session's or subagent's), or the list of the project's: when the context has
 * none, or the user went back to it. Selecting another session or subagent shows its own.
 */
export function PullRequestsPanel({ context }: { context: WorkContext | null }) {
  const { t } = useTranslation();
  if (context === null) return <PanelStatus state="empty">{t("pulls.panel.noProject")}</PanelStatus>;
  return <ContextPullRequests context={context} />;
}
