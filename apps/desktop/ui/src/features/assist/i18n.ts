import { assistEn } from "./ui/i18n/en";
import { assistEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `assist` (`app/i18n/resources.ts`). */
export const assistTranslations = { en: assistEn, es: assistEs } as const;
