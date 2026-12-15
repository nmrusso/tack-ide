import { create } from "zustand";
import * as api from "@/features/settings/adapters/settingsApi";
import { i18n, resolveLanguage, type LanguagePreference } from "@/shared/i18n";
import { omitKey } from "@/shared/lib/records";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";
import { applyKeybindingOverrides } from "@/shared/shortcuts";
import type {
  AppSettings,
  AppSettingsErrorKind,
  LanguageServerDefault,
  SettingsFailure,
  SettingsPatch,
  SettingsSection,
  UnsavedUiLanguage,
} from "../../domain/types";

interface AppSettingsState {
  /** Every setting as saved; `null` until read (the app runs on its defaults meanwhile). */
  settings: AppSettings | null;
  /** Why the settings could not be read; `null` if they were (or are not read yet). */
  loadError: AppSettingsErrorKind | null;
  /** The UI language chosen on this run and not saved (yet); `null` when the saved one applies. */
  unsavedUiLanguage: UnsavedUiLanguage | null;
  /** The built-in language → server table; `null` until read. */
  languageDefaults: Readonly<Partial<Record<string, LanguageServerDefault>>> | null;
  /** Where reading each of them stands (a `Resource`: `settings`, `languageDefaults`); absent until asked. */
  loadStates: Readonly<Record<string, LoadState>>;
  /**
   * Reads every setting and applies them (shortcut overrides, UI language). A second call while one
   * reads (StrictMode, Settings opening) waits for it.
   */
  load: () => Promise<void>;
  /** Settings as the backend saved them now (a command's result, `settings-changed`): applied. */
  received: (settings: AppSettings) => void;
  /** Saves a partial change. Resolves to why it was refused, or `null` once saved. */
  update: (patch: SettingsPatch) => Promise<SettingsFailure | null>;
  /**
   * Applies a UI language at once and saves it as a general setting. When it cannot be saved it
   * still applies on this run (`unsavedUiLanguage` says why).
   */
  setUiLanguage: (language: LanguagePreference) => Promise<void>;
  /** Puts one Settings page back to its defaults. Resolves to why it failed, or `null`. */
  reset: (section: SettingsSection) => Promise<SettingsFailure | null>;
  /** Reads the built-in language servers (once; again after a failure). */
  loadLanguageDefaults: () => Promise<void>;
}

/** What the store reads from the backend. */
type Resource = "settings" | "languageDefaults";

/** The failure a rejection is: the backend's kind (and field), or `unexpected`. */
export function toSettingsFailure(error: unknown): SettingsFailure {
  if (api.isSettingsCommandError(error)) return { kind: error.kind, field: api.invalidField(error) };
  console.warn("settings command failed", error);
  return { kind: "unexpected", field: null };
}

/** The UI language that applies: one chosen on this run and not saved (yet), else the saved one (`system` until read). */
export function selectUiLanguage(state: Pick<AppSettingsState, "settings" | "unsavedUiLanguage">): LanguagePreference {
  return state.unsavedUiLanguage?.language ?? state.settings?.general.uiLanguage ?? "system";
}

/** Shows the UI in `language`. Before the first render (`main.tsx`) i18n is not up yet: it starts in that language instead. */
async function applyUiLanguage(language: LanguagePreference): Promise<void> {
  const resolved = resolveLanguage(language);
  if (i18n.isInitialized && i18n.language !== resolved) await i18n.changeLanguage(resolved);
}

export const useAppSettingsStore = create<AppSettingsState>()((set, get) => {
  const save = async (command: () => Promise<AppSettings>): Promise<SettingsFailure | null> => {
    try {
      get().received(await command());
      return null;
    } catch (error) {
      return toSettingsFailure(error);
    }
  };
  const stateOf = (resource: string) => get().loadStates[resource];
  const mark = (resource: Resource, loadState: LoadState | undefined) => {
    set((state) => ({
      loadStates: loadState === undefined ? omitKey(state.loadStates, resource) : { ...state.loadStates, [resource]: loadState },
    }));
  };
  const settings = createKeyedLoader<"settings", AppSettings>({
    key: () => "settings",
    fetch: () => api.getSettings(),
    stateOf,
    onStart: () => {
      mark("settings", "loading");
    },
    onLoad: (_, read) => {
      mark("settings", "loaded");
      get().received(read);
    },
    onFail: (_, error) => {
      mark("settings", "failed");
      set({ loadError: toSettingsFailure(error).kind });
    },
  });
  // The built-in language servers never change while the app runs: read once, again only after a failure.
  const languageDefaults = createKeyedLoader<"languageDefaults", AppSettingsState["languageDefaults"]>({
    key: () => "languageDefaults",
    fetch: () => api.languageServerDefaults(),
    stateOf,
    onStart: () => {
      mark("languageDefaults", "loading");
    },
    onLoad: (_, table) => {
      mark("languageDefaults", "loaded");
      set({ languageDefaults: table });
    },
    onFail: (_, error) => {
      mark("languageDefaults", undefined);
      console.warn("cannot read the built-in language servers", error);
    },
  });
  return {
    settings: null,
    loadError: null,
    unsavedUiLanguage: null,
    languageDefaults: null,
    loadStates: {},
    load: () => (stateOf("settings") === "loading" ? settings.ensure("settings") : settings.load("settings")),
    received: (next) => {
      set({ settings: next, loadError: null, unsavedUiLanguage: null });
      applyKeybindingOverrides(next.keybindings);
      void applyUiLanguage(next.general.uiLanguage);
    },
    update: (patch) => save(() => api.updateSettings(patch)),
    setUiLanguage: async (language) => {
      set({ unsavedUiLanguage: { language, kind: null } });
      await applyUiLanguage(language);
      const failure = await get().update({ general: { uiLanguage: language } });
      if (failure !== null) set({ unsavedUiLanguage: { language, kind: failure.kind } });
    },
    reset: (section) => save(() => api.resetSettings(section)),
    loadLanguageDefaults: () => languageDefaults.ensure("languageDefaults"),
  };
});
