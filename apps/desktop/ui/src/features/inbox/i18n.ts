import { inboxEn } from "./ui/i18n/en";
import { inboxEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `inbox` (`app/i18n/resources.ts`). */
export const inboxTranslations = { en: inboxEn, es: inboxEs } as const;
