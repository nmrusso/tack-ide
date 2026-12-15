import { settingsEn } from "./ui/i18n/en";
import { settingsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `settings` (`app/i18n/resources.ts`). */
export const settingsTranslations = { en: settingsEn, es: settingsEs } as const;
