import type { TranslationKey } from "@/shared/i18n";
import type { ShortcutId } from "@/shared/shortcuts";
import type { PanelSide } from "./panelLayout";

/** Element id of each side panel (what its splitter, rail and toggle buttons control). */
export const PANEL_ID: Readonly<Record<PanelSide, string>> = { left: "app-panel-left", right: "app-panel-right" };

/** The shortcut that shows or hides each side panel (`files.toggle` predates the right panel's). */
export const PANEL_TOGGLE_SHORTCUT: Readonly<Record<PanelSide, ShortcutId>> = {
  left: "files.toggle",
  right: "panel.toggleRight",
};

export const PANEL_LABELS = {
  left: { show: "layout.panels.showLeft", hide: "layout.panels.hideLeft", resize: "layout.panels.resizeLeft" },
  right: { show: "layout.panels.showRight", hide: "layout.panels.hideRight", resize: "layout.panels.resizeRight" },
} as const satisfies Record<PanelSide, Record<"show" | "hide" | "resize", TranslationKey>>;
