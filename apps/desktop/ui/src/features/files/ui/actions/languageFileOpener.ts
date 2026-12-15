import type { EditorView } from "@codemirror/view";
import { isInside } from "@/shared/lib/paths";
import { openFile, useEditorStore } from "../stores/editorStore";
import { whenEditorView } from "../stores/editorViews";

/**
 * Go to definition into a file with no editor yet: it opens in a pane under the folder of the editor
 * it came from, else under `fallbackRoot` (the active session's folder, given by the composition
 * root), and resolves to its editor once it shows, for the language client to move its cursor.
 * A file under neither opens nothing and resolves to `null`.
 */
export async function openFileForLanguage(path: string, fallbackRoot: string | null): Promise<EditorView | null> {
  const { files, activePath } = useEditorStore.getState();
  const roots = [files.find((f) => f.path === activePath)?.root, fallbackRoot];
  const root = roots.find((candidate) => candidate !== undefined && candidate !== null && isInside(candidate, path));
  if (!root) return null;
  await openFile(root, path, { focus: true });
  return whenEditorView(path);
}
