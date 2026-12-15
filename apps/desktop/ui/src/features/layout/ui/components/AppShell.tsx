import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useWindowWidth } from "@/shared/hooks/useWindowWidth";
import { useShortcutHandler } from "@/shared/shortcuts";
import { AppShell as AppShellTemplate, type AppShellPanel } from "@/shared/ui/templates/app-shell";
import { effectivePanelWidths, maxPanelWidth, MIN_PANEL_WIDTH, type PanelSide, type SidePanels } from "../../domain/panelLayout";
import { usePanelLayoutStore } from "../stores/panelLayoutStore";
import { usePaneMaximizeStore } from "../stores/paneMaximize";
import { PANEL_ID, PANEL_LABELS, PANEL_TOGGLE_SHORTCUT } from "../../domain/panelToggle";
import { PanelRail } from "./PanelRail";

interface AppShellProps {
  sidebar: ReactNode;
  main: ReactNode;
  rightPanel: ReactNode;
  statusBar: ReactNode;
  /**
   * Hiding or showing a panel took the keyboard away (it was in the panel, on its splitter or on its
   * rail): the app gives it back (the active session's terminal).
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
 * inner border and can hide behind a rail (or with its shortcut); sizes are clamped to the window
 * and remembered (`usePanelLayoutStore`). While a center pane is maximized both step aside
 * (`usePaneMaximizeStore`).
 */
export function AppShell({ sidebar, main, rightPanel, statusBar, onFocusLost }: AppShellProps) {
  const { t } = useTranslation();
  const layout = useSidePanels();
  const windowWidth = useWindowWidth();
  const maximized = usePaneMaximizeStore((s) => s.paneId !== null);
  const toggle = usePanelLayoutStore((s) => s.toggle);
  const { setWidth, resetWidth, setCollapsed } = usePanelLayoutStore.getState();
  // A splitter shows (and a drag starts from) the width the panel has on screen.
  const widths = effectivePanelWidths(layout, windowWidth);

  useShortcutHandler(PANEL_TOGGLE_SHORTCUT.left, () => {
    toggle("left");
  });
  useShortcutHandler(PANEL_TOGGLE_SHORTCUT.right, () => {
    toggle("right");
  });

  const panel = (side: PanelSide, content: ReactNode): AppShellPanel => ({
    id: PANEL_ID[side],
    content,
    width: widths[side],
    collapsed: layout[side].collapsed,
    rail: (
      <PanelRail
        side={side}
        onExpand={() => {
          setCollapsed(side, false);
        }}
      />
    ),
    splitter: {
      label: t(PANEL_LABELS[side].resize),
      min: MIN_PANEL_WIDTH,
      max: maxPanelWidth(side, layout, windowWidth),
      onResize: (width) => {
        setWidth(side, width);
      },
      onReset: () => {
        resetWidth(side);
      },
      onCollapse: () => {
        setCollapsed(side, true);
      },
    },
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
