import type { Translated } from "../types";
import type { commonEn } from "./en";

/** Spanish words every feature uses, mounted under `common`. */
export const commonEs: Translated<typeof commonEn> = {
  retry: "Reintentar",
  /** Read before a diff's added or removed line. */
  diff: {
    added: "Añadido",
    removed: "Eliminado",
  },
  /** Next to a Markdown text shown as it was written. */
  plainText: {
    overLimit: "Se muestra sin formato: es muy largo o tiene demasiados niveles.",
    failed: "Se muestra sin formato: no se pudo dar formato al texto.",
    mark: "(sin formato)",
  },
};
