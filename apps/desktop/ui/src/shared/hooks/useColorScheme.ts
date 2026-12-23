import { useSyncExternalStore } from "react";
import { onColorSchemeChange, shownColorScheme, type ColorScheme } from "@/shared/lib/colorScheme";

/** The color scheme the page shows, followed live: for what CSS cannot color. */
export function useColorScheme(): ColorScheme {
  return useSyncExternalStore(onColorSchemeChange, shownColorScheme);
}
