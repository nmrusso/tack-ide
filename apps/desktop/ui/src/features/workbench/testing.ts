/** The pane grid's operations and reads, and its empty pane, for the app's integration tests (R6, R9). */
export { EmptyPane } from "./ui/components/EmptyPane";
export { closePane, dropSession, focusedPaneId, paneContents, resetPaneGrids, swapPanes } from "./ui/actions/paneGrid";
export { dropZoneAt } from "./domain/layoutModel";
export { SAVED_LAYOUT_V1 } from "./domain/workbench.fixtures";
