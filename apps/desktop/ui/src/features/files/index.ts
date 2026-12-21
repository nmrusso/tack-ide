/**
 * Public API of the files module, for the layout and other modules (sessions, changes, workflows).
 *
 * - `openFile(root, path, { focus })`: opens a file (or activates it); the pane grid shows it in a pane.
 * - `useOpenFiles()` / `useActiveFilePath()`: the open files and the one shown last (the editor's store
 *   itself stays inside the feature); `isDirty(file)`.
 * - `FileTreePanel`: the explorer for one root (`root`, `contextKey` + optional callbacks).
 * - `DiscardChangesDialog` asks before an unsaved file closes.
 * - `registerFilePaneKind({ onEscape })`: the open file's pane kind in the center grid (the
 *   composition root registers it); its panes show the editor or the Markdown viewer.
 * - `CodeEditor`: the standalone editor of one open file (`{ root, path }`, `FileViewProps`);
 *   `extraExtensions` is the CodeMirror slot the LSP client plugs into.
 * - `MarkdownContent`: a document rendered by the design-system `Markdown` organism, its relative links
 *   resolved against the document and opened in the app; `InlineMarkdown` / `plainInlineText`: one line
 *   of it (a task's label), and its text without marks.
 * - `remapOpenFiles(from, to)`: files opened under `from` follow to `to` (a session moved); unsaved ones stay.
 * - `openFileForLanguage(path, fallbackRoot)`: go to definition into a file with no editor yet (the
 *   composition root hands it to the language client).
 * - `FileFinderDialog`: `Ctrl+Shift+P`, find a file by name under a root.
 * - Slots for the features above (the workbench fills them): the tree's git colors
 *   (`FileTreePanel.decorations`: `GitDecorations`, `GitDecoration`, `FileDecoration`,
 *   `NO_DECORATIONS`), and what plugs into the code editor (`setEditorSlots(EditorSlots)`: a
 *   per-file `EditorContribution` for an `EditedFile`, and the conflict's `Compare` view with
 *   `CompareProps`).
 */
export { isDirty, type OpenFile } from "./domain/openFile";
export { openFile, remapOpenFiles, useActiveFilePath, useOpenFiles } from "./ui/stores/editorStore";
export { openFileForLanguage } from "./ui/actions/languageFileOpener";
export { forgetTreeContext } from "./ui/stores/fileTreeStore";
export { FileTreePanel } from "./ui/components/FileTreePanel";
export { FileIcon } from "./ui/components/icons/FileIcon";
export { CodeEditor, type FileViewProps } from "./ui/components/editor/CodeEditor";
export { MarkdownContent } from "./ui/components/markdown/MarkdownContent";
export { InlineMarkdown } from "./ui/components/markdown/InlineMarkdown";
export { plainInlineText } from "@/shared/lib/inlineText";
export { registerFilePaneKind } from "./ui/components/filePaneKind";
export type { FilePanelParams } from "./domain/filePanel";
export { DiscardChangesDialog } from "./ui/components/DiscardChangesDialog";
export { FileFinderDialog } from "./ui/components/FileFinderDialog";
export {
  NO_DECORATIONS,
  type FileDecoration,
  type GitDecoration,
  type GitDecorations,
} from "./domain/treeDecorations";
export {
  setEditorSlots,
  type CompareProps,
  type EditedFile,
  type EditorContribution,
  type EditorSlots,
} from "./ui/components/editor/editorSlots";
export { SessionFiles } from "./ui/components/SessionFiles";
export { useSessionFiles, rememberFile } from "./ui/hooks/useSessionFiles";
