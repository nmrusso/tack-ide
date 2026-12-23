import type { Translated } from "@/shared/i18n";
import type { layoutEn } from "./en";

/** Spanish strings of the `layout` feature, mounted under `layout`. */
export const layoutEs: Translated<typeof layoutEn> = {
  sidebar: {
    label: "Proyectos y sesiones",
    empty: "Todavía no hay proyectos",
    files: "Archivos",
    sessions: "Sesiones",
    resize: "Cambiar el tamaño de las secciones de archivos y sesiones",
    newSession: "Nueva sesión",
  },
  rightPanel: {
    label: "Panel lateral",
    changes: "Cambios",
    pulls: "PRs",
    subagents: "Subagentes",
    artifacts: "Artefactos",
    documents: "Documentos",
    skills: "Skills",
    empty: "Nada para mostrar todavía",
    tabsLabel: "Pestañas del panel lateral",
    groupLabel: "Pestañas del panel lateral, grupo {{index}} de {{count}}",
    resizeGroups: "Cambiar el tamaño del grupo {{index}} del panel lateral",
    menu: {
      moveLeft: "Mover a la izquierda",
      moveRight: "Mover a la derecha",
      moveUp: "Mover al grupo de arriba",
      moveDown: "Mover al grupo de abajo",
      splitDown: "Separar en un grupo nuevo abajo",
      reset: "Restablecer el panel lateral",
    },
  },
  statusBar: {
    label: "Barra de estado",
    noSession: "Ninguna sesión activa",
    backend: "Backend: {{reply}}",
    backendUnavailable: "Backend no disponible",
    cwd: "Carpeta: {{path}}",
    branch: "Rama: {{branch}}",
    session: "Sesión de {{provider}} {{name}}",
    pinned: "Contexto fijado",
  },
  panels: {
    resizeLeft: "Cambiar el tamaño de la barra lateral",
    resizeRight: "Cambiar el tamaño del panel lateral",
    hideLeft: "Ocultar la barra lateral",
    showLeft: "Mostrar la barra lateral",
    hideRight: "Ocultar el panel lateral",
    showRight: "Mostrar el panel lateral",
  },
  /** Instead of a part of the window that could not be drawn. */
  failed: {
    panel: "No se pudo mostrar este panel.",
    pane: "No se pudo mostrar este contenido.",
    dialog: "No se pudo mostrar este diálogo.",
    part: "No se pudo mostrar una parte de la ventana.",
    close: "Cerrar",
  },
  toasts: {
    label: "Notificaciones",
    dismiss: "Descartar",
  },
};
