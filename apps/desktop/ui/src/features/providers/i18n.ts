import { providersEn } from "./ui/i18n/en";
import { providersEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `providers` (`app/i18n/resources.ts`). */
export const providersTranslations = { en: providersEn, es: providersEs } as const;
