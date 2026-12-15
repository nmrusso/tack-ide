import { workflowsEn } from "./ui/i18n/en";
import { workflowsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `workflows` (`app/i18n/resources.ts`). */
export const workflowsTranslations = { en: workflowsEn, es: workflowsEs } as const;
