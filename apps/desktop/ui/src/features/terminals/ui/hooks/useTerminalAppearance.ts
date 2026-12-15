import { useEffect } from "react";
import type { TerminalAppearance } from "../../domain/types";
import { setTerminalAppearance } from "../stores/terminalPool";

/**
 * Every terminal shows `appearance` (Settings → Terminal) and follows its changes live; `null`
 * keeps the defaults (settings not read yet). Mount once, at the app's root.
 */
export function useTerminalAppearance(appearance: TerminalAppearance | null): void {
  useEffect(() => {
    if (appearance) setTerminalAppearance(appearance);
  }, [appearance]);
}
