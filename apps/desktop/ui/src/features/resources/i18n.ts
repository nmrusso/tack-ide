import { resourcesEn } from "./ui/i18n/en";
import { resourcesEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `resources` (`app/i18n/resources.ts`). */
export const resourcesTranslations = { en: resourcesEn, es: resourcesEs } as const;
