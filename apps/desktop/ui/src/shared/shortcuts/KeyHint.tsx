import { useSyncExternalStore } from "react";
import { KbdGroup } from "@/shared/ui/atoms/kbd";
import {
  formatShortcut,
  shortcutBindingsVersion,
  subscribeShortcutBindings,
  type ShortcutId,
} from "./registry";

interface KeyHintProps {
  shortcut: ShortcutId;
  className?: string;
  /** Inside a control that names itself (a button): the chips are only seen, not read. */
  "aria-hidden"?: boolean;
}

/**
 * Renders an action's effective binding as `<kbd>` chips (tooltips, menus, empty states); nothing
 * when the user unbound it. Follows binding changes.
 */
export function KeyHint({ shortcut, className, "aria-hidden": hidden }: KeyHintProps) {
  useSyncExternalStore(subscribeShortcutBindings, shortcutBindingsVersion);
  return (
    <KbdGroup
      keys={formatShortcut(shortcut, { parts: true })}
      label={hidden === true ? undefined : formatShortcut(shortcut)}
      className={className}
    />
  );
}
