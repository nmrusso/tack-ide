import { create } from "zustand";
import { loadPreference, savePreference } from "@/shared/adapters/localPreferences";
import type { CompactTabs } from "@/shared/hooks/useCompactLabels";

export const COMPACT_TABS_OPTIONS: readonly CompactTabs[] = ["off", "on", "auto"];

export interface AppearancePreferences {
  compactPanelTabs: CompactTabs;
}

const DEFAULT_APPEARANCE: AppearancePreferences = { compactPanelTabs: "auto" };

const NAME = "appearance";
const VERSION = 1;

function parseAppearance(value: unknown): AppearancePreferences {
  const compact =
    typeof value === "object" && value !== null && "compactPanelTabs" in value ? value.compactPanelTabs : undefined;
  return {
    compactPanelTabs: COMPACT_TABS_OPTIONS.find((option) => option === compact) ?? DEFAULT_APPEARANCE.compactPanelTabs,
  };
}

interface AppearanceState extends AppearancePreferences {
  setCompactPanelTabs: (value: CompactTabs) => void;
  reset: () => void;
}

/**
 * Settings → Appearance: UI preferences of this machine, kept in the webview's local storage (like
 * the panel sizes) and saved on every change.
 */
export const useAppearanceStore = create<AppearanceState>()((set) => ({
  ...parseAppearance(loadPreference(NAME, VERSION)),
  setCompactPanelTabs: (compactPanelTabs) => {
    set({ compactPanelTabs });
  },
  reset: () => {
    set(DEFAULT_APPEARANCE);
  },
}));

useAppearanceStore.subscribe((state, previous) => {
  if (state.compactPanelTabs === previous.compactPanelTabs) return;
  savePreference(NAME, VERSION, { compactPanelTabs: state.compactPanelTabs });
});
