import { filesEn } from "./ui/i18n/en";
import { filesEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `files` (`app/i18n/resources.ts`). */
export const filesTranslations = { en: filesEn, es: filesEs } as const;
