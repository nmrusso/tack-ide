import type { Translated } from "@/shared/i18n";
import type { documentsEn } from "./en";

/** Spanish strings of the `documents` feature (a session's documents and their pane), mounted under `documents`. */
export const documentsEs: Translated<typeof documentsEn> = {
  panel: {
    label: "Documentos de la sesión",
    noSession: "Selecciona una sesión para ver sus documentos.",
    loading: "Cargando los documentos…",
    listFailed: "No se pudieron leer los documentos de la sesión.",
    empty: {
      title: "Todavía no hay documentos",
      body: "Aquí aparecerán las imágenes, Markdown, tablas, PDF y otros archivos que esta sesión te deje para leer, estén donde estén.",
      claude: "Los archivos que escribe y los que sus respuestas nombran con su ruta. Una imagen que crea un comando aparece cuando la respuesta la nombra.",
      codex: "Los archivos que cambian en su carpeta mientras trabaja y los que sus respuestas nombran con su ruta.",
    },
  },
  /** On the tab, read after its name. */
  newCount_one: "{{count}} nuevo",
  newCount_other: "{{count}} nuevos",
  row: {
    /** The row of a file that is gone. */
    missing: "Ya no está",
    actions: "Acciones de {{name}}",
  },
  kinds: {
    image: "Imagen",
    markdown: "Markdown",
    table: "Tabla",
    text: "Texto",
    system: "Se abre con el sistema",
  },
  menu: {
    openWithSystem: "Abrir con el sistema",
    reveal: "Mostrar en la carpeta",
    copyPath: "Copiar ruta",
  },
  pane: {
    label: "{{name}}, solo lectura",
    close: "Cerrar {{name}}",
    loading: "Abriendo…",
    readOnly: "Solo lectura",
    previousImage: "Imagen anterior",
    nextImage: "Imagen siguiente",
    position: "{{position}} de {{count}}",
  },
  /** Before the system opens the file a link leads to; its real path is under `body`. */
  openRequest: {
    title: "¿Abrir con otro programa?",
    body: "El enlace lleva a este archivo, que se abre fuera de la aplicación:",
    cancel: "Cancelar",
    confirm: "Abrir",
  },
  /** A link in a document outside the project leads to a file the session does not have. */
  linkNotListed: "«{{name}}» no está entre los documentos de esta sesión, así que no se abrió.",
  /** `{{name}}` is the file, or the text clicked in the terminal. */
  errors: {
    invalidInput: "«{{name}}» no es la ruta de un archivo.",
    sessionNotFound: "La sesión ya no está abierta.",
    networkPath: "«{{name}}» está en otra máquina. Solo se pueden abrir archivos de esta.",
    notFound: "«{{name}}» no está ahí.",
    notAFile: "«{{name}}» no es un archivo que se pueda abrir.",
    notRecorded: "«{{name}}» no está entre los documentos de esta sesión.",
    executable: "La aplicación solo abre documentos con otros programas, así que «{{name}}» no se abrió. Puedes mostrarlo en su carpeta.",
    unreadable: "No se pudo leer «{{name}}». Revisa sus permisos.",
    openFailed: "El sistema no pudo abrir «{{name}}».",
    revealFailed: "El gestor de archivos no pudo mostrar «{{name}}».",
    storageReadOnly: "El guardado está desactivado, así que «{{name}}» no se pudo sumar a los documentos de la sesión.",
    storage: "No se pudo guardar «{{name}}» entre los documentos de la sesión.",
    internal: "Algo salió mal con «{{name}}». Inténtalo de nuevo.",
    clipboard: "No se pudo copiar la ruta.",
    unexpected: "Algo salió mal con «{{name}}». Inténtalo de nuevo.",
  },
  shortcuts: {
    show: "Documentos de la sesión (panel lateral)",
    previousImage: "Imagen anterior",
    nextImage: "Imagen siguiente",
  },
};
