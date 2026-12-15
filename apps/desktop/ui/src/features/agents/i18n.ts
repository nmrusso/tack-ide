import { agentsEn } from "./ui/i18n/en";
import { agentsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `agents` (`app/i18n/resources.ts`). */
export const agentsTranslations = { en: agentsEn, es: agentsEs } as const;
