import { useRef, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useWindowWidth } from "@/shared/hooks/useWindowWidth";
import { useShortcutHandler } from "@/shared/shortcuts";
import { AppShell as AppShellTemplate, type AppShellPanel } from "@/shared/ui/templates/app-shell";
import {
  draggedPanel,
  EDGE_HANDLE_WIDTH,
  effectivePanelWidths,
  maxPanelWidth,
  MIN_PANEL_WIDTH,
  type PanelSide,
  type SidePanels,
} from "../../domain/panelLayout";
import { usePanelLayoutStore } from "../stores/panelLayoutStore";
import { usePaneMaximizeStore } from "../stores/paneMaximize";
import { PANEL_ID, PANEL_LABELS, PANEL_TOGGLE_SHORTCUT } from "../../domain/panelToggle";
import { usePanelToggleLabel } from "../hooks/usePanelToggleLabel";

interface AppShellProps {
  sidebar: ReactNode;
  main: ReactNode;
  rightPanel: ReactNode;
  statusBar: ReactNode;
  /**
   * A panel hid or showed with the keyboard in it or on its splitter: the app gives it back to the
   * active session's terminal.
   */
  onFocusLost?: () => void;
}

/** Both side panels as the store has them. */
function useSidePanels(): SidePanels {
  const left = usePanelLayoutStore((s) => s.left);
  const right = usePanelLayoutStore((s) => s.right);
  return { left, right };
}

/**
 * Window layout: the `AppShell` template wired to the layout's stores. Left sidebar | main (the pane
 * grid) | right panel, with the status bar along the bottom. Each side panel is resizable from its
 * inner border and hides completely (dragged well below its minimum, or with its shortcut), leaving a
 * handle at the window's edge that brings it back; sizes are clamped to the window and remembered
 * (`usePanelLayoutStore`). While a center pane is maximized both step aside
 * (`usePaneMaximizeStore`).
 */
export function AppShell({ sidebar, main, rightPanel, statusBar, onFocusLost }: AppShellProps) {
  const { t } = useTranslation();
  const layout = useSidePanels();
  const windowWidth = useWindowWidth();
  const maximized = usePaneMaximizeStore((s) => s.paneId !== null);
  const toggle = usePanelLayoutStore((s) => s.toggle);
  const { setWidth, resetWidth, setSide, setCollapsed } = usePanelLayoutStore.getState();
  const showLabels = { left: usePanelToggleLabel("left", true), right: usePanelToggleLabel("right", true) };
  /** The width each panel had when its border was pressed: what a drag that hides it leaves as its last. */
  const beforeDrag = useRef<Record<PanelSide, number>>({ left: 0, right: 0 });
  // A splitter shows (and a drag starts from) the width the panel has on screen.
  const widths = effectivePanelWidths(layout, windowWidth);

  useShortcutHandler(PANEL_TOGGLE_SHORTCUT.left, () => {
    toggle("left");
  });
  useShortcutHandler(PANEL_TOGGLE_SHORTCUT.right, () => {
    toggle("right");
  });

  const splitter = (side: PanelSide): AppShellPanel["splitter"] => {
    const max = maxPanelWidth(side, layout, windowWidth);
    const { collapsed, width: lastWidth } = layout[side];
    return {
      label: collapsed ? showLabels[side].name : t(PANEL_LABELS[side].resize),
      title: collapsed ? showLabels[side].title : undefined,
      min: MIN_PANEL_WIDTH,
      max,
      edgeWidth: EDGE_HANDLE_WIDTH,
      onResize: (width) => {
        setWidth(side, width);
      },
      onDragStart: () => {
        beforeDrag.current[side] = lastWidth;
      },
      onDrag: (width) => {
        setSide(side, draggedPanel(width, beforeDrag.current[side], max));
      },
      onReset: () => {
        resetWidth(side);
      },
      onCollapse: () => {
        setCollapsed(side, true);
      },
      onExpand: () => {
        setCollapsed(side, false);
      },
    };
  };

  const panel = (side: PanelSide, content: ReactNode): AppShellPanel => ({
    id: PANEL_ID[side],
    content,
    width: widths[side],
    collapsed: layout[side].collapsed,
    splitter: splitter(side),
  });

  return (
    <AppShellTemplate
      left={panel("left", sidebar)}
      main={main}
      right={panel("right", rightPanel)}
      statusBar={statusBar}
      aside={maximized}
      onFocusLost={onFocusLost}
    />
  );
}
