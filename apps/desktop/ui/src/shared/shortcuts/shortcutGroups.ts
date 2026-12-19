import { useTranslation } from "react-i18next";
import { formatKeyCombo, keyComboLabel } from "./keyCombo";
import { SHORTCUTS, SHORTCUT_SCOPES, effectiveBindings, shortcutLabel, type Shortcut, type ShortcutScope } from "./registry";
import { useShortcutBindings } from "./useShortcuts";

/** The shortcuts of one scope, in the registry's order. */
export interface ShortcutGroup {
  readonly scope: ShortcutScope;
  readonly shortcuts: readonly Shortcut[];
}

/**
 * Every shortcut by scope (scopes in `SHORTCUT_SCOPES` order, empty ones left out), keeping those whose
 * name (`labelOf`) or effective keys (as shown, or as stored) contain `query`, ignoring case and surrounding spaces. What the
 * shortcut sheet (`F1`) and Settings → Keyboard list.
 */
export function groupShortcutsByScope(query: string, labelOf: (shortcut: Shortcut) => string): ShortcutGroup[] {
  const wanted = query.trim().toLowerCase();
  const matches = (shortcut: Shortcut) =>
    !wanted ||
    labelOf(shortcut).toLowerCase().includes(wanted) ||
    effectiveBindings(shortcut.id).some((combo) =>
      [keyComboLabel(combo), formatKeyCombo(combo)].some((keys) => keys.toLowerCase().includes(wanted)),
    );
  return SHORTCUT_SCOPES.map((scope) => ({
    scope,
    shortcuts: SHORTCUTS.filter((shortcut) => shortcut.scope === scope && matches(shortcut)),
  })).filter((group) => group.shortcuts.length > 0);
}

/** `groupShortcutsByScope` with the names in the UI language, following binding changes. */
export function useShortcutGroups(query: string): ShortcutGroup[] {
  const { t } = useTranslation();
  useShortcutBindings();
  return groupShortcutsByScope(query, (shortcut) => shortcutLabel(t, shortcut));
}
