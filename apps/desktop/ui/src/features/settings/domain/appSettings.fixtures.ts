import type { AppSettings, LanguageServerDefault } from "@/features/settings/domain/types";

/** Every setting at its default, as the backend returns them; `change` replaces whole sections. */
export function appSettings(change: Partial<AppSettings> = {}): AppSettings {
  return {
    general: {
      uiLanguage: "en",
      shell: null,
      defaultWorktreeMode: "off",
      lspIdleGraceSecs: 30,
      stallToolAfterSecs: 300,
      stallSilentAfterSecs: 600,
      resourceTotalRefreshSecs: 30,
    },
    terminal: {
      fontFamily: '"JetBrains Mono", monospace',
      fontSize: 13,
      theme: {
        name: "default",
        background: null,
        foreground: null,
        cursor: null,
        cursorAccent: null,
        selectionBackground: null,
        selectionForeground: null,
        palette: {},
      },
      cursorStyle: "block",
      cursorBlink: true,
      scrollback: 10000,
    },
    keybindings: {},
    languageServers: {},
    assistant: {
      provider: "claude",
      claudeModel: null,
      codexModel: null,
      loadProjectContext: true,
      timeoutSecs: 120,
    },
    ...change,
  };
}

export const LANGUAGE_DEFAULTS: Record<string, LanguageServerDefault> = {
  rust: { command: "rust-analyzer", args: [] },
  typescript: {
    command: "typescript-language-server",
    args: ["--stdio"],
    installHint: "npm install -g typescript-language-server typescript",
  },
};

/** Every setting at its default, the UI in `uiLanguage` (as saved by a previous run). */
export function appSettingsIn(uiLanguage: AppSettings["general"]["uiLanguage"]): AppSettings {
  const defaults = appSettings();
  return { ...defaults, general: { ...defaults.general, uiLanguage } };
}
