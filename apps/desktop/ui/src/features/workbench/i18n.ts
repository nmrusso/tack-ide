import { workbenchEn } from "./ui/i18n/en";
import { workbenchEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `workbench` (`app/i18n/resources.ts`). */
export const workbenchTranslations = { en: workbenchEn, es: workbenchEs } as const;
