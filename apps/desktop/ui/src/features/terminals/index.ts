/**
 * Public API of the terminals feature, for other features and the composition root.
 *
 * - `TerminalView`: the pool's xterm for a key, hidden (never unmounted) while not visible; it takes
 *   the keyboard when its session is activated.
 * - The pool, for whoever starts a process in a terminal: `prepareTerminal`, `restartTerminal`,
 *   `receivesOutput`, `connectTerminal`, `markTerminalStart`, `setTerminalInput` (with `TerminalInput`),
 *   `printTerminalNotice`, `disposeTerminal`, `terminalGrid`; and what is in one: `terminalLines`,
 *   `terminalSelection`, `selectAllInTerminal`.
 * - `TerminalFileHover`: the detail of `terminal-file-hover`, which with `terminal-file-leave` and
 *   `terminal-file` (a click) a terminal's element says of the path under the mouse.
 * - Copying: `copyTerminalSelection`, `copyTerminalText`, and `useTerminalCopyShortcut()` (mount once).
 * - Appearance: `useTerminalAppearance(appearance)` (mount once), `TerminalPreview` (Settings →
 *   Terminal), `APP_THEMES`, `terminalScheme`, `paletteColor`, `withMonospaceFallback`.
 */
export type { TerminalFileHover } from "./adapters/xtermFactory";
export { TerminalView } from "./ui/components/TerminalView";
export {
  connectTerminal,
  disposeTerminal,
  markTerminalStart,
  prepareTerminal,
  printTerminalNotice,
  receivesOutput,
  restartTerminal,
  selectAllInTerminal,
  setTerminalInput,
  terminalGrid,
  terminalLines,
  terminalScreen,
  previousTerminalItem,
  terminalSelection,
  type TerminalInput,
} from "./ui/stores/terminalPool";
export { copyTerminalSelection, copyTerminalText } from "./ui/actions/terminalClipboard";
export { useTerminalCopyShortcut } from "./ui/hooks/useTerminalCopyShortcut";
export { useTerminalAppearance } from "./ui/hooks/useTerminalAppearance";
export { TerminalPreview } from "./ui/components/TerminalPreview";
export { APP_THEMES, paletteColor, terminalScheme, withMonospaceFallback } from "./domain/terminalAppearance";
