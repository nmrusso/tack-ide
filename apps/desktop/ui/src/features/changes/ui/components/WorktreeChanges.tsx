import { Pencil } from "lucide-react";
import { useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ChangeSetView_Serialize } from "@/bindings";
import { isOnBaseBranch } from "@/features/changes/domain/changeSets";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { onBranchDiff, uncommittedDiff } from "@/features/changes/domain/diffSources";
import { Button } from "@/shared/ui/atoms/button";
import { BaseBranchForm } from "./BaseBranchForm";
import { ChangesStatusMessage } from "./ChangesStatusMessage";
import { FileChangeList } from "./FileChangeList";

/** What the branch is compared against, in one line; its button opens the field to change it. */
function BranchLine({ changes }: { changes: ChangeSetView_Serialize }) {
  const { t } = useTranslation();
  const [editing, setEditing] = useState(false);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const formId = useId();
  const { branch, base, root } = changes;
  const text =
    branch === null
      ? t("changes.branch.detached")
      : isOnBaseBranch(changes)
        ? t("changes.branch.isBase", { base })
        : t("changes.branch.current", { branch, base });
  return (
    <div className="flex flex-col gap-1">
      <div className="flex min-w-0 items-center gap-1 text-xs text-muted-foreground">
        <p className="min-w-0 truncate" title={`${text}\n${root}`}>
          {text}
        </p>
        <Button
          ref={buttonRef}
          variant="ghost"
          size="icon-xs"
          aria-label={t("changes.base.change")}
          title={t("changes.base.change")}
          aria-expanded={editing}
          aria-controls={editing ? formId : undefined}
          onClick={() => {
            // What the last try failed with is not about this one.
            useChangesStore.setState({ baseBranchError: null });
            setEditing(!editing);
          }}
          className="-my-0.5 size-5"
        >
          <Pencil aria-hidden />
        </Button>
      </div>
      {editing && (
        <div id={formId}>
          <BaseBranchForm
            key={base}
            current={base}
            onDone={() => {
              setEditing(false);
              buttonRef.current?.focus();
            }}
          />
        </div>
      )}
    </div>
  );
}

/**
 * The worktree's changes: uncommitted, and on the branch against its base. On the base branch
 * itself there is no branch to compare: a hint says so instead of "main vs main".
 */
export function WorktreeChanges() {
  const { t } = useTranslation();
  const changes = useChangesStore((s) => s.changes);
  const status = useChangesStore((s) => s.changesStatus);
  const error = useChangesStore((s) => s.changesError);

  if (!changes) {
    return (
      <ChangesStatusMessage
        status={status}
        error={error}
        onRetry={() => void useChangesStore.getState().loadChanges()}
      />
    );
  }

  const onBase = isOnBaseBranch(changes);
  return (
    <div className="flex flex-col gap-2">
      <BranchLine key={changes.root} changes={changes} />
      <FileChangeList
        title={t("changes.groups.uncommitted")}
        tone="amber"
        files={changes.uncommitted}
        sourceOf={(file) => uncommittedDiff(changes, file)}
      />
      {!onBase && (
        <FileChangeList
          title={t("changes.groups.onBranch")}
          tone="blue"
          files={changes.onBranch}
          sourceOf={(file) => onBranchDiff(changes, file)}
        />
      )}
      {!onBase && changes.mergeBase === null && (
        <p className="text-xs text-muted-foreground">{t("changes.branch.baseMissing", { base: changes.base })}</p>
      )}
    </div>
  );
}
