import { languageEn } from "./ui/i18n/en";
import { languageEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `language` (`app/i18n/resources.ts`). */
export const languageTranslations = { en: languageEn, es: languageEs } as const;
