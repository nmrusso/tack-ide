import { shortcutsEn } from "./i18n/en";
import { shortcutsEs } from "./i18n/es";

/** This module's catalog in every language; the app mounts it under `shortcuts` (`app/i18n/resources.ts`). */
export const shortcutsTranslations = { en: shortcutsEn, es: shortcutsEs } as const;
