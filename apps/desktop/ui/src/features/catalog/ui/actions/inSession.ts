import { blockerOf, type SessionInput } from "@/features/catalog/domain/catalogItems";
import type { CatalogItem } from "@/features/catalog/domain/types";
import { inputBlocker, sendToSession, useSessionsStore, type InputTarget } from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";
import { blockerText, textToType } from "../components/describeCatalog";

/** The session `sessionId` names among `sessions` (`null`: none, or it is gone). */
export function targetOf(sessions: readonly (InputTarget & { id: string })[], sessionId: string | null): InputTarget | null {
  if (sessionId === null) return null;
  return sessions.find((s) => s.id === sessionId) ?? null;
}

/** A session as "Use in session" sees it: its CLI and why that CLI cannot take text now. */
export function sessionInputOf(target: InputTarget | null): SessionInput | null {
  return target === null ? null : { provider: target.provider, blocker: inputBlocker(target) };
}

/**
 * "Use in session": types the item (`/review `, or "Use the reviewer agent to " for an agent) into the
 * session's prompt without submitting it, and its terminal takes the keyboard. When it cannot be
 * typed, a toast says why. Resolves to whether it was typed.
 */
export async function typeItemIntoSession(item: CatalogItem, sessionId: string | null): Promise<boolean> {
  const session = targetOf(useSessionsStore.getState().sessions, sessionId);
  const blocker = blockerOf(item, sessionInputOf(session));
  const text = textToType(i18n.t, item);
  if (blocker !== null || sessionId === null || text === null) {
    if (blocker !== null) showToast(blockerText(i18n.t, blocker), "warning");
    return false;
  }
  return sendToSession(sessionId, text);
}
