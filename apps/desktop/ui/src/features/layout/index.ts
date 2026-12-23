/**
 * The layout feature (TECHNICAL.md §5, Layout): side panel widths and collapse state, the right
 * panel's dock, the maximized pane, the Appearance preferences, the theme and the interface size, with the shell
 * pieces wired to them (the design system's shell template and organisms, given the stores and translated texts),
 * and the ports of the center pane grid: the pane-kind registry other features register their panes
 * in, and `openPane` and the other requests the workbench answers while it is mounted.
 * Other features and the composition root import it only through this entry.
 */
export { AppShell } from "./ui/components/AppShell";
export { DialogBoundary, PartBoundary } from "./ui/components/PartBoundary";
export { PanelToggleButton } from "./ui/components/PanelToggleButton";
export { RightPanel, type RightPanelTab } from "./ui/components/RightPanel";
export { StatusBar } from "./ui/components/StatusBar";
export { Toaster } from "./ui/components/Toaster";
export { COMPACT_TABS_OPTIONS, useAppearanceStore } from "./ui/stores/appearanceStore";
export { INTERFACE_SIZES, type InterfaceSize } from "./domain/interfaceSize";
export { followInterfaceSize } from "./ui/actions/interfaceSize";
export { THEMES, type Theme } from "./domain/theme";
export { followTheme } from "./ui/actions/theme";
export { useInterfaceSizeShortcuts } from "./ui/hooks/useInterfaceSizeShortcuts";
export { interfaceScale, useInterfaceSizeStore } from "./ui/stores/interfaceSizeStore";
export {
  restoreMaximizedPane,
  setMaximizedPane,
  setPaneMaximizer,
  togglePaneMaximized,
  useEscapeRestoresMaximizedPane,
  usePaneMaximizeStore,
} from "./ui/stores/paneMaximize";
export { DEFAULT_PANEL_LAYOUT, DEFAULT_SIDEBAR_SPLIT } from "./domain/panelLayout";
export { edgeHandleRoomNow, onEdgeHandleRoomChange } from "./ui/stores/edgeHandles";
export { useEdgeHandleRoom } from "./ui/hooks/useEdgeHandleRoom";
export { PANEL_LAYOUT_STORAGE_KEY, usePanelLayoutStore } from "./ui/stores/panelLayoutStore";
export { useRightPanelStore } from "./ui/stores/rightPanelStore";
export {
  applyPaneLayout,
  dropSessionInPane,
  isPaneShown,
  openPane,
  paneAtPoint,
  paneLayoutJson,
  removePane,
  renamePane,
  setPaneHost,
  setPaneMinimumSize,
  setSavedPaneLayouts,
  shownPanels,
  type DropZone,
  type OpenPaneOptions,
  type PaneAtPoint,
  type PaneContent,
  type PaneHost,
  type PaneSize,
  type SavedPaneLayouts,
} from "./ui/stores/paneHost";
export {
  focusPaneContent,
  onPaneGridResize,
  paneGridBounds,
  paneGridResized,
  setPaneGridMeasure,
  type PaneGridBounds,
} from "./ui/stores/paneHandles";
export { usePaneFocus, usePaneGridSize } from "./ui/hooks/usePaneHandles";
export { EMPTY_PANEL, isEmptyPanePanel, newEmptyPaneId, newPaneId, SESSION_PANEL } from "./domain/paneIds";
export {
  paneKindNamed,
  paneKindOf,
  paneKinds,
  registerPaneKind,
  type PaneHeaderFrameProps,
  type PaneHeaderProps,
  type PaneKind,
  type PaneParams,
  type PanePlacement,
} from "./ui/stores/paneKinds";
