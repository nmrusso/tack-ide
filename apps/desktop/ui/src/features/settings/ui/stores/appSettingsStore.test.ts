import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/settings/adapters/settingsApi";
import { i18n } from "@/shared/i18n";
import { formatShortcut, resetShortcutOverrides } from "@/shared/shortcuts";
import { appSettings, LANGUAGE_DEFAULTS } from "../../domain/appSettings.fixtures";
import type { AppSettings, GeneralSettings } from "../../domain/types";
import { resetStores } from "@/shared/testing/resetStores";
import { selectUiLanguage, useAppSettingsStore } from "./appSettingsStore";

vi.mock("@/features/settings/adapters/settingsApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isSettingsCommandError: actual.isSettingsCommandError,
    invalidField: actual.invalidField,
    getSettings: vi.fn(),
    updateSettings: vi.fn(),
    resetSettings: vi.fn(),
    languageServerDefaults: vi.fn(),
  };
});

beforeEach(() => {
  vi.mocked(api.getSettings).mockResolvedValue(appSettings());
});

afterEach(() => {
  resetShortcutOverrides();
});

describe("app settings store", () => {
  it("reads every setting and applies the stored shortcut overrides to the registry", async () => {
    vi.mocked(api.getSettings).mockResolvedValueOnce(
      appSettings({ keybindings: { "palette.open": "Ctrl+Shift+Y", "pane.close": null } }),
    );

    await useAppSettingsStore.getState().load();

    expect(useAppSettingsStore.getState().settings?.terminal.fontSize).toBe(13);
    expect(formatShortcut("palette.open")).toBe("Ctrl+Shift+Y");
    expect(formatShortcut("pane.close")).toBe("");
  });

  it("keeps the defaults when the settings cannot be read, and says so", async () => {
    vi.mocked(api.getSettings).mockRejectedValueOnce({ kind: "storage", message: "x" });
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    await useAppSettingsStore.getState().load();

    expect(useAppSettingsStore.getState().settings).toBeNull();
    expect(useAppSettingsStore.getState().loadError).toBe("storage");
    expect(formatShortcut("palette.open")).toBe("Ctrl+Shift+K");
  });

  it("follows settings-changed: the new overrides replace the old ones", () => {
    useAppSettingsStore.getState().received(appSettings({ keybindings: { "session.new": "Ctrl+Shift+Y" } }));
    expect(formatShortcut("session.new")).toBe("Ctrl+Shift+Y");

    useAppSettingsStore.getState().received(appSettings());
    expect(formatShortcut("session.new")).toBe("Ctrl+Shift+T");
  });

  it("applies a UI language another window or a reset changed", async () => {
    useAppSettingsStore.getState().received(
      appSettings({ general: { ...appSettings().general, uiLanguage: "es" } }),
    );

    await vi.waitFor(() => {
      expect(i18n.language).toBe("es");
    });
    expect(selectUiLanguage(useAppSettingsStore.getState())).toBe("es");
  });

  it("saves a change and keeps the settings as saved", async () => {
    const saved = appSettings({ terminal: { ...appSettings().terminal, fontSize: 16 } });
    vi.mocked(api.updateSettings).mockResolvedValueOnce(saved);

    const failure = await useAppSettingsStore.getState().update({ terminal: { fontSize: 16 } });

    expect(failure).toBeNull();
    expect(api.updateSettings).toHaveBeenCalledWith({ terminal: { fontSize: 16 } });
    expect(useAppSettingsStore.getState().settings?.terminal.fontSize).toBe(16);
  });

  it("names the field a refused change broke", async () => {
    vi.mocked(api.updateSettings).mockRejectedValueOnce({
      kind: "invalidInput",
      message: "`terminal.fontSize` is invalid: must be between 6 and 72",
    });

    const failure = await useAppSettingsStore.getState().update({ terminal: { fontSize: 99 } });

    expect(failure).toEqual({ kind: "invalidInput", field: "terminal.fontSize" });
  });

  it("reports a broken bridge as unexpected", async () => {
    vi.mocked(api.resetSettings).mockRejectedValueOnce(new Error("bridge down"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    expect(await useAppSettingsStore.getState().reset("keyboard")).toEqual({ kind: "unexpected", field: null });
  });

  it("puts a section back to its defaults", async () => {
    useAppSettingsStore.getState().received(appSettings({ keybindings: { "session.new": "Ctrl+Shift+Y" } }));
    vi.mocked(api.resetSettings).mockResolvedValueOnce(appSettings());

    await useAppSettingsStore.getState().reset("keyboard");

    expect(api.resetSettings).toHaveBeenCalledWith("keyboard");
    expect(formatShortcut("session.new")).toBe("Ctrl+Shift+T");
  });

  it("reads the built-in language servers once", async () => {
    vi.mocked(api.languageServerDefaults).mockResolvedValue(LANGUAGE_DEFAULTS);

    await useAppSettingsStore.getState().loadLanguageDefaults();
    await useAppSettingsStore.getState().loadLanguageDefaults();

    expect(useAppSettingsStore.getState().languageDefaults).toEqual(LANGUAGE_DEFAULTS);
    expect(api.languageServerDefaults).toHaveBeenCalledTimes(1);
  });

  it("joins a read in flight, and reads again once it answered", async () => {
    await Promise.all([useAppSettingsStore.getState().load(), useAppSettingsStore.getState().load()]);
    expect(api.getSettings).toHaveBeenCalledTimes(1);

    await useAppSettingsStore.getState().load();

    expect(api.getSettings).toHaveBeenCalledTimes(2);
  });

  it("asks for the built-in language servers again after a failure", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.languageServerDefaults).mockRejectedValueOnce(new Error("bridge down"));
    vi.mocked(api.languageServerDefaults).mockResolvedValueOnce(LANGUAGE_DEFAULTS);

    await useAppSettingsStore.getState().loadLanguageDefaults();
    expect(useAppSettingsStore.getState().languageDefaults).toBeNull();
    await useAppSettingsStore.getState().loadLanguageDefaults();

    expect(useAppSettingsStore.getState().languageDefaults).toEqual(LANGUAGE_DEFAULTS);
    expect(api.languageServerDefaults).toHaveBeenCalledTimes(2);
  });

  it("starts over on resetStores(): reads again, and drops answers to reads from before it", async () => {
    let settingsAnswer!: (settings: AppSettings) => void;
    vi.mocked(api.getSettings).mockReturnValueOnce(
      new Promise((resolve) => {
        settingsAnswer = resolve;
      }),
    );
    vi.mocked(api.languageServerDefaults).mockResolvedValue(LANGUAGE_DEFAULTS);
    const reading = useAppSettingsStore.getState().load();
    await useAppSettingsStore.getState().loadLanguageDefaults();

    resetStores();
    settingsAnswer(appSettings({ keybindings: { "palette.open": "Ctrl+Shift+Y" } }));
    await reading;

    expect(useAppSettingsStore.getState().settings).toBeNull();
    expect(useAppSettingsStore.getState().languageDefaults).toBeNull();
    await useAppSettingsStore.getState().load();
    await useAppSettingsStore.getState().loadLanguageDefaults();
    expect(api.getSettings).toHaveBeenCalledTimes(2);
    expect(api.languageServerDefaults).toHaveBeenCalledTimes(2);
  });
});

