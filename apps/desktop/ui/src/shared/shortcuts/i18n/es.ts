import type { Translated } from "@/shared/i18n";
import type { shortcutsEn } from "./en";

/** Spanish strings of `shared/shortcuts` (action labels, sheet, palette), mounted under `shortcuts`. */
export const shortcutsEs: Translated<typeof shortcutsEn> = {
  project: {
    open: "Abrir proyecto",
  },
  session: {
    new: "Nueva sesión",
    close: "Cerrar sesión",
    goTo: "Ir a la sesión {{index}}",
    next: "Sesión siguiente",
    previous: "Sesión anterior",
    nextWaiting: "Siguiente sesión en espera",
    rename: "Renombrar sesión",
  },
  pane: {
    splitRight: "Dividir el panel a la derecha",
    splitDown: "Dividir el panel hacia abajo",
    focusLeft: "Ir al panel de la izquierda",
    focusRight: "Ir al panel de la derecha",
    focusUp: "Ir al panel de arriba",
    focusDown: "Ir al panel de abajo",
    close: "Cerrar panel",
    maximize: "Maximizar o restaurar el panel",
  },
  palette: {
    open: "Paleta / buscar sesión",
    title: "Paleta de comandos",
    placeholder: "Ejecuta una acción, salta a una sesión, proyecto, worktree o archivo…",
    noResults: "No hay coincidencias.",
    groups: {
      actions: "Acciones",
      sessions: "Sesiones",
      projects: "Proyectos",
      worktrees: "Worktrees",
      files: "Archivos recientes",
      catalog: "Skills y comandos",
    },
    waiting: "En espera",
  },
  files: {
    toggle: "Mostrar/ocultar la barra lateral (archivos y sesiones)",
    findByName: "Buscar archivo por nombre",
  },
  panel: {
    toggleRight: "Mostrar/ocultar el panel lateral (cambios, subagentes, artefactos, documentos, skills)",
  },
  plans: {
    index: "Índice de planes",
  },
  editor: {
    save: "Guardar archivo",
  },
  terminal: {
    focus: "Volver a la terminal",
    copy: "Copiar la selección de la terminal",
  },
  sheet: {
    open: "Atajos de teclado",
    title: "Atajos de teclado",
    description: "Cada atajo con las teclas que usa ahora. Cámbialos en Configuración → Teclado.",
    search: "Buscar atajos",
    noResults: "Ningún atajo coincide.",
    close: "Cerrar los atajos de teclado",
  },
  settings: {
    open: "Configuración",
  },
  view: {
    zoomIn: "Acercar (interfaz más grande)",
    zoomOut: "Alejar (interfaz más pequeña)",
    zoomReset: "Restablecer el zoom (interfaz al 100 %)",
  },
  scopes: {
    global: "En toda la app (también en la terminal)",
    panel: "Panel de archivos y editor",
    editor: "Editor",
    tree: "Árbol de archivos",
    diff: "Vista de diferencias",
    inbox: "Bandeja",
    assist: "Asistente de código (instrucción y resultado)",
    preview: "Vista previa (con el foco en su barra)",
    document: "Documento (con el foco en su panel)",
  },
  unbound: "Sin asignar",
  /** A tooltip: an action's label and its keys. */
  withKeys: "{{label}} ({{keys}})",
};
