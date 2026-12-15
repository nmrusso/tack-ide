import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { ChangesErrorMessage, FileChangeList, pushedDiff } from "@/features/changes";
import type { PullRequest, PullRequestStatus } from "@/features/pulls/domain/types";
import { Notice } from "@/shared/ui/molecules/notice";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";
import { isOpen, localCommitsText } from "../../domain/describePullRequest";
import { usePushedFiles } from "../hooks/usePushedFiles";

const GIT_FETCH = "git fetch";

/** Something about the files that only fetching mends: the app fetches nothing by itself. */
function FetchNote({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  return (
    <Notice role="note" tone="warning">
      <span>
        {children} {t("pulls.files.fetchBefore")}{" "}
        <code className="rounded-sm bg-muted px-1 font-mono text-foreground">{GIT_FETCH}</code> {t("pulls.files.fetchAfter")}
      </span>
    </Notice>
  );
}

interface PullRequestFilesProps {
  projectId: string;
  /** The worktree whose branch it is. */
  root: string;
  repo: PullRequest["repo"];
  status: PullRequestStatus;
}

/**
 * The files of a pull request as pushed: what its branch changed since it left its base, both as this
 * repository last pushed or fetched them, each opening its diff as in Changes. It says when GitHub has
 * commits that are not here, and what is here that was not pushed; never the working tree's changes.
 */
export function PullRequestFiles({ projectId, root, repo, status }: PullRequestFilesProps) {
  const { t, i18n } = useTranslation();
  const { directory, pushed } = usePushedFiles(projectId, root, repo, status);
  const view = pushed?.view;

  if (pushed?.error) {
    return <ChangesErrorMessage reason={pushed.error} directories={[directory]} onRetry={pushed.reload} />;
  }
  if (!view) return <PanelStatus state="loading">{t("pulls.files.loading")}</PanelStatus>;
  if (view.head === null) {
    return isOpen(status) ? (
      <FetchNote>{t("pulls.files.noBranch", { branch: status.headBranch })}</FetchNote>
    ) : (
      <PanelStatus state="empty">{t("pulls.files.branchGone", { branch: status.headBranch })}</PanelStatus>
    );
  }
  if (view.mergeBase === null) return <FetchNote>{t("pulls.files.noBase", { base: status.baseBranch })}</FetchNote>;
  // Merged with its commits kept: the branch left its base nowhere but at its own end.
  if (status.state === "merged" && view.mergeBase === view.head) {
    return <PanelStatus state="empty">{t("pulls.files.inBase", { base: status.baseBranch })}</PanelStatus>;
  }

  const local = localCommitsText(t, i18n.language, view);
  return (
    <div className="flex flex-col gap-1">
      {view.isOutdated && <FetchNote>{t("pulls.files.outdated")}</FetchNote>}
      <FileChangeList
        title={t(view.isOutdated ? "pulls.files.titleOutdated" : "pulls.files.title")}
        tone="blue"
        files={view.files}
        sourceOf={(file) => pushedDiff(view, file)}
      />
      {local !== null && isOpen(status) && <p className="text-muted-foreground">{t("pulls.files.local", { commits: local })}</p>}
    </div>
  );
}
