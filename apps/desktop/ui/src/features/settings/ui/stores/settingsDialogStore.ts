import { create } from "zustand";
import type { SettingsSection } from "@/features/settings/domain/types";

/**
 * A page of Settings: one of the backend's sections, or Appearance (UI preferences of this machine,
 * kept in the webview's local storage).
 */
export type SettingsPage = SettingsSection | "appearance";

interface SettingsDialogState {
  open: boolean;
  section: SettingsPage;
  /** A key combination is being recorded: every key (`Esc` too) is the recorder's. */
  recording: boolean;
  /** Opens Settings (on `section`, else where it was left). */
  show: (section?: SettingsPage) => void;
  close: () => void;
  setSection: (section: SettingsPage) => void;
  setRecording: (recording: boolean) => void;
}

const INITIAL: Pick<SettingsDialogState, "open" | "section" | "recording"> = { open: false, section: "general", recording: false };

export const useSettingsDialogStore = create<SettingsDialogState>()((set) => ({
  ...INITIAL,
  show: (section) => {
    set((state) => ({ open: true, section: section ?? state.section }));
  },
  close: () => {
    set({ open: false, recording: false });
  },
  setSection: (section) => {
    set({ section, recording: false });
  },
  setRecording: (recording) => {
    set({ recording });
  },
}));
