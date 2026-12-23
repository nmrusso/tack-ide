import { documentsEn } from "./ui/i18n/en";
import { documentsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `documents` (`app/i18n/resources.ts`). */
export const documentsTranslations = { en: documentsEn, es: documentsEs } as const;
