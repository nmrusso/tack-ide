import { reviewsEn } from "./ui/i18n/en";
import { reviewsEs } from "./ui/i18n/es";

/** This module's catalog in every language; the app mounts it under `reviews` (`app/i18n/resources.ts`). */
export const reviewsTranslations = { en: reviewsEn, es: reviewsEs } as const;
