import { useEffect, useRef, useSyncExternalStore } from "react";
import { useTranslation } from "react-i18next";
import { attachShortcutDispatcher, registerShortcutHandler, type ShortcutHandler } from "./dispatcher";
import {
  formatShortcut,
  shortcutBindingsVersion,
  subscribeShortcutBindings,
  type ShortcutId,
} from "./registry";
import { shortcutTitle } from "./shortcutTitle";

/** Listens for global shortcuts on the window while mounted. Mount it once, at the app's root. */
export function useShortcutDispatcher(): void {
  useEffect(() => attachShortcutDispatcher(), []);
}

/**
 * Gives a shortcut to `handler` while the component is mounted (and `enabled`). The latest `handler`
 * always runs, so it can close over fresh props and state without re-registering.
 */
export function useShortcutHandler(
  id: ShortcutId,
  handler: ShortcutHandler,
  options: { enabled?: boolean } = {},
): void {
  const enabled = options.enabled ?? true;
  const latest = useRef(handler);
  useEffect(() => {
    latest.current = handler;
  });
  useEffect(() => {
    if (!enabled) return;
    return registerShortcutHandler(id, (event) => {
      latest.current(event);
    });
  }, [id, enabled]);
}

/** Re-renders the component whenever the effective bindings change (lists that show many of them). */
export function useShortcutBindings(): number {
  return useSyncExternalStore(subscribeShortcutBindings, shortcutBindingsVersion);
}

/**
 * The effective key hint of an action (`"Ctrl+Shift+T"`; `""` when unbound or `id` is `null`),
 * re-rendering when the user's bindings change. Use it for titles and tooltips; `KeyHint` renders `<kbd>` chips.
 */
export function useShortcutHint(id: ShortcutId | null): string {
  useSyncExternalStore(subscribeShortcutBindings, shortcutBindingsVersion);
  return id ? formatShortcut(id) : "";
}

/**
 * A control's tooltip: `label` with the action's effective keys (`"New file (Ctrl+N)"`), or `label` alone
 * when the action is unbound or `id` is `null`. Follows rebinding and the language live.
 */
export function useShortcutTitle(label: string, id: ShortcutId | null): string {
  const { t } = useTranslation();
  const keys = useShortcutHint(id);
  return shortcutTitle(t, label, keys);
}
