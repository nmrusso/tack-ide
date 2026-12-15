import { sessionsEn } from "./ui/i18n/en";
import { sessionsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `sessions` (`app/i18n/resources.ts`). */
export const sessionsTranslations = { en: sessionsEn, es: sessionsEs } as const;
