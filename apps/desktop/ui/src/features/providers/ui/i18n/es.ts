import type { Translated } from "@/shared/i18n";
import type { providersEn } from "./en";

/** Spanish strings of the `providers` module (`providers.*` in the catalog). */
export const providersEs: Translated<typeof providersEn> = {
  /** Each provider's name (a session's fallback name, menus, the status bar). */
  names: {
    claude: "Claude",
    codex: "Codex",
  },
  /** The name of each provider's CLI, where the product itself is meant (code assistant). */
  cliNames: {
    claude: "Claude Code",
    codex: "Codex",
  },
  /** The list a model is chosen from (new session, code assistant). */
  models: {
    default: "Predeterminado",
    other: "Otro…",
    otherLabel: "Otro modelo de {{provider}}",
    otherPlaceholder: "Nombre del modelo",
  },
  cli: {
    untested: "Versión no probada (probadas: {{range}})",
    indicator: "Versión de CLI no probada",
    tooltip: "{{provider}} {{version}} no se probó con esta app (probadas: {{range}})",
    body: "La app funciona, pero algunas funciones podrían fallar. Si algo no anda bien, cambia a una versión probada.",
    item: "{{provider}} {{version}} (probadas: {{range}})",
    dismiss: "No volver a avisar",
    dismissNamed: "No volver a avisar sobre {{provider}} {{version}}",
  },
};
