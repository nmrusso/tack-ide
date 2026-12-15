import { layoutEn } from "./ui/i18n/en";
import { layoutEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `layout` (`app/i18n/resources.ts`). */
export const layoutTranslations = { en: layoutEn, es: layoutEs } as const;
