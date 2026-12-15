import type { TypeOptions } from "i18next";

/** Same shape as an English catalog, with any string as value: every language must define every key. */
export type Translated<T> = { readonly [K in keyof T]: T[K] extends string ? string : Translated<T[K]> };

/**
 * The whole catalog as the app assembles it. `shared` knows no feature: the type comes from the
 * i18next augmentation the composition root declares (`app/i18n/i18next.d.ts`).
 */
export type Translation = Translated<TypeOptions["resources"]["translation"]>;

export const SUPPORTED_LANGUAGES = ["en", "es"] as const;
export type SupportedLanguage = (typeof SUPPORTED_LANGUAGES)[number];

/** Every language's catalog, as `initI18n` loads them. */
export type Resources = Readonly<Record<SupportedLanguage, Translation>>;

/** The language setting: a fixed language, or follow the OS locale. */
export type LanguagePreference = SupportedLanguage | "system";

/** Every valid translation key, e.g. `"layout.sidebar.sessions"`. */
type Leaves<T, P extends string = ""> = {
  [K in keyof T & string]: T[K] extends string ? `${P}${K}` : Leaves<T[K], `${P}${K}.`>;
}[keyof T & string];

export type TranslationKey = Leaves<Translation>;
