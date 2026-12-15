import type { Translated } from "@/shared/i18n";
import type { terminalsEn } from "./en";

/** Spanish strings of the terminals module (same keys as `terminalsEn`). */
export const terminalsEs: Translated<typeof terminalsEn> = {
  menu: {
    copy: "Copiar",
    copyAll: "Copiar todo",
    selectAll: "Seleccionar todo",
  },
  copyFailed: "No se pudo copiar al portapapeles.",
};
