import type { TFunction } from "i18next";

/**
 * A control's tooltip: `label` with `keys` (`"New file (Ctrl+N)"`), or `label` alone when `keys` is
 * empty (the action is unbound). Take `keys` from `useShortcutHint` so it follows rebinding; where a
 * hook fits, `useShortcutTitle` does both.
 */
export function shortcutTitle(t: TFunction, label: string, keys: string): string {
  return keys ? t("shortcuts.withKeys", { label, keys }) : label;
}
