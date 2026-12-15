import { useProjectsStore } from "@/features/projects";
import { applyPaneLayout, paneLayoutJson } from "@/features/layout";
import {
  activateSession,
  closeSession,
  handleSessionChange,
  sessionErrorText,
  sessionsOfProject,
  toSessionErrorKind,
  validateSessionName,
  type SessionErrorKind,
} from "@/features/sessions";
import * as api from "@/features/session-sets/adapters/sessionSetsApi";
import { activeSetOf } from "@/features/session-sets/domain/sessionSets";
import type { SessionSetRestore, SessionSetView } from "@/features/session-sets/domain/types";
import { findSet, useSessionSetsStore } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";
import { launchEntry, noticeText, type EntryNotice } from "./launchEntry";
import { parseSetLayout, placeBeside, remapSetLayout, singlePaneLayout } from "./setLayout";

/**
 * Session sets on the UI side (TECHNICAL.md §3.5 "Session sets"): save a project's open sessions
 * under a name (parking them, or keeping them open), and bring a set back — every session resumed
 * in its own conversation where it ran, the panes arranged as saved. Decisions:
 * - Restoring when the project has open sessions asks first (save them as a set, close them, or keep
 *   them alongside); with none open it restores right away.
 * - Entries come back one after another, like the startup restore. `resume` resumes the
 *   conversation; if that fails — refused, or its CLI ends with an error within
 *   `RESUME_GRACE_MS` (the conversation is gone) — the session starts fresh. `fresh` starts fresh.
 * - The saved arrangement replaces the project's panes, unless the open sessions are kept alongside:
 *   then it goes beside their panes, which stay as they are. The session of its focused pane (else
 *   the first restored) takes the keyboard.
 * - What did not come back as saved is said once, in one toast, and in each session's terminal.
 */

/** What happens to the project's open sessions before a set is restored. */
export type BeforeRestore =
  | { kind: "save"; name: string }
  | { kind: "update"; setId: string }
  | { kind: "close" }
  | { kind: "keep" };

/** Where "save" puts the project's open sessions: a new set, or the set it updates. */
export type SaveTarget = { kind: "new"; name: string } | { kind: "update"; setId: string };

const t = i18n.t.bind(i18n);

const sets = () => useSessionSetsStore.getState();

const errorText = (kind: SessionErrorKind): string => sessionErrorText(t, kind);

/** The sets whose sessions are open now: their project's active set, if any. */
export function activeSetIn(projectId: string): SessionSetView | null {
  const open = new Set(sessionsOfProject(projectId).map((s) => s.id));
  return activeSetOf(sets().byProject[projectId] ?? [], open);
}

/** Opens the save dialog for the project (`update`: "Save current set", into its active set). */
export function openSaveSetDialog(projectId: string, mode: "new" | "update" = "new"): void {
  if (sessionsOfProject(projectId).length === 0) return;
  sets().openDialog({ kind: "save", projectId, mode: mode === "update" && activeSetIn(projectId) ? "update" : "new" });
}

/** Restore asked (sidebar, palette): asks first when the project has open sessions. */
export function requestRestoreSet(setId: string, forget = false): void {
  const set = findSet(setId);
  if (!set) return;
  if (sessionsOfProject(set.projectId).length > 0) {
    sets().openDialog({ kind: "restore", setId, forget });
    return;
  }
  void restoreSessionSet(setId, { forget, before: { kind: "keep" } }).then((refused) => {
    if (refused) showToast(t("sessionSets.restore.refused", { name: set.name, reason: errorText(refused) }), "warning");
  });
}

/** The project's sessions were saved and closed by the backend: they go now, not on its event. */
export function forgetParked(sessionIds: readonly string[], projectId: string): void {
  for (const sessionId of sessionIds) handleSessionChange({ change: "closed", sessionId, projectId });
}

/**
 * Saves the project's open sessions with the panes as they are: as a new set or into an existing
 * one. Without `keepOpen` they are closed (their processes stop; each conversation stays
 * resumable). Resolves to why it was refused, or `null`.
 */
export async function saveSessionSet(
  projectId: string,
  target: SaveTarget,
  keepOpen: boolean,
): Promise<SessionErrorKind | null> {
  if (target.kind === "new") {
    const invalid = validateSessionName(target.name);
    if (invalid) return invalid;
  }
  const parked = sessionsOfProject(projectId).map((s) => s.id);
  const layoutJson = paneLayoutJson(projectId);
  let saved: SessionSetView;
  try {
    saved =
      target.kind === "new"
        ? await api.saveSessionSet({ projectId, name: target.name.trim(), layoutJson, closeSessions: !keepOpen })
        : await api.updateSessionSet({ setId: target.setId, layoutJson, closeSessions: !keepOpen });
  } catch (error) {
    return toSessionErrorKind(error);
  }
  sets().put(saved);
  if (!keepOpen) forgetParked(parked, projectId);
  const key = keepOpen ? "sessionSets.save.savedOpen" : "sessionSets.save.savedParked";
  showToast(t(key, { name: saved.name, count: saved.sessionCount }));
  return null;
}

