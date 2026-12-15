import { catalogEn } from "./ui/i18n/en";
import { catalogEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `catalog` (`app/i18n/resources.ts`). */
export const catalogTranslations = { en: catalogEn, es: catalogEs } as const;
