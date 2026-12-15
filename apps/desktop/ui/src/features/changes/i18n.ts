import { changesEn } from "./ui/i18n/en";
import { changesEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `changes` (`app/i18n/resources.ts`). */
export const changesTranslations = { en: changesEn, es: changesEs } as const;
