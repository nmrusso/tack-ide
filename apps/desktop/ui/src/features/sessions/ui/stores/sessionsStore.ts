import { create } from "zustand";
import type { SessionStatusView } from "@/bindings";
import { byTabOrder, successorOf, type ProjectOrder } from "../../domain/sidebarOrder";
import type { SessionView } from "../../domain/types";

/**
 * The open sessions and which one is active. Pure state that reads no other store: the actions that
 * talk to the backend and the terminal pool live in `ui/actions/sessionActions.ts`, the ones
 * that move the active project and the work context along in `workContextActions.ts`. UI flags
 * (dialog, rename) live in `sessionsUiStore`, detected providers in the providers feature.
 */
interface SessionsState {
  /** Open sessions, in tab order (`sidebarOrder` groups them by project, as the sidebar shows them). */
  sessions: SessionView[];
  /** The backend's open sessions were listed (until then a saved layout cannot tell stale ones). */
  loaded: boolean;
  /** The session of the focused pane; `null` while the focused pane is empty. */
  activeId: string | null;
  /** Bumped on every activation so the active terminal takes the focus, even if it was active already. */
  focusRequest: number;
  /** Adds a session (in tab order) or updates the one with its id. The first one becomes active. */
  upsert: (session: SessionView) => void;
  setStatus: (sessionId: string, status: SessionStatusView) => void;
  setName: (sessionId: string, name: string | null) => void;
  /** The CLI's own session id became known or changed (Codex's first turn, `/clear`). */
  setProviderSessionId: (sessionId: string, providerSessionId: string) => void;
  /** Its main agent moved into another worktree, and the worktree it works in is `workWorktree` (`workContextChanged`). */
  setWorktrees: (sessionId: string, worktreePath: string, workWorktree: string | null) => void;
  /**
   * Forgets a closed session; if it was active, the next one of its project (or the previous one,
   * or else the next one in the sidebar, ordered by `projects`) takes over.
   */
  remove: (sessionId: string, projects: ProjectOrder) => void;
  /** New tab positions (`tabOrder`) by session id; sessions not listed keep theirs. */
  setOrder: (order: readonly Pick<SessionView, "id" | "tabOrder">[]) => void;
  /**
   * Makes a known session the active one and asks for its terminal's focus; the pane grid follows.
   * A setter only: `activateSession` (workContextActions.ts) also moves the active project along.
   */
  activate: (sessionId: string) => void;
  /** The focused pane shows no session (it takes the keyboard instead of a terminal). */
  clearActive: () => void;
  setLoaded: () => void;
}

const INITIAL = {
  sessions: [],
  loaded: false,
  activeId: null,
  focusRequest: 0,
} satisfies Partial<SessionsState>;

export const useSessionsStore = create<SessionsState>()((set, get) => {
  const update = (sessionId: string, change: Partial<SessionView>) => {
    set((state) => ({
      sessions: state.sessions.map((s) => (s.id === sessionId ? { ...s, ...change } : s)),
    }));
  };

  return {
    ...INITIAL,
    upsert: (session) => {
      set((state) => {
        if (state.sessions.some((s) => s.id === session.id)) {
          return {
            sessions: state.sessions
              .map((s) => (s.id === session.id ? session : s))
              .sort(byTabOrder),
          };
        }
        return {
          sessions: [...state.sessions, session].sort(byTabOrder),
          activeId: state.activeId ?? session.id,
        };
      });
    },
    setStatus: (sessionId, status) => {
      update(sessionId, { status });
    },
    setName: (sessionId, name) => {
      update(sessionId, { name });
    },
    setProviderSessionId: (sessionId, providerSessionId) => {
      update(sessionId, { providerSessionId });
    },
    setWorktrees: (sessionId, worktreePath, workWorktree) => {
      const known = get().sessions.find((s) => s.id === sessionId);
      if (known?.activeWorktree === worktreePath && (known.workWorktree ?? null) === workWorktree) return;
      update(sessionId, { activeWorktree: worktreePath, workWorktree });
    },
    remove: (sessionId, projects) => {
      set((state) => {
        if (!state.sessions.some((s) => s.id === sessionId)) return state;
        const wasActive = state.activeId === sessionId;
        return {
          sessions: state.sessions.filter((s) => s.id !== sessionId),
          activeId: wasActive ? successorOf(state.sessions, sessionId, projects) : state.activeId,
          focusRequest: wasActive ? state.focusRequest + 1 : state.focusRequest,
        };
      });
    },
    setOrder: (order) => {
      const positions = new Map(order.map((s) => [s.id, s.tabOrder]));
      set((state) => ({
        sessions: state.sessions
          .map((s) => {
            const tabOrder = positions.get(s.id);
            return tabOrder === undefined ? s : { ...s, tabOrder };
          })
          .sort(byTabOrder),
      }));
    },
    activate: (sessionId) => {
      if (!get().sessions.some((s) => s.id === sessionId)) return;
      set((state) => ({ activeId: sessionId, focusRequest: state.focusRequest + 1 }));
    },
    clearActive: () => {
      set((state) => ({ activeId: null, focusRequest: state.focusRequest + 1 }));
    },
    setLoaded: () => {
      set({ loaded: true });
    },
  };
});

/** The open session with that id, if any. */
export function findSession(sessionId: string): SessionView | undefined {
  return useSessionsStore.getState().sessions.find((s) => s.id === sessionId);
}
