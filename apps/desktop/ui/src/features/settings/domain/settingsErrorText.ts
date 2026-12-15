import type { TFunction } from "i18next";
import type { SettingsFailure } from "./types";

type FieldErrorKey =
  | "shell"
  | "lspIdleGraceSecs"
  | "stall"
  | "resourceTotalRefreshSecs"
  | "fontFamily"
  | "fontSize"
  | "scrollback"
  | "color"
  | "binding"
  | "languageServer"
  | "model"
  | "assistantTimeout";

/** Which translated hint fits a setting the backend refused (`terminal.theme.background` → `color`). */
function fieldErrorKey(field: string): FieldErrorKey | null {
  if (field === "general.shell") return "shell";
  if (field === "general.lspIdleGraceSecs") return "lspIdleGraceSecs";
  if (field.startsWith("general.stall")) return "stall";
  if (field === "general.resourceTotalRefreshSecs") return "resourceTotalRefreshSecs";
  if (field === "terminal.fontFamily") return "fontFamily";
  if (field === "terminal.fontSize") return "fontSize";
  if (field === "terminal.scrollback") return "scrollback";
  if (field.startsWith("terminal.theme")) return "color";
  if (field.startsWith("keybindings")) return "binding";
  if (field.startsWith("languageServers")) return "languageServer";
  if (field === "assistant.claudeModel" || field === "assistant.codexModel") return "model";
  if (field === "assistant.timeoutSecs") return "assistantTimeout";
  return null;
}

/** The translated text of a refused change: the field's own hint when the backend names it. */
export function settingsErrorText(t: TFunction, failure: SettingsFailure): string {
  if (failure.kind === "invalidInput" && failure.field) {
    const key = fieldErrorKey(failure.field);
    if (key) return t(`settings.fieldErrors.${key}`);
  }
  return t(`settings.errors.${failure.kind}`);
}
