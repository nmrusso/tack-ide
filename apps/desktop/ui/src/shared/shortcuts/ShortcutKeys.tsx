import { useTranslation } from "react-i18next";
import { KeyHint } from "./KeyHint";
import { effectiveBindings, type ShortcutId } from "./registry";

/**
 * An action's keys as `<kbd>` chips, or "Unbound" when the user took them all away (the shortcut
 * sheet and Settings → Keyboard). The caller follows binding changes (`useShortcutBindings`).
 */
export function ShortcutKeys({ shortcut }: { shortcut: ShortcutId }) {
  const { t } = useTranslation();
  return effectiveBindings(shortcut).length > 0 ? (
    <KeyHint shortcut={shortcut} />
  ) : (
    <span className="text-xs text-muted-foreground italic">{t("shortcuts.unbound")}</span>
  );
}
