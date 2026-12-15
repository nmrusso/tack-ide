import { sessionStatusEn } from "./ui/i18n/en";
import { sessionStatusEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `sessionStatus` (`app/i18n/resources.ts`). */
export const sessionStatusTranslations = { en: sessionStatusEn, es: sessionStatusEs } as const;
