import { terminalsEn } from "./ui/i18n/en";
import { terminalsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `terminals` (`app/i18n/resources.ts`). */
export const terminalsTranslations = { en: terminalsEn, es: terminalsEs } as const;
