import type { Translated } from "@/shared/i18n";
import type { catalogEn } from "./en";

/** Spanish strings of the catalog module (same keys as `catalogEn`). */
export const catalogEs: Translated<typeof catalogEn> = {
  panel: {
    label: "Skills, comandos y agentes",
    loading: "Cargando skills…",
    empty: "Todavía no hay skills, comandos ni agentes aquí.",
    search: "Buscar skills, comandos y agentes",
    noMatches: "Nada coincide con «{{query}}».",
    watchFailed: "Las actualizaciones en vivo están apagadas: los cambios se ven al volver a esta pestaña.",
  },
  source: {
    project: "Proyecto",
    user: "Usuario",
    plugin: "Plugin {{name}}",
    codex: "Codex",
  },
  sourceWord: {
    project: "proyecto",
    user: "usuario",
    plugin: "plugin {{name}}",
    codex: "Codex",
  },
  kind: {
    skill: "Skill",
    command: "Comando",
    agent: "Agente",
    prompt: "Prompt",
    instructions: "Instrucciones",
  },
  kindWord: {
    skill: "skill",
    command: "comando",
    agent: "agente",
    prompt: "prompt",
    instructions: "instrucciones",
  },
  shadowed: "Reemplazado por {{kind}} de {{source}}",
  detail: {
    kindFrom: "{{kind}} · {{source}}",
    back: "Volver a la lista",
    frontmatter: "Frontmatter",
    key: "Campo",
    value: "Valor",
    loading: "Cargando…",
    openInEditor: "Abrir en el editor",
    readOnly: "Solo lectura: este archivo está fuera del proyecto.",
    showWinner: "Ver el que se usa",
  },
  use: {
    button: "Usar en la sesión",
    unavailable: "Usar en la sesión: {{reason}}",
    agentTemplate: "Usa el agente {{name}} para ",
    blocked: {
      noSession: "Abre una sesión para escribir en ella.",
      notInvocable: "Solo el agente usa esta skill; no se puede escribir.",
      instructions: "Codex lee este archivo por su cuenta.",
      otherProvider: "Esto es para {{provider}}; la sesión usa {{current}}.",
      starting: "La sesión todavía se está iniciando.",
      notRunning: "El agente de la sesión no está en ejecución.",
      awaitingAnswer: "La sesión espera tu respuesta primero.",
    },
  },
  errors: {
    invalidInput: "La solicitud no era válida. Inténtalo de nuevo.",
    unknownRoot: "Esta carpeta ya no está abierta en la app.",
    notListed: "Este elemento ya no está en la lista.",
    notFound: "Este archivo ya no existe.",
    tooLarge: "Este archivo es demasiado grande para mostrarlo.",
    io: "No se pudo leer el archivo.",
    watch: "No se pueden seguir las carpetas.",
    internal: "Algo salió mal. Inténtalo de nuevo.",
    unexpected: "Algo salió mal. Inténtalo de nuevo.",
  },
};
