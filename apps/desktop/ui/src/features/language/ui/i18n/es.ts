import type { Translated } from "@/shared/i18n";
import type { languageEn } from "./en";

/** Spanish strings of the `language` module (`language.*` in the catalog). */
export const languageEs: Translated<typeof languageEn> = {
  notice: {
    label: "Falta un servidor de lenguaje",
    title: "{{program}} no está instalado",
    body: "Instálalo para tener ir a la definición, referencias, información al pasar el cursor, diagnósticos y autocompletado en este archivo. La app nunca instala nada por su cuenta.",
    copy: "Copiar el comando de instalación",
    copied: "Copiado",
    dismiss: "Descartar",
  },
  untrusted: {
    title: "El servidor de lenguaje está apagado",
    body: "{{program}} ejecutaría código de esta carpeta, así que solo se inicia en los proyectos en los que confías. Puedes leer y editar el archivo como siempre.",
    dismiss: "Descartar para este proyecto",
    dismissFolder: "Descartar para esta carpeta",
  },
  shortcuts: {
    goToDefinition: "Ir a la definición",
    findReferences: "Buscar referencias",
    closeReferences: "Cerrar la lista de referencias",
  },
  editor: {
    definitionFailed: "No se encontró la definición",
    referencesFailed: "No se encontraron las referencias",
    referenceList: "Referencias",
    close: "Cerrar",
  },
};
