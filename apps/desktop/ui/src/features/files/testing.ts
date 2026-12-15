/** Test entry of the files feature (R6, R9): fakes, fixtures, and what other tests drive. */
export { emitFilesChanged, mockFilesApi, resetFilesApiFake } from "./adapters/filesApi.fake";
export { directoryEntry, textFile } from "./domain/files.fixtures";
export type * as filesApi from "./adapters/filesApi";
export { useFilesEvents } from "./ui/hooks/useFilesEvents";
export { useEditorStore } from "./ui/stores/editorStore";
export { resetEditorViews } from "./ui/stores/editorViews";
export { MarkdownViewer } from "./ui/components/markdown/MarkdownViewer";
