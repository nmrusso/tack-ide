import { create } from "zustand";
import { toUiError } from "@/shared/adapters/commandError";
import * as api from "../../adapters/restoreApi";
import { isExplainedRestoreError, type RestoreErrorKind } from "../../domain/restoreErrors";
import type { RestorableSession, RestoredSession } from "../../domain/types";

/**
 * The restore dialog's state (TECHNICAL.md §4.2). Decisions:
 * - "Restore selected" restores the checked sessions one after another (two sessions of a closed
 *   project must not reopen it at the same time), then discards every other listed session
 *   (unchecked or not restorable): the dialog settles the previous run, as `discard` is meant for.
 * - "Not now" closes the dialog and changes nothing: the same sessions are offered next launch.
 * - "Discard all" closes every listed session; none is offered again.
 * A session whose restore fails stays listed (and checked) with the reason, so the user can retry,
 * postpone or discard it.
 */

/** Restores one session; the dialog's caller decides how (and where its output goes). */
export type RestoreFn = (sessionId: string) => Promise<RestoredSession>;

function toRestoreErrorKind(error: unknown): RestoreErrorKind {
  const { kind } = toUiError(api.isSessionCommandError, error, "sessions: restoring");
  if (kind !== "unexpected" && isExplainedRestoreError(kind)) return kind;
  if (kind !== "unexpected") console.warn(`sessions: restoring failed (${kind})`, error);
  return "unexpected";
}

type Phase = "idle" | "loading" | "open" | "closed";

interface RestoreState {
  /** `idle` until asked, `open` while there is something to decide, `closed` once settled. */
  phase: Phase;
  /** The sessions still to decide on, in tab order. */
  sessions: RestorableSession[];
  selectedIds: readonly string[];
  /** A restore or discard is running. */
  busy: boolean;
  /** Why a selected session could not be restored, by session id. */
  failures: Readonly<Record<string, RestoreErrorKind>>;
  /** Why the other sessions could not be discarded. */
  discardError: RestoreErrorKind | null;
  /** Every session restored while the dialog was up (what the app should show next). */
  restored: RestoredSession[];
  /** Asks the backend once per run; opens only when the previous run left sessions open. */
  load: () => Promise<void>;
  toggle: (sessionId: string, selected: boolean) => void;
  /** Restores the selected sessions, then discards the others. Resolves to the ones restored now. */
  restoreSelected: (restore: RestoreFn) => Promise<RestoredSession[]>;
  /** "Not now": nothing changes; the sessions are offered again next launch. */
  postpone: () => void;
  discardAll: () => Promise<void>;
}

const INITIAL = {
  phase: "idle",
  sessions: [],
  selectedIds: [],
  busy: false,
  failures: {},
  discardError: null,
  restored: [],
} satisfies Partial<RestoreState>;

export const useRestoreStore = create<RestoreState>()((set, get) => {
  /** Discards `ids`; `null` when done (or nothing to do), else why not. */
  const discard = async (ids: string[]): Promise<RestoreErrorKind | null> => {
    if (ids.length === 0) return null;
    try {
      await api.discardRestorableSessions(ids);
      return null;
    } catch (error) {
      return toRestoreErrorKind(error);
    }
  };

  return {
    ...INITIAL,
    load: async () => {
      if (get().phase !== "idle") return;
      set({ phase: "loading" });
      try {
        const sessions = await api.listRestorableSessions();
        set({
          phase: sessions.length > 0 ? "open" : "closed",
          sessions,
          selectedIds: sessions.filter((s) => s.restorable).map((s) => s.id),
        });
      } catch (error) {
        console.warn("cannot list the sessions to restore", error);
        set({ phase: "closed" });
      }
    },
    toggle: (sessionId, selected) => {
      const session = get().sessions.find((s) => s.id === sessionId);
      if (!session?.restorable) return;
      set((state) => ({
        selectedIds: selected
          ? state.sessions.filter((s) => s.id === sessionId || state.selectedIds.includes(s.id)).map((s) => s.id)
          : state.selectedIds.filter((id) => id !== sessionId),
      }));
    },
    restoreSelected: async (restore) => {
      if (get().busy) return [];
      const { sessions, selectedIds } = get();
      const chosen = sessions.filter((s) => s.restorable && selectedIds.includes(s.id));
      const others = sessions.filter((s) => !chosen.includes(s));
      set({ busy: true, failures: {}, discardError: null });

      const done: RestoredSession[] = [];
      const failures: Record<string, RestoreErrorKind> = {};
      for (const session of chosen) {
        try {
          done.push(await restore(session.id));
        } catch (error) {
          failures[session.id] = toRestoreErrorKind(error);
        }
      }
      const discardError = await discard(others.map((s) => s.id));

      const remaining = sessions.filter(
        (s) => s.id in failures || (discardError !== null && others.includes(s)),
      );
      set((state) => ({
        busy: false,
        phase: remaining.length > 0 ? "open" : "closed",
        sessions: remaining,
        selectedIds: remaining.filter((s) => s.id in failures).map((s) => s.id),
        failures,
        discardError,
        restored: [...state.restored, ...done],
      }));
      return done;
    },
    postpone: () => {
      if (get().busy) return;
      set({ phase: "closed" });
    },
    discardAll: async () => {
      if (get().busy) return;
      set({ busy: true, discardError: null });
      const discardError = await discard(get().sessions.map((s) => s.id));
      set({ busy: false, discardError, ...(discardError ? {} : { phase: "closed" as const }) });
    },
  };
});
