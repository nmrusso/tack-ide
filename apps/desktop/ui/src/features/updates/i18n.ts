import { updatesEn } from "./ui/i18n/en";
import { updatesEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `updates` (`app/i18n/resources.ts`). */
export const updatesTranslations = { en: updatesEn, es: updatesEs } as const;
