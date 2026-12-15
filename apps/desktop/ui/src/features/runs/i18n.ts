import { runsEn } from "./ui/i18n/en";
import { runsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `runs` (`app/i18n/resources.ts`). */
export const runsTranslations = { en: runsEn, es: runsEs } as const;
