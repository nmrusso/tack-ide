import { useTranslation } from "react-i18next";
import { useShortcutTitle } from "@/shared/shortcuts";
import type { PanelSide } from "../../domain/panelLayout";
import { PANEL_LABELS, PANEL_TOGGLE_SHORTCUT } from "../../domain/panelToggle";

/** Name and tooltip (with the effective shortcut) of the action that shows or hides `side`. */
export function usePanelToggleLabel(side: PanelSide, show: boolean): { name: string; title: string } {
  const { t } = useTranslation();
  const name = t(show ? PANEL_LABELS[side].show : PANEL_LABELS[side].hide);
  const title = useShortcutTitle(name, PANEL_TOGGLE_SHORTCUT[side]);
  return { name, title };
}
