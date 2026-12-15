import { projectsEn } from "./ui/i18n/en";
import { projectsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `projects` (`app/i18n/resources.ts`). */
export const projectsTranslations = { en: projectsEn, es: projectsEs } as const;
