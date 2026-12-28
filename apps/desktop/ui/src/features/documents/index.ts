/**
 * Public API of the documents module (TECHNICAL.md §5, Documents): the files a session gave the user to read.
 *
 * - `useDocuments()`: app-level wiring (events, the shortcut of their tab); mount once, at the root.
 * - `DocumentsPanel`: the right panel's tab for a session; `NewDocumentsCount`: what the tab says is new;
 *   `DOCUMENTS_TAB`: its id in the dock.
 * - `openPrintedPath(session, printed)`: a path the user clicked in a session's terminal (only a click
 *   may call it: it gives the session read access to that file).
 * - `PrintedImagePreview`: the image at the path under the mouse in a session's terminal, floating
 *   beside the mouse; its session's pane mounts it.
 * - `registerDocumentPaneKind({ onEscape })`: the read-only pane of a session's document.
 * - `OpenWithSystemDialog`: asks before the system opens what a link led to; mount once, at the root.
 * - `OpenUnshownFile`: "Open with the system" for a file the editor does not show (its `UnshownAction` slot).
 */
export { useDocuments } from "./ui/hooks/useDocuments";
export { DocumentsPanel } from "./ui/components/DocumentsPanel";
export { NewDocumentsCount } from "./ui/components/NewDocumentsCount";
export { DOCUMENTS_TAB, openPrintedPath } from "./ui/actions/documentActions";
export { PrintedImagePreview } from "./ui/components/PrintedImagePreview";
export { registerDocumentPaneKind } from "./ui/components/documentPaneKind";
export { OpenWithSystemDialog } from "./ui/components/OpenWithSystemDialog";
export { OpenUnshownFile } from "./ui/components/OpenWithSystemButton";
