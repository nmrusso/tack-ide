import { NO_RUNS, subagentsActivity, useAgentsStore } from "@/features/agents";
import { isWritingComment } from "@/features/reviews";
import { launchFailureText, sessionStatusTone } from "@/features/session-status";
import * as api from "@/features/session-sets/adapters/sessionSetsApi";
import { openSessionOf, savedSessionOf } from "@/features/session-sets/domain/sessionSets";
import type { SessionSetEntry, SessionSetRestore, SessionSetView } from "@/features/session-sets/domain/types";
import { findSet, useSessionSetsStore, type SaveConcern } from "@/features/session-sets/ui/stores/sessionSetsStore";
import {
  activateSession,
  closeSession,
  findSession,
  focusAfterMenu,
  sessionErrorText,
  sessionLabel,
  sessionsOfProject,
  toSessionErrorKind,
  useSessionsStore,
  type SessionErrorKind,
  type SessionView,
} from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";
import { launchEntry, noticeText, type EntryNotice } from "./launchEntry";
import { deleteSessionSet, forgetParked } from "./sessionSetActions";

/**
 * One session saved for later and opened again (TECHNICAL.md §3.5 "Session sets"). Decisions:
 * - Saving asks nothing unless it stops or loses something (`saveConcerns`); then it closes that
 *   session only, and its toast offers to undo it.
 * - Opening brings back that session beside the open ones, which keep their panes: it shows where a
 *   session picked in the sidebar does. No question either.
 * - It leaves the saved ones only once it is back: its CLI reports the same conversation, or the grace
 *   period passes. When its conversation cannot be resumed it starts fresh, with the sets' notices,
 *   and stays saved; when nothing can start, what was opened is closed and it stays saved.
 * - One that is open already (its conversation runs in an open session) is shown, not opened twice.
 */

const t = i18n.t.bind(i18n);

const sets = () => useSessionSetsStore.getState();

/** What saving `session` for later stops or loses, to ask before. */
function saveConcerns(session: SessionView): SaveConcern[] {
  const tone = sessionStatusTone(session.status, subagentsActivity(useAgentsStore.getState().runs[session.id] ?? NO_RUNS));
  const concerns: SaveConcern[] = [];
  if (tone === "waiting") concerns.push("waiting");
  else if (tone === "working" || tone === "background") concerns.push("working");
  if (!session.providerSessionId) concerns.push("noConversation");
  if (isWritingComment(session.id)) concerns.push("comment");
  return concerns;
}

/** "Save for later" (the session's menu, its pane's header, the palette): asks first only when something is lost. */
export function requestSaveForLater(sessionId: string): void {
  const session = findSession(sessionId);
  if (!session) return;
  const concerns = saveConcerns(session);
  if (concerns.length > 0) {
    sets().openDialog({ kind: "saveForLater", sessionId, concerns });
    return;
  }
  const name = sessionLabel(t, session);
  void saveSessionForLater(sessionId).then((refused) => {
    if (refused) {
      showToast(t("sessionSets.later.saveFailed", { name, reason: sessionErrorText(t, refused) }), "warning");
    }
  });
}

const saving = new Set<string>();

/**
 * Saves the session under its name and closes it, it alone. Resolves to why it was refused (then it
 * stays open), or `null`.
 */
export async function saveSessionForLater(sessionId: string): Promise<SessionErrorKind | null> {
  const session = findSession(sessionId);
  if (!session || saving.has(sessionId)) return null;
  const typingThere = useSessionsStore.getState().activeId === sessionId;
  saving.add(sessionId);
  let saved: SessionSetView;
  try {
    saved = await api.saveSessionForLater(sessionId);
  } catch (error) {
    return toSessionErrorKind(error);
  } finally {
    saving.delete(sessionId);
  }
  sets().put(saved);
  forgetParked([sessionId], session.projectId);
  // The session that takes its place takes the keyboard too.
  if (typingThere) focusAfterMenu();
  showToast(t("sessionSets.later.savedToast", { name: saved.name }), "info", {
    label: t("sessionSets.later.undo"),
    run: () => {
      void openSavedSession(saved.id);
    },
  });
  return null;
}

/** Opens a session saved for later (see the module's decisions). What goes wrong is said in a toast. */
export async function openSavedSession(setId: string): Promise<void> {
  const set = findSet(setId);
  const entry = set && savedSessionOf(set);
  if (!entry || sets().opening.includes(setId)) return;
  const alreadyOpen = openSessionOf(entry, sessionsOfProject(set.projectId));
  if (alreadyOpen) {
    activateSession(alreadyOpen.id);
    await leaveSaved(setId);
    return;
  }
  sets().setOpening(setId, true);
  try {
    if (await bringBack(set, entry)) await leaveSaved(setId);
  } finally {
    sets().setOpening(setId, false);
  }
}

/** It is open: no longer saved. If that fails it stays listed, and opening it shows the open one. */
async function leaveSaved(setId: string): Promise<void> {
  const refused = await deleteSessionSet(setId);
  if (refused) console.warn("cannot take an opened session off the saved ones", refused);
}

/** Says it could not be opened, and that it is still saved. */
function sayNotOpened(set: SessionSetView, reason: string): void {
  showToast([t("sessionSets.later.openFailed", { name: set.name, reason }), t("sessionSets.later.stillSaved")].join("\n"), "warning");
}

/** Restores and launches the saved session. Resolves to whether it is back as it was saved. */
async function bringBack(set: SessionSetView, saved: SessionSetEntry): Promise<boolean> {
  let restored: SessionSetRestore;
  try {
    restored = await api.restoreSessionSet(set.id, false);
  } catch (error) {
    sayNotOpened(set, sessionErrorText(t, toSessionErrorKind(error)));
    return false;
  }
  const [entry] = restored.entries;
  if (!entry) return false;
  if (entry.result === "failed") {
    sayNotOpened(set, sessionErrorText(t, entry.error));
    return false;
  }

  const { sessionId } = entry;
  const notices: EntryNotice[] = [];
  const { back } = await launchEntry(entry, set.name, notices, {
    isBack: (session) =>
      session.providerSessionId === saved.conversationId &&
      (session.status.state === "idle" || session.status.state === "working" || session.status.state === "waiting"),
    onLateNotice: (notice) => {
      if (!closeUnstarted(set, sessionId, notice)) sayNotices([notice]);
    },
  });
  const unstarted = notices.find((notice) => notice.kind === "failed");
  if (closeUnstarted(set, sessionId, unstarted)) return false;
  activateSession(sessionId);
  sayNotices(notices);
  return back;
}

/** What did not come back as saved, in one toast: without its conversation, it is still saved. */
function sayNotices(notices: readonly EntryNotice[]): void {
  if (notices.length === 0) return;
  const lines = notices.map(noticeText);
  if (notices.some((notice) => notice.kind === "resumeFailed")) lines.push(t("sessionSets.later.stillSaved"));
  showToast(lines.join("\n"), "warning");
}

/**
 * Closes a session whose CLI could not start, resumed nor fresh, and says why: it is only saved again.
 * `false` when it did start.
 */
function closeUnstarted(set: SessionSetView, sessionId: string, notice: EntryNotice | undefined): boolean {
  const status = findSession(sessionId)?.status;
  const failure = status?.state === "failed" ? t("sessionSets.later.notStarted", { reason: launchFailureText(t, status.failure) }) : null;
  const reason = notice?.kind === "failed" ? notice.reason : failure;
  if (!reason) return false;
  void closeSession(sessionId);
  sayNotOpened(set, reason);
  return true;
}
