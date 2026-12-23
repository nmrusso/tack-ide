import { create } from "zustand";
import { loadPreference, preferenceKey, savePreference } from "@/shared/adapters/localPreferences";
import type { CompactTabs } from "@/shared/hooks/useCompactLabels";
import { parseInterfaceSize, type InterfaceSize } from "../../domain/interfaceSize";
import { DEFAULT_THEME, parseTheme, type Theme } from "../../domain/theme";

export const COMPACT_TABS_OPTIONS: readonly CompactTabs[] = ["off", "on", "auto"];

export interface AppearancePreferences {
  theme: Theme;
  compactPanelTabs: CompactTabs;
  interfaceSize: InterfaceSize;
}

const DEFAULT_APPEARANCE: AppearancePreferences = { theme: DEFAULT_THEME, compactPanelTabs: "auto", interfaceSize: "auto" };

const NAME = "appearance";
const VERSION = 1;

/** What was saved, each preference by itself: one missing (an older app saved it) is its default. */
function parseAppearance(value: unknown): AppearancePreferences {
  const saved: Partial<Record<keyof AppearancePreferences, unknown>> = typeof value === "object" && value !== null ? value : {};
  return {
    theme: parseTheme(saved.theme),
    compactPanelTabs:
      COMPACT_TABS_OPTIONS.find((option) => option === saved.compactPanelTabs) ?? DEFAULT_APPEARANCE.compactPanelTabs,
    interfaceSize: parseInterfaceSize(saved.interfaceSize),
  };
}

const savedAppearance = () => parseAppearance(loadPreference(NAME, VERSION));

interface AppearanceState extends AppearancePreferences {
  setTheme: (value: Theme) => void;
  setCompactPanelTabs: (value: CompactTabs) => void;
  setInterfaceSize: (value: InterfaceSize) => void;
  reset: () => void;
}

const preferencesOf = ({ theme, compactPanelTabs, interfaceSize }: AppearanceState): AppearancePreferences => ({
  theme,
  compactPanelTabs,
  interfaceSize,
});

/**
 * Settings → Appearance: UI preferences of this machine, kept in the webview's local storage (like
 * the panel sizes) and saved on every change.
 */
export const useAppearanceStore = create<AppearanceState>()((set) => ({
  ...savedAppearance(),
  setTheme: (theme) => {
    set({ theme });
  },
  setCompactPanelTabs: (compactPanelTabs) => {
    set({ compactPanelTabs });
  },
  setInterfaceSize: (interfaceSize) => {
    set({ interfaceSize });
  },
  reset: () => {
    set(DEFAULT_APPEARANCE);
  },
}));

/** The store is taking what another window saved: nothing to save. */
let taking = false;

useAppearanceStore.subscribe((state, previous) => {
  const next = JSON.stringify(preferencesOf(state));
  if (taking || next === JSON.stringify(preferencesOf(previous))) return;
  savePreference(NAME, VERSION, preferencesOf(state));
});

/**
 * Takes what the app's other window (the popped-out diff, or the main one) saves, as it does. Returns
 * the function that stops.
 */
export function followSavedAppearance(): () => void {
  const onStorage = (event: StorageEvent) => {
    // `null`: the whole storage was cleared.
    if (event.key !== null && event.key !== preferenceKey(NAME)) return;
    taking = true;
    useAppearanceStore.setState(savedAppearance());
    taking = false;
  };
  window.addEventListener("storage", onStorage);
  return () => {
    window.removeEventListener("storage", onStorage);
  };
}
