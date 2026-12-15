import type { Translated } from "@/shared/i18n";
import type { updatesEn } from "./en";

/** Spanish strings of the `updates` module (`updates.*` in the catalog). */
export const updatesEs: Translated<typeof updatesEn> = {
  notice: {
    label: "Actualización disponible",
    title: "La versión {{version}} está lista para instalar",
    titleInstalled: "La versión {{version}} está instalada",
    current: "Tienes la {{currentVersion}}.",
    notes: "Novedades",
    install: "Instalar",
    installing: "Instalando…",
    later: "Más tarde",
    downloading: "Descargando la actualización",
    progress: "{{downloaded}} de {{total}}",
    installed:
      "La actualización está instalada. Reinicia para usarla: tus sesiones abiertas vuelven cuando la app arranca de nuevo. Si esperas, se aplica la próxima vez que abras la app.",
    restart: "Reiniciar para actualizar",
    restarting: "Reiniciando…",
  },
  notes: {
    externalLink: "Se abre en el navegador: {{href}}",
    image: "Imagen: {{alt}}",
    imageUnavailable: "Las imágenes todavía no se muestran ({{src}})",
  },
  errors: {
    disabled: "Las actualizaciones desde la app están desactivadas en esta copia.",
    noUpdate: "Ya no hay una versión más nueva para instalar.",
    busy: "La actualización ya se está instalando.",
    failed: "No se pudo instalar la actualización. Revisa tu conexión y vuelve a intentarlo.",
    restartFailed: "La app no pudo reiniciarse. Ciérrala y vuelve a abrirla para terminar la actualización.",
  },
};
