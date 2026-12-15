import { pullsEn } from "./ui/i18n/en";
import { pullsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `pulls` (`app/i18n/resources.ts`). */
export const pullsTranslations = { en: pullsEn, es: pullsEs } as const;
