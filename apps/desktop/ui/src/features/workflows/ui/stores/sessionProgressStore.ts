import { create } from "zustand";
import type { TaskProgressView } from "@/bindings";
import { filterRecord, omitKey } from "@/shared/lib/records";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";
import { onSessionClosed } from "@/shared/lib/sessionClosed";
import * as api from "@/features/workflows/adapters/workflowsApi";
import { locationKey } from "../../domain/progress";
import type { WorkflowLocation } from "../../domain/types";

/**
 * The `done/total` of each session's plan, for the mini badge next to it in the sessions list
 * (TECHNICAL.md §5). Read per location (working tree + branch + session name), so sessions working
 * in the same place share one read. Read again only when the location's artifacts change
 * (`artifacts-changed`; without a profile that is the profile appearing), never on a status change.
 * A place is kept while an open session works there: one a session left, or a closed session's, goes.
 */

interface SessionProgressState {
  /** By location key; `null` when the location has no task list (or it cannot be read). */
  progress: Readonly<Record<string, TaskProgressView | null>>;
  loadStates: Readonly<Record<string, LoadState>>;
  /** Where each open session works now (what `refreshRoot` reads again). */
  places: Readonly<Record<string, WorkflowLocation>>;
  /**
   * `sessionId` works at `location`: its progress is read unless it was read, or is being read,
   * already. The session's previous place is forgotten if no other session works there.
   */
  ensure: (sessionId: string, location: WorkflowLocation) => void;
  /** The artifacts of the working tree `root` changed: every place a session works at there is read again. */
  refreshRoot: (root: string) => void;
  /** A session closed: its place goes unless another session works there. */
  forget: (sessionId: string) => void;
}

/** Whether a session other than `sessionId` works at `key`. */
function isShared(places: SessionProgressState["places"], key: string, sessionId: string): boolean {
  return Object.entries(places).some(([other, place]) => other !== sessionId && locationKey(place) === key);
}

export const useSessionProgressStore = create<SessionProgressState>()((set, get) => {
  const loader = createKeyedLoader<WorkflowLocation, TaskProgressView | null>({
    key: locationKey,
    // No profile, no git, a path variable without value…: no badge.
    fetch: (location) => api.readPlanProgress(location).catch(() => null),
    stateOf: (key) => get().loadStates[key],
    onStart: (key) => {
      set((state) => ({ loadStates: { ...state.loadStates, [key]: "loading" } }));
    },
    onLoad: (key, progress) => {
      set((state) => ({
        progress: { ...state.progress, [key]: progress },
        loadStates: { ...state.loadStates, [key]: "loaded" },
      }));
    },
    onFail: (key) => {
      set((state) => ({
        progress: { ...state.progress, [key]: null },
        loadStates: { ...state.loadStates, [key]: "failed" },
      }));
    },
  });

  /** The places being read (one no session works at any more too, until its read ends). */
  const running = new Map<string, { again: boolean }>();

  /**
   * Reads a place, never twice at once: while a read of it is running it is not started again nor
   * thrown away (changes could keep it from ever ending), but ends, then the place is read once more.
   */
  const read = async (location: WorkflowLocation): Promise<void> => {
    const key = locationKey(location);
    if (running.has(key)) {
      running.set(key, { again: true });
      return;
    }
    running.set(key, { again: false });
    await loader.load(location);
    const again = running.get(key)?.again ?? false;
    running.delete(key);
    if (again) await read(location);
  };

  /** `sessionId` leaves its place: forgotten unless another session works there. */
  const leave = (sessionId: string) => {
    const place = get().places[sessionId];
    set((state) => ({ places: omitKey(state.places, sessionId) }));
    if (!place) return;
    const key = locationKey(place);
    if (isShared(get().places, key, sessionId)) return;
    loader.forget(key);
    if (running.has(key)) running.set(key, { again: false });
    set((state) => ({ progress: omitKey(state.progress, key), loadStates: omitKey(state.loadStates, key) }));
  };

  return {
    progress: {},
    loadStates: {},
    places: {},
    ensure: (sessionId, location) => {
      const current = get().places[sessionId];
      if (current === undefined || locationKey(current) !== locationKey(location)) {
        if (current) leave(sessionId);
        set((state) => ({ places: { ...state.places, [sessionId]: location } }));
      }
      if (get().loadStates[locationKey(location)] === undefined) void read(location);
    },
    refreshRoot: (root) => {
      const here = filterRecord(get().places, (place) => place.root === root);
      const byKey = new Map(Object.values(here).map((place) => [locationKey(place), place]));
      for (const place of byKey.values()) void read(place);
    },
    forget: leave,
  };
});

onSessionClosed((sessionId) => {
  useSessionProgressStore.getState().forget(sessionId);
});