describe("the UI language (one source: the app settings)", () => {
  const withLanguage = (uiLanguage: GeneralSettings["uiLanguage"]) =>
    appSettings({ general: { ...appSettings().general, uiLanguage } });

  beforeEach(() => {
    vi.mocked(api.updateSettings).mockImplementation((patch) =>
      Promise.resolve(withLanguage(patch.general?.uiLanguage ?? "system")),
    );
  });

  it("follows the OS locale until the settings are read", () => {
    expect(selectUiLanguage(useAppSettingsStore.getState())).toBe("system");
  });

  it("applies the language the backend saved at startup", async () => {
    vi.mocked(api.getSettings).mockResolvedValueOnce(withLanguage("es"));

    await useAppSettingsStore.getState().load();

    expect(selectUiLanguage(useAppSettingsStore.getState())).toBe("es");
    await vi.waitFor(() => {
      expect(i18n.language).toBe("es");
    });
  });

  it("follows the OS locale when the settings cannot be read", async () => {
    vi.mocked(api.getSettings).mockRejectedValueOnce({ kind: "storage", message: "x" });
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    await useAppSettingsStore.getState().load();

    expect(selectUiLanguage(useAppSettingsStore.getState())).toBe("system");
    expect(i18n.language).toBe("en");
  });

  it("changes the UI language at once and saves it as a general setting", async () => {
    await useAppSettingsStore.getState().setUiLanguage("es");

    expect(api.updateSettings).toHaveBeenCalledWith({ general: { uiLanguage: "es" } });
    expect(useAppSettingsStore.getState().settings?.general.uiLanguage).toBe("es");
    expect(selectUiLanguage(useAppSettingsStore.getState())).toBe("es");
    expect(i18n.language).toBe("es");
    expect(useAppSettingsStore.getState().unsavedUiLanguage).toBeNull();
  });

  it("keeps the new language for this run when it cannot be saved, and says why", async () => {
    useAppSettingsStore.getState().received(withLanguage("en"));
    vi.mocked(api.updateSettings).mockRejectedValueOnce({ kind: "storageReadOnly", message: "x" });

    await useAppSettingsStore.getState().setUiLanguage("es");

    expect(selectUiLanguage(useAppSettingsStore.getState())).toBe("es");
    expect(i18n.language).toBe("es");
    expect(useAppSettingsStore.getState().settings?.general.uiLanguage).toBe("en");
    expect(useAppSettingsStore.getState().unsavedUiLanguage).toEqual({ language: "es", kind: "storageReadOnly" });
  });

  it("reports an unexpected failure to save (IPC broke)", async () => {
    vi.mocked(api.updateSettings).mockRejectedValueOnce(new Error("bridge down"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    await useAppSettingsStore.getState().setUiLanguage("en");

    expect(useAppSettingsStore.getState().unsavedUiLanguage?.kind).toBe("unexpected");
  });

  it("follows the saved language again once saved settings arrive", async () => {
    vi.mocked(api.updateSettings).mockRejectedValueOnce({ kind: "storageReadOnly", message: "x" });
    await useAppSettingsStore.getState().setUiLanguage("es");

    useAppSettingsStore.getState().received(withLanguage("en"));

    expect(useAppSettingsStore.getState().unsavedUiLanguage).toBeNull();
    expect(selectUiLanguage(useAppSettingsStore.getState())).toBe("en");
    await vi.waitFor(() => {
      expect(i18n.language).toBe("en");
    });
  });
});
