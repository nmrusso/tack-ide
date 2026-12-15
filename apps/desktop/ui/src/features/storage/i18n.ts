import { storageEn } from "./ui/i18n/en";
import { storageEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `storage` (`app/i18n/resources.ts`). */
export const storageTranslations = { en: storageEn, es: storageEs } as const;
