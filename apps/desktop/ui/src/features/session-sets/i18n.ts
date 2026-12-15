import { sessionSetsEn } from "./ui/i18n/en";
import { sessionSetsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `sessionSets` (`app/i18n/resources.ts`). */
export const sessionSetsTranslations = { en: sessionSetsEn, es: sessionSetsEs } as const;
