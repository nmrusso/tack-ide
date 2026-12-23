import type { LucideIcon } from "lucide-react";
import { useLayoutEffect, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { TranslationKey } from "@/shared/i18n";
import { closeOverlay, openOverlay } from "@/shared/state/overlays";
import { DockPanel, type DockPanelActions, type DockPanelLabels, type DockPanelTab } from "@/shared/ui/organisms/dock-panel";
import { useAppearanceStore } from "../stores/appearanceStore";
import { MIN_GROUP_SHARE } from "../../domain/rightDock";
import { useRightPanelStore } from "../stores/rightPanelStore";

/** A tab the composition root registers: its id, the key of its name, its icon and its content. */
export interface RightPanelTab {
  id: string;
  labelKey: TranslationKey;
  icon: LucideIcon;
  /** What the tab says besides its name (how many are new); part of its accessible name. */
  badge?: ReactNode;
  /** Without it, the tab shows a placeholder. */
  content?: ReactNode;
}

/** While a tab is dragged, native previews hide (they would cover the drop marks). */
const DRAG_OVERLAY = "right-panel-drag";

const onDragStart = () => {
  openOverlay(DRAG_OVERLAY);
};
const onDragEnd = () => {
  closeOverlay(DRAG_OVERLAY);
};

/** The store's actions, as the dock asks for them (stable: zustand actions never change). */
function dockActions(): DockPanelActions {
  const { show, move, step, moveToNeighbour, resize, equalize, reset } = useRightPanelStore.getState();
  return { show, move, step, moveToNeighbour, resize, equalize, reset };
}

/**
 * Right panel: the dock organism (`DockPanel`) wired to the layout's stores. Its tabs are the ones
 * the composition root registers through `tabs` (the layout knows no module; the file tree lives in
 * the left sidebar). Every group shows its own tab, all following the same context (they read the
 * shared stores), and each tab is in one group only, so its content is mounted once. The arrangement
 * is the project's (`layoutKey`, its root), saved and restored with it; the compact setting comes
 * from Appearance. A module brings a tab to the front through `useRightPanelStore.show`.
 */
export function RightPanel({ tabs, layoutKey = null }: { tabs: readonly RightPanelTab[]; layoutKey?: string | null }) {
  const { t } = useTranslation();
  const groups = useRightPanelStore((s) => s.layout.groups);
  const compact = useAppearanceStore((s) => s.compactPanelTabs);

  // Before paint: the registered tabs first, then the project's arrangement of them.
  useLayoutEffect(() => {
    useRightPanelStore.getState().setTabs(tabs.map((tab) => tab.id));
  }, [tabs]);
  useLayoutEffect(() => {
    useRightPanelStore.getState().switchTo(layoutKey);
  }, [layoutKey]);

  const dockTabs: DockPanelTab[] = tabs.map(({ labelKey, ...tab }) => ({ ...tab, label: t(labelKey) }));
  const labels: DockPanelLabels = {
    panel: t("layout.rightPanel.label"),
    tabs: t("layout.rightPanel.tabsLabel"),
    group: (position, count) => t("layout.rightPanel.groupLabel", { index: position, count }),
    resizeGroups: (position) => t("layout.rightPanel.resizeGroups", { index: position }),
    empty: t("layout.rightPanel.empty"),
    moveLeft: t("layout.rightPanel.menu.moveLeft"),
    moveRight: t("layout.rightPanel.menu.moveRight"),
    moveUp: t("layout.rightPanel.menu.moveUp"),
    moveDown: t("layout.rightPanel.menu.moveDown"),
    splitDown: t("layout.rightPanel.menu.splitDown"),
    reset: t("layout.rightPanel.menu.reset"),
  };

  return (
    <DockPanel
      tabs={dockTabs}
      groups={groups}
      minGroupShare={MIN_GROUP_SHARE}
      compact={compact}
      labels={labels}
      actions={dockActions()}
      onDragStart={onDragStart}
      onDragEnd={onDragEnd}
    />
  );
}
