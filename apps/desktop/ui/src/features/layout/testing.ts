/** Test reads of the layout feature's ports, for other features' tests (R6, R9). */
export { paneContents, paneMinimumSize } from "./ui/stores/paneHost";
/** The pane grid faked behind the layout ports, for features whose panes open without the workbench. */
export { arrangeFakePanes, installFakePaneGrid } from "./ui/stores/paneHost.fake";
export { FakePaneGrid } from "./ui/components/PaneGrid.fake";
