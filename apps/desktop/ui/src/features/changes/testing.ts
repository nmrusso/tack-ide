/** Test entry of the changes feature (R6, R9): fakes, fixtures, and what other tests drive. */
export { emitChangesUpdated, mockChangesApi, resetChangesApiFake } from "./adapters/changesApi.fake";
export { createFakeDiffEditor, fakeDiffEditors, mockDiffEditorFactory } from "./adapters/diffEditorFactory.fake";
export { changeSet, fileChange, pushedChanges } from "./domain/changes.fixtures";
export { onBranchDiff, uncommittedDiff } from "./domain/diffSources";
export { DiffWindowReviewProvider } from "./ui/hooks/diffWindowReview";
export { DiffPane } from "./ui/components/DiffPane";
export { markedLines } from "./adapters/lineChangesGutter";
export { useChangesEvents } from "./ui/hooks/useChangesEvents";
export { REFRESH_DELAY_MS } from "./ui/stores/fileStatusStore";
