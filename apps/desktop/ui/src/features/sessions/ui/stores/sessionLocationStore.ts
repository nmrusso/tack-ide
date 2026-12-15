import { create } from "zustand";
import * as api from "../../adapters/sessionsApi";
import { isSettled, locationChanged } from "../../domain/sessionLocation";
import type { SessionLocation } from "../../domain/types";
import { useSessionsStore } from "./sessionsStore";
import { omitKey } from "@/shared/lib/records";

/**
 * Where each session's agent works now (its folder and branch, and what placed it there since when),
 * as the backend last answered. A
 * session may move into a worktree after it starts, so the panels that follow the active session
 * (files, changes, artifacts, status bar) read its folder here, falling back to the one it was
 * launched in until the first answer.
 */
interface SessionLocationState {
  locations: Readonly<Record<string, SessionLocation>>;
  /** Asks the backend again where a session works. */
  refresh: (sessionId: string) => Promise<void>;
  /** The backend said where a session works now (`locationChanged`); a read in flight is dropped. */
  set: (sessionId: string, location: SessionLocation) => void;
  forget: (sessionId: string) => void;
}

const isOpen = (sessionId: string) => useSessionsStore.getState().sessions.some((s) => s.id === sessionId);

export const useSessionLocationStore = create<SessionLocationState>()((set) => {
  /**
   * The latest read or event per session: only its answer is kept. Outlives a reset harmlessly: an
   * answer is kept only for a session still open.
   */
  const tickets = new Map<string, number>();
  const remember = (sessionId: string, location: SessionLocation) => {
    if (!isOpen(sessionId)) return;
    set((state) =>
      locationChanged(state.locations[sessionId], location)
        ? { locations: { ...state.locations, [sessionId]: location } }
        : state,
    );
  };
  const nextTicket = (sessionId: string) => {
    const ticket = (tickets.get(sessionId) ?? 0) + 1;
    tickets.set(sessionId, ticket);
    return ticket;
  };

  return {
    locations: {},
    refresh: async (sessionId) => {
      const ticket = nextTicket(sessionId);
      try {
        const location = await api.sessionLocation(sessionId);
        if (tickets.get(sessionId) === ticket) remember(sessionId, location);
      } catch (error) {
        if (!api.isSessionCommandError(error)) console.warn("cannot read where the session works", error);
      }
    },
    set: (sessionId, location) => {
      nextTicket(sessionId);
      remember(sessionId, location);
    },
    forget: (sessionId) => {
      tickets.delete(sessionId);
      set((state) => ({ locations: omitKey(state.locations, sessionId) }));
    },
  };
});

/**
 * Keeps the locations current: read when a session shows up or becomes the active one, and again
 * whenever one settles (started, finished a turn, waits). Returns the function that stops it.
 */
export function followSessionLocations(): () => void {
  const refresh = (sessionId: string) => {
    void useSessionLocationStore.getState().refresh(sessionId);
  };
  const { activeId } = useSessionsStore.getState();
  if (activeId) refresh(activeId);
  return useSessionsStore.subscribe((state, previous) => {
    if (state.activeId && state.activeId !== previous.activeId) refresh(state.activeId);
    if (state.sessions === previous.sessions) return;
    const before = new Map(previous.sessions.map((s) => [s.id, s]));
    for (const session of state.sessions) {
      const old = before.get(session.id);
      if (!old) refresh(session.id);
      else if (old.status.state !== session.status.state && isSettled(session.status.state)) refresh(session.id);
    }
    const open = new Set(state.sessions.map((s) => s.id));
    for (const id of before.keys()) if (!open.has(id)) useSessionLocationStore.getState().forget(id);
  });
}
