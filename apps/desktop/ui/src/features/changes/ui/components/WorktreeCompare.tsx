import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { WorktreeView_Serialize } from "@/bindings";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { committedDiff, onDiskDiff } from "@/features/changes/domain/diffSources";
import { Button } from "@/shared/ui/atoms/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { ChangesErrorMessage } from "./ChangesErrorMessage";
import { ChangesStatusMessage } from "./ChangesStatusMessage";
import { FileChangeList } from "./FileChangeList";

function WorktreePicker({
  side,
  label,
  value,
  worktrees,
}: {
  side: "left" | "right";
  label: string;
  value: string | null;
  worktrees: readonly WorktreeView_Serialize[];
}) {
  const { t } = useTranslation();
  const id = useId();
  return (
    <div className="flex flex-col gap-1">
      <label htmlFor={id} className="text-xs text-muted-foreground">
        {label}
      </label>
      <Select
        value={value ?? ""}
        onValueChange={(root) => {
          useChangesStore.getState().pickCompare(side, root);
        }}
      >
        <SelectTrigger id={id} size="sm">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {worktrees.map((w) => (
            <SelectItem key={w.root} value={w.root} className="text-xs">
              {t("changes.compare.option", { branch: w.branch ?? t("changes.overview.detached"), root: w.root })}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}

function ComparisonResult() {
  const { t } = useTranslation();
  const comparison = useChangesStore((s) => s.comparison);
  const error = useChangesStore((s) => s.comparisonError);
  const left = useChangesStore((s) => s.compareLeft);
  const right = useChangesStore((s) => s.compareRight);

  if (error && left !== null && right !== null) {
    return <ChangesErrorMessage reason={error} directories={[left, right]} onRetry={() => void useChangesStore.getState().compare()} />;
  }
  if (!comparison) return null;
  if (comparison.committed.length === 0 && comparison.uncommitted.length === 0) {
    return <p className="text-xs text-muted-foreground">{t("changes.compare.identical")}</p>;
  }
  return (
    <>
      <FileChangeList
        title={t("changes.groups.committed")}
        tone="blue"
        files={comparison.committed}
        sourceOf={(file) => committedDiff(comparison, file)}
      />
      <FileChangeList
        title={t("changes.groups.onDisk")}
        tone="amber"
        files={comparison.uncommitted}
        sourceOf={(file) => onDiskDiff(comparison, file)}
      />
    </>
  );
}

/** Two worktrees of the repository compared: committed (their heads) and on disk. */
export function WorktreeCompare() {
  const { t } = useTranslation();
  const overview = useChangesStore((s) => s.overview);
  const status = useChangesStore((s) => s.overviewStatus);
  const error = useChangesStore((s) => s.overviewError);
  const left = useChangesStore((s) => s.compareLeft);
  const right = useChangesStore((s) => s.compareRight);
  const comparing = useChangesStore((s) => s.comparisonStatus === "loading");

  if (!overview) {
    return (
      <ChangesStatusMessage
        status={status}
        error={error}
        onRetry={() => void useChangesStore.getState().loadOverview()}
      />
    );
  }
  const worktrees = overview.worktrees.filter((w) => w.worktree.available).map((w) => w.worktree);
  if (worktrees.length < 2) {
    return <p className="text-xs text-muted-foreground">{t("changes.compare.onlyOne")}</p>;
  }
  const same = left !== null && left === right;

  return (
    <div className="flex flex-col gap-3">
      <form
        className="flex flex-col gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          void useChangesStore.getState().compare();
        }}
      >
        <WorktreePicker side="left" label={t("changes.compare.left")} value={left} worktrees={worktrees} />
        <WorktreePicker side="right" label={t("changes.compare.right")} value={right} worktrees={worktrees} />
        {same && <p className="text-xs text-muted-foreground">{t("changes.compare.same")}</p>}
        <Button type="submit" variant="outline" size="xs" disabled={same || comparing || left === null || right === null}>
          {t("changes.compare.run")}
        </Button>
      </form>
      <ComparisonResult />
    </div>
  );
}
