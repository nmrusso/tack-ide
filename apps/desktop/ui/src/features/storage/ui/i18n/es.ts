import type { Translated } from "@/shared/i18n";
import type { storageEn } from "./en";

/** Spanish strings of the `storage` feature, mounted under `storage`. */
export const storageEs: Translated<typeof storageEn> = {
  failed: {
    title: "No se pudieron abrir tus datos guardados",
    body: "La app puede funcionar igual, pero nada de lo que hagas en esta ejecución se va a guardar: proyectos, sesiones y ajustes empiezan vacíos.",
    error: "Qué salió mal",
    database: "Archivo de datos",
    restoredBackup: "Tus datos se recuperaron de la copia de seguridad hecha antes de la actualización",
    logs: "Registros",
    continue: "Continuar sin guardar",
  },
  banner: {
    label: "No se está guardando",
    newerThanApp:
      "Estos datos los guardó una versión más nueva de la app. Todo funciona, pero los cambios no se guardan. Actualiza la app para conservarlos.",
    failed: "No se pudieron abrir tus datos guardados. Todo funciona, pero los cambios no se guardan en esta ejecución.",
    versions: "Versión de los datos {{databaseVersion}}, versión de la app {{appVersion}}",
  },
};
