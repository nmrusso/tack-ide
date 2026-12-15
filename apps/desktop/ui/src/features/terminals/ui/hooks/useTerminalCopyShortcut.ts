import { useShortcutHandler } from "@/shared/shortcuts";
import { copyTerminalSelection } from "../actions/terminalClipboard";
import { focusedTerminalKey } from "../stores/terminalPool";

/**
 * Gives `Ctrl+Shift+C` (`terminal.copy`) its action while mounted (once, at the app's root): the
 * selection of the terminal that has the keyboard goes to the clipboard. The terminal lets the key
 * through to the app because it is a global shortcut, so it never reaches the process.
 */
export function useTerminalCopyShortcut(): void {
  useShortcutHandler("terminal.copy", () => {
    const key = focusedTerminalKey();
    if (key !== null) void copyTerminalSelection(key);
  });
}
