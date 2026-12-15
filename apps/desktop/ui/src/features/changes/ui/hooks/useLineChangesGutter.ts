import { useEffect, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import type { EditedFile, EditorContribution } from "@/features/files";
import { lineChangesGutter, setLineChanges } from "../../adapters/lineChangesGutter";
import { useLineChanges } from "./useLineChanges";

/**
 * The code editor's gutter of the lines that differ from `HEAD` (refreshed on save and on outside
 * changes); clicking a mark opens the file's diff. What changes plugs into an editor (the workbench
 * puts it in the editor's slots).
 */
export function useLineChangesGutter({ root, path, version, view }: EditedFile): EditorContribution {
  const { t } = useTranslation();
  const { hunks, worktreePath } = useLineChanges(root, path, version);
  const labels = useMemo(
    () => ({
      added: t("changes.gutter.added"),
      modified: t("changes.gutter.modified"),
      deleted: t("changes.gutter.deleted"),
    }),
    [t],
  );
  const extensions = useMemo(
    () => [
      lineChangesGutter({
        labels,
        onOpen: () => {
          if (worktreePath !== null) void useChangesStore.getState().openFileDiff(root, worktreePath);
        },
      }),
    ],
    [labels, root, worktreePath],
  );

  useEffect(() => {
    view?.dispatch({ effects: setLineChanges.of(hunks) });
  }, [view, hunks]);

  return { extensions, panel: null };
}
