import { useMemo } from "react";
import { useCodeAssist } from "@/features/assist";
import { useLineChangesGutter } from "@/features/changes";
import { OpenUnshownFile } from "@/features/documents";
import type { EditedFile, EditorContribution, EditorSlots } from "@/features/files";
import { ConflictDiff } from "./ConflictDiff";

/** What plugs into a file's editor: the code assistant (`Ctrl+K`), then the gutter of changed lines. */
function useEditorContribution(file: EditedFile): EditorContribution {
  const assist = useCodeAssist(file);
  const gutter = useLineChangesGutter(file);
  const extensions = useMemo(
    () => [...assist.extensions, ...gutter.extensions],
    [assist.extensions, gutter.extensions],
  );
  return { extensions, panel: assist.panel };
}

/**
 * What the features above files bring to the code editor (slots; TECHNICAL.md §5): the code
 * assistant and the changes' gutter in every text file's editor, the diff of a conflict, and opening with
 * the system a session's document it does not show.
 */
export const EDITOR_SLOTS: EditorSlots = { contribute: useEditorContribution, Compare: ConflictDiff, UnshownAction: OpenUnshownFile };
