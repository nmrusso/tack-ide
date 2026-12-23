import { create } from "zustand";
import * as api from "@/features/agents/adapters/agentsApi";
import type { AgentRun, AgentsChange } from "@/features/agents/domain/types";
import { isAgentClearable, subagentsActivity } from "@/features/agents/domain/agentRuns";
import type { SubagentsActivity } from "@/features/session-status";
import { omitKey, upsertById } from "@/shared/lib/records";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";
import { onSessionClosed } from "@/shared/lib/sessionClosed";

type AgentsLoadState = LoadState;

interface AgentsState {
  /** Subagents by session id, in start order. */
  runs: Readonly<Record<string, readonly AgentRun[]>>;
  loadStates: Readonly<Record<string, AgentsLoadState>>;
  /**
   * The selected subagent (its live view shows in the Subagents tab): the work context on Auto
   * follows its worktree. `null` when none is.
   */
  selected: { sessionId: string; agentId: string } | null;
  /** Lists a session's subagents from the backend, keeping changes heard meanwhile. */
  load: (sessionId: string) => Promise<void>;
  /** Loads a session's subagents unless it was loaded, or is loading, already. */
  ensureLoaded: (sessionId: string) => void;
  /**
   * Subagents the user cleared, by session: a list that was being read while they were cleared
   * does not bring them back. One that works again is no longer one of them.
   */
  dismissed: Readonly<Record<string, readonly string[]>>;
  /**
   * Follows one `agents-changed` event: the run replaces the one with its id, or is appended; a
   * `dismissed` one is dropped, and stays out until it works again.
   */
  apply: (change: AgentsChange) => void;
  /**
   * Clears an ended, stalled or silent subagent from the lists (sidebar and Subagents tab), in the
   * backend first; one at work or waiting for the user is never cleared. If it was the selected one, the selection goes back to its
   * session.
   */
  dismiss: (sessionId: string, agentId: string) => Promise<void>;
  /** Clears every ended subagent of a session, as `dismiss` does; running ones stay. */
  dismissFinished: (sessionId: string) => Promise<void>;
  /** Selects a session's subagent, or none (`null`). */
  select: (sessionId: string, agentId: string | null) => void;
  /** A session closed: its subagents, load state, cleared ids and selection go. */
  forget: (sessionId: string) => void;
}

/** Never a fresh `[]` from a selector (zustand compares by reference). */
export const NO_RUNS: readonly AgentRun[] = [];

/**
 * The listed runs, with the versions heard live while listing (events are the latest word), then
 * the runs only heard live.
 */
function merge(listed: readonly AgentRun[], live: readonly AgentRun[]): AgentRun[] {
  const liveById = new Map(live.map((run) => [run.id, run]));
  const listedIds = new Set(listed.map((run) => run.id));
  return [...listed.map((run) => liveById.get(run.id) ?? run), ...live.filter((run) => !listedIds.has(run.id))];
}

/** `run` is a listed one that cannot be cleared: at work, or waiting for the user. */
function isListedAtWork(state: AgentsState, sessionId: string, agentId: string): boolean {
  const run = state.runs[sessionId]?.find((r) => r.id === agentId);
  return run !== undefined && !isAgentClearable(run);
}

/** `dismissed` without one subagent: the same object when it does not hold it. */
function withoutId(dismissed: AgentsState["dismissed"], sessionId: string, id: string): AgentsState["dismissed"] {
  const ids = dismissed[sessionId];
  return ids?.includes(id) ? { ...dismissed, [sessionId]: ids.filter((other) => other !== id) } : dismissed;
}

/** The state once `ids` of a session are cleared: out of its list, remembered, not selected. */
function withoutRuns(state: AgentsState, sessionId: string, ids: readonly string[]): Partial<AgentsState> {
  if (ids.length === 0) return {};
  const gone = new Set(ids);
  const { selected } = state;
  return {
    runs: { ...state.runs, [sessionId]: (state.runs[sessionId] ?? NO_RUNS).filter((run) => !gone.has(run.id)) },
    dismissed: { ...state.dismissed, [sessionId]: [...(state.dismissed[sessionId] ?? []), ...ids] },
    selected: selected?.sessionId === sessionId && gone.has(selected.agentId) ? null : selected,
  };
}

