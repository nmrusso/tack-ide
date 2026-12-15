import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import { commonEn } from "./common/en";
import { commonEs } from "./common/es";
import {
  SUPPORTED_LANGUAGES,
  type LanguagePreference,
  type Resources,
  type SupportedLanguage,
} from "./types";

export type {
  LanguagePreference,
  Resources,
  SupportedLanguage,
  Translated,
  Translation,
  TranslationKey,
} from "./types";

/** The words every feature uses (`common.*`), mounted by the app like a feature's catalog. */
export const commonTranslations = { en: commonEn, es: commonEs } as const;

export const DEFAULT_LANGUAGE: SupportedLanguage = "en";

function isSupported(code: string): code is SupportedLanguage {
  return (SUPPORTED_LANGUAGES as readonly string[]).includes(code);
}

/** First supported language among the OS locales (`es-AR` → `es`), English otherwise. */
export function detectOsLanguage(
  locales: readonly string[] = typeof navigator === "undefined" ? [] : navigator.languages,
): SupportedLanguage {
  for (const locale of locales) {
    const base = locale.toLowerCase().split("-")[0] ?? "";
    if (isSupported(base)) return base;
  }
  return DEFAULT_LANGUAGE;
}

export function resolveLanguage(
  preference: LanguagePreference,
  osLocales?: readonly string[],
): SupportedLanguage {
  return preference === "system" ? detectOsLanguage(osLocales) : preference;
}

/**
 * Starts i18next with the catalogs the composition root assembles (`app/i18n/resources.ts`), or
 * switches the language when it is running already.
 */
export async function initI18n(language: SupportedLanguage, resources: Resources): Promise<void> {
  if (i18n.isInitialized) {
    await i18n.changeLanguage(language);
    return;
  }
  i18n.on("languageChanged", (lng) => {
    if (typeof document !== "undefined") document.documentElement.lang = lng;
  });
  await i18n.use(initReactI18next).init({
    resources: { en: { translation: resources.en }, es: { translation: resources.es } },
    lng: language,
    fallbackLng: DEFAULT_LANGUAGE,
    supportedLngs: SUPPORTED_LANGUAGES,
    interpolation: { escapeValue: false },
    returnNull: false,
  });
}

export { i18n };
