import { toUiError } from "@/shared/adapters/commandError";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";
import * as api from "../../adapters/sessionsApi";
import { sessionErrorText } from "../i18n/sessionText";
import { activateSession } from "./workContextActions";

/**
 * "Send to session" (click = type; TECHNICAL.md §5): types `text` into a session's prompt (never
 * submitted) and gives its terminal the keyboard, so the user goes on typing the arguments. A
 * refusal (`inputRefused`: starting, waiting for an answer, not running) shows as a toast and leaves
 * the keyboard where it was. Resolves to whether it was typed.
 */
export async function sendToSession(sessionId: string, text: string): Promise<boolean> {
  try {
    await api.typeIntoSession(sessionId, text);
  } catch (error) {
    const { kind } = toUiError(api.isSessionCommandError, error, "sessions: typing into the session");
    showToast(sessionErrorText(i18n.t, kind), "warning");
    return false;
  }
  activateSession(sessionId);
  return true;
}