export async function renameSessionSet(setId: string, name: string): Promise<SessionErrorKind | null> {
  const invalid = validateSessionName(name);
  if (invalid) return invalid;
  try {
    sets().put(await api.renameSessionSet(setId, name.trim()));
    return null;
  } catch (error) {
    return toSessionErrorKind(error);
  }
}

export async function deleteSessionSet(setId: string): Promise<SessionErrorKind | null> {
  try {
    await api.deleteSessionSet(setId);
  } catch (error) {
    const kind = toSessionErrorKind(error);
    if (kind !== "notFound") return kind;
  }
  sets().drop(setId);
  return null;
}

/** Makes room for the set: the project's open sessions are saved, closed or kept. */
async function settleOpenSessions(projectId: string, before: BeforeRestore): Promise<SessionErrorKind | null> {
  switch (before.kind) {
    case "keep":
      return null;
    case "save":
      return saveSessionSet(projectId, { kind: "new", name: before.name }, false);
    case "update":
      return saveSessionSet(projectId, { kind: "update", setId: before.setId }, false);
    case "close":
      for (const session of sessionsOfProject(projectId)) await closeSession(session.id);
      return null;
  }
}

/**
 * The panes once a set is back: its saved arrangement (sessions renamed to the restored ones) in
 * place of the project's, or — with `keepPanes` — beside the panes shown now (a set saved without
 * an arrangement brings its first session's pane).
 */
function arrangement(
  projectId: string,
  layoutJson: string,
  slots: ReadonlyMap<string, string>,
  keepPanes: boolean,
): Record<string, unknown> | null {
  const restored = remapSetLayout(layoutJson, slots);
  if (!keepPanes) return restored;
  const first = [...slots.values()][0];
  const added = restored ?? (first ? singlePaneLayout(first) : null);
  const current = parseSetLayout(paneLayoutJson(projectId));
  return added && current ? placeBeside(current, added) : added;
}

const restoring = new Set<string>();

/**
 * Brings a set back (see the module's decisions). `forget`: the set is deleted once restored.
 * Resolves to why nothing was restored, or `null` (some entries may still have failed: the toast
 * says which).
 */
export async function restoreSessionSet(
  setId: string,
  options: { forget: boolean; before: BeforeRestore },
): Promise<SessionErrorKind | null> {
  const set = findSet(setId);
  if (!set || restoring.has(setId)) return set ? null : "notFound";
  restoring.add(setId);
  try {
    // Sessions kept open keep their panes: the set's arrangement goes beside them.
    const keepPanes = options.before.kind === "keep" && sessionsOfProject(set.projectId).length > 0;
    const settled = await settleOpenSessions(set.projectId, options.before);
    if (settled) return settled;

    let result: SessionSetRestore;
    try {
      result = await api.restoreSessionSet(setId, options.forget);
    } catch (error) {
      return toSessionErrorKind(error);
    }
    if (result.forgotten) sets().drop(setId);
    // Its entries now point at the new sessions (it is the project's active set): list it again
    // rather than wait for the event.
    void sets().load(set.projectId);

    const nameOf = (slot: string) => {
      const entry = set.entries.find((e) => e.layoutSlot === slot);
      return entry?.name ?? t(`providers.names.${entry?.provider ?? "claude"}`);
    };
    const notices: EntryNotice[] = [];
    const slots = new Map<string, string>();
    const launched: string[] = [];
    for (const entry of result.entries) {
      if (entry.result !== "failed") slots.set(entry.layoutSlot, entry.sessionId);
      const { launched: started } = await launchEntry(entry, nameOf(entry.layoutSlot), notices);
      if (started && entry.result !== "failed") launched.push(entry.sessionId);
    }

    // Its grid is shown first, so the arrangement is laid out at its real size.
    useProjectsStore.getState().setActive(set.projectId);
    const focused = applyPaneLayout(set.projectId, arrangement(set.projectId, result.layoutJson, slots, keepPanes));
    const first = focused ?? launched[0] ?? [...slots.values()][0];
    if (first) activateSession(first);

    const summaryKey = result.forgotten ? "sessionSets.restore.summaryForgotten" : "sessionSets.restore.summary";
    const lines = [
      t(summaryKey, { name: set.name, count: slots.size }),
      ...notices.map(noticeText),
    ];
    showToast(lines.join("\n"), notices.length > 0 ? "warning" : "info");
    return null;
  } finally {
    restoring.delete(setId);
  }
}
