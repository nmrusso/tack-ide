import { onSystemColorSchemeChange, systemColorScheme } from "@/shared/adapters/systemColorScheme";
import { setWindowTheme } from "@/shared/adapters/windowTheme";
import { onColorSchemeChange, showColorScheme, shownColorScheme } from "@/shared/lib/colorScheme";
import { schemeOf } from "../../domain/theme";
import { followSavedAppearance, useAppearanceStore } from "../stores/appearanceStore";

function apply(): void {
  showColorScheme(schemeOf(useAppearanceStore.getState().theme, systemColorScheme()));
}

/** Tells the app itself, for what shows of the window without its page (the next start's first moment too). */
function tellWindow(): void {
  setWindowTheme(shownColorScheme()).catch((error: unknown) => {
    console.warn("theme: cannot color the window", error);
  });
}

/**
 * Shows this window in the chosen theme (TECHNICAL.md §3.5 Settings) and keeps it there: a new choice,
 * made here or in the app's other window, and on System the OS's own change. The first paint already
 * has it (`public/first-paint-theme.js`). Returns the function that stops.
 */
export function followTheme(): () => void {
  apply();
  // Also when nothing changed: what the last run left may be another theme's.
  tellWindow();
  const stops = [
    followSavedAppearance(),
    useAppearanceStore.subscribe(apply),
    onSystemColorSchemeChange(apply),
    onColorSchemeChange(tellWindow),
  ];
  return () => {
    for (const stop of stops) stop();
  };
}