export const useAgentsStore = create<AgentsState>()((set, get) => {
  const loader = createKeyedLoader<string, AgentRun[]>({
    key: (sessionId) => sessionId,
    fetch: (sessionId) => api.listSessionAgents(sessionId),
    stateOf: (sessionId) => get().loadStates[sessionId],
    onStart: (sessionId) => {
      set((state) => ({ loadStates: { ...state.loadStates, [sessionId]: "loading" } }));
    },
    onLoad: (sessionId, listed) => {
      set((state) => {
        const dismissed = new Set(state.dismissed[sessionId] ?? []);
        const kept = listed.filter((run) => !dismissed.has(run.id));
        return {
          runs: { ...state.runs, [sessionId]: merge(kept, state.runs[sessionId] ?? NO_RUNS) },
          loadStates: { ...state.loadStates, [sessionId]: "loaded" },
        };
      });
    },
    onFail: (sessionId, error) => {
      console.warn("cannot list the session's subagents", error);
      set((state) => ({ loadStates: { ...state.loadStates, [sessionId]: "failed" } }));
    },
  });

  return {
    runs: {},
    loadStates: {},
    selected: null,
    dismissed: {},
    load: loader.load,
    ensureLoaded: (sessionId) => {
      void loader.ensure(sessionId);
    },
    apply: ({ change, sessionId, run }) => {
      if (change === "dismissed") {
        set((state) => withoutRuns(state, sessionId, [run.id]));
        return;
      }
      set((state) => {
        if (isAgentClearable(run) && state.dismissed[sessionId]?.includes(run.id)) return state;
        return {
          runs: { ...state.runs, [sessionId]: upsertById(state.runs[sessionId] ?? NO_RUNS, run) },
          dismissed: withoutId(state.dismissed, sessionId, run.id),
        };
      });
    },
    dismiss: async (sessionId, agentId) => {
      if (isListedAtWork(get(), sessionId, agentId)) return;
      try {
        await api.dismissAgent(sessionId, agentId);
        // It may have worked again before the answer came: it is listed then.
        set((state) => (isListedAtWork(state, sessionId, agentId) ? state : withoutRuns(state, sessionId, [agentId])));
      } catch (error) {
        console.warn("cannot clear the subagent", error);
      }
    },
    dismissFinished: async (sessionId) => {
      try {
        const cleared = await api.dismissFinishedAgents(sessionId);
        set((state) => withoutRuns(state, sessionId, cleared));
      } catch (error) {
        console.warn("cannot clear the finished subagents", error);
      }
    },
    select: (sessionId, agentId) => {
      set({ selected: agentId === null ? null : { sessionId, agentId } });
    },
    forget: (sessionId) => {
      loader.forget(sessionId);
      set((state) => ({
        runs: omitKey(state.runs, sessionId),
        loadStates: omitKey(state.loadStates, sessionId),
        dismissed: omitKey(state.dismissed, sessionId),
        selected: state.selected?.sessionId === sessionId ? null : state.selected,
      }));
    },
  };
});

onSessionClosed((sessionId) => {
  useAgentsStore.getState().forget(sessionId);
});

/** The subagent selected in a session, if one is (and is known). */
export function selectedRunOf(
  state: Pick<AgentsState, "runs" | "selected">,
  sessionId: string | null,
): AgentRun | undefined {
  const { selected } = state;
  if (sessionId === null || selected?.sessionId !== sessionId) return undefined;
  return state.runs[sessionId]?.find((run) => run.id === selected.agentId);
}

/** A session's subagents, in start order (live). */
export function useSessionAgents(sessionId: string): readonly AgentRun[] {
  return useAgentsStore((s) => s.runs[sessionId] ?? NO_RUNS);
}

/** What a session's subagents do, taken together (live). */
export function useSubagentsActivity(sessionId: string): SubagentsActivity {
  return useAgentsStore((s) => subagentsActivity(s.runs[sessionId] ?? NO_RUNS));
}
