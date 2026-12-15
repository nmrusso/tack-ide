import { create } from "zustand";
import * as api from "@/features/inbox/adapters/inboxApi";
import {
  followCurrent,
  inboxItems,
  keyOf,
  NO_REQUESTS,
  PAUSE_MS,
  pruneByKeys,
  requestKey,
  sameOrder,
  withSession,
  type CurrentOrigin,
  type InboxTarget,
  type QuestionDraft,
  type RequestKey,
  type RequestsBySession,
} from "@/features/inbox/domain/requests";
import type { InboxError, PendingRequest, PendingRequestsChange, RequestAnswer } from "@/features/inbox/domain/types";
import { omitKey } from "@/shared/lib/records";

interface InboxState {
  /** Pending requests by session, oldest first; a session with none has no entry. */
  bySession: RequestsBySession;
  /** The first list answered (until then the counter says nothing). */
  loaded: boolean;
  isOpen: boolean;
  /** The request the inbox keys act on (`A`, `D`, `Enter`); `null` when there is none. */
  current: RequestKey | null;
  /** How `current` became current: keys act on it only once it is `chosen`. */
  currentOrigin: CurrentOrigin;
  /** The open list just moved: for a short pause the pointer presses nothing in it. */
  settling: boolean;
  /** Answers on their way. */
  sending: Readonly<Record<RequestKey, true>>;
  /** Why the backend refused an answer (the request stays). */
  errors: Readonly<Record<RequestKey, InboxError>>;
  /** What the user typed to tell the agent why it is denied (or, for a plan, the feedback). */
  denyMessages: Readonly<Record<RequestKey, string>>;
  /** A question request's answers being written, by question index (kept while the inbox is closed). */
  questionDrafts: Readonly<Record<RequestKey, Readonly<Record<number, QuestionDraft>>>>;
  /** Lists every pending request, keeping what was heard live meanwhile. */
  load: () => Promise<void>;
  /** Follows one `pending-requests-changed` event: the session's list is replaced. */
  apply: (change: PendingRequestsChange) => void;
  /**
   * Answers a request once (a second answer while one is on its way is ignored). Answered or
   * answered elsewhere (`notFound`, `gone`): it leaves at once; refused: it stays, with why.
   * Resolves to whether it left.
   */
  answer: (sessionId: string, requestId: string, answer: RequestAnswer) => Promise<boolean>;
  /** Opens the inbox on `target` (else on the current request, else the oldest one), with its pause. */
  open: (target?: InboxTarget) => void;
  close: () => void;
  /** The user chooses a request. */
  setCurrent: (key: RequestKey) => void;
  /**
   * The user chooses the next (`1`) or previous (`-1`) request; it never wraps. When the current one
   * came up by itself, either step chooses it.
   */
  move: (step: 1 | -1) => void;
  /** Starts the open list's pause, or starts it over. */
  pause: () => void;
  setDenyMessage: (key: RequestKey, message: string) => void;
  setQuestionDraft: (key: RequestKey, index: number, draft: QuestionDraft) => void;
}

const INITIAL = {
  bySession: {},
  loaded: false,
  isOpen: false,
  current: null,
  currentOrigin: "byItself",
  settling: false,
  sending: {},
  errors: {},
  denyMessages: {},
  questionDrafts: {},
} satisfies Partial<InboxState>;

export const useInboxStore = create<InboxState>()((set, get) => {
  /** Sessions changed by events while a list is on its way (theirs is newer than the list's). */
  let heardWhileListing: Set<string> | null = null;

  let pauseTimer: ReturnType<typeof setTimeout> | undefined;

  const pause = () => {
    if (!get().isOpen) return;
    clearTimeout(pauseTimer);
    set({ settling: true });
    pauseTimer = setTimeout(() => {
      set((state) => ({ settling: false, currentOrigin: state.currentOrigin === "next" ? "chosen" : state.currentOrigin }));
    }, PAUSE_MS);
  };

  /** How `current` is current in the new lists; an answered request is still being sent when it leaves. */
  const originOf = (state: InboxState, current: RequestKey | null): CurrentOrigin => {
    if (current === state.current) return state.currentOrigin;
    return state.current !== null && state.sending[state.current] ? "next" : "byItself";
  };

  /** The new lists, with the current request followed and stale per-request state dropped. */
  const replace = (bySession: RequestsBySession) => {
    if (!sameOrder(get().bySession, bySession)) pause();
    set((state) => {
      const current = followCurrent(state.current, state.bySession, bySession);
      return {
        bySession,
        current,
        currentOrigin: originOf(state, current),
        errors: pruneByKeys(state.errors, bySession),
        denyMessages: pruneByKeys(state.denyMessages, bySession),
        questionDrafts: pruneByKeys(state.questionDrafts, bySession),
      };
    });
  };

  const drop = (sessionId: string, requestId: string) => {
    const requests = get().bySession[sessionId] ?? NO_REQUESTS;
    replace(withSession(get().bySession, sessionId, requests.filter((r) => r.id !== requestId)));
  };

  return {
    ...INITIAL,
    load: async () => {
      const heard = new Set<string>();
      heardWhileListing = heard;
      try {
        const listed = await api.listPendingRequests();
        let next: RequestsBySession = {};
        for (const request of listed) {
          if (heard.has(request.sessionId)) continue;
          next = { ...next, [request.sessionId]: [...(next[request.sessionId] ?? NO_REQUESTS), request] };
        }
        for (const sessionId of heard) next = withSession(next, sessionId, get().bySession[sessionId] ?? NO_REQUESTS);
        replace(next);
      } catch (error) {
        console.warn("cannot list the pending requests", error);
      } finally {
        if (heardWhileListing === heard) heardWhileListing = null;
        set({ loaded: true });
      }
    },
    apply: ({ sessionId, requests }) => {
      heardWhileListing?.add(sessionId);
      replace(withSession(get().bySession, sessionId, requests));
    },
    answer: async (sessionId, requestId, answer) => {
      const key = requestKey(sessionId, requestId);
      if (get().sending[key]) return false;
      pause(); // "Sending…" moves what is around it, and so does a refusal.
      set((state) => ({ sending: { ...state.sending, [key]: true }, errors: omitKey(state.errors, key) }));
      try {
        await api.answerPendingRequest(sessionId, requestId, answer);
        drop(sessionId, requestId);
        return true;
      } catch (error) {
        if (api.isInboxCommandError(error) && (error.kind === "notFound" || error.kind === "gone")) {
          drop(sessionId, requestId);
          return true;
        }
        const refusal = api.isInboxCommandError(error)
          ? { kind: error.kind, message: error.message }
          : { kind: "internal" as const, message: String(error) };
        pause();
        set((state) => ({ errors: { ...state.errors, [key]: refusal } }));
        return false;
      } finally {
        set((state) => ({ sending: omitKey(state.sending, key) }));
      }
    },
    open: (target) => {
      const items = inboxItems(get().bySession).map(keyOf);
      let current = get().current !== null && items.includes(get().current ?? "") ? get().current : (items[0] ?? null);
      if (target && "requestId" in target) {
        const wanted = requestKey(target.sessionId, target.requestId);
        if (items.includes(wanted)) current = wanted;
      } else if (target) {
        const first = get().bySession[target.sessionId]?.[0];
        if (first) current = keyOf(first);
      }
      set({ isOpen: true, current, currentOrigin: "next" });
      pause(); // It came up under the pointer, with requests nobody has looked at yet.
    },
    close: () => {
      set({ isOpen: false });
    },
    setCurrent: (key) => {
      set({ current: key, currentOrigin: "chosen" });
    },
    move: (step) => {
      const items = inboxItems(get().bySession).map(keyOf);
      if (items.length === 0) return;
      const index = get().current === null ? -1 : items.indexOf(get().current ?? "");
      const distance = get().currentOrigin === "byItself" ? 0 : step;
      const next = index < 0 ? 0 : Math.min(items.length - 1, Math.max(0, index + distance));
      set({ current: items[next] ?? null, currentOrigin: "chosen" });
    },
    pause,
    setDenyMessage: (key, message) => {
      set((state) => ({ denyMessages: { ...state.denyMessages, [key]: message } }));
    },
    setQuestionDraft: (key, index, draft) => {
      set((state) => ({
        questionDrafts: { ...state.questionDrafts, [key]: { ...state.questionDrafts[key], [index]: draft } },
      }));
    },
  };
});

/** How many requests a session has waiting (`agentId`: only that subagent's). */
export function useSessionPendingCount(sessionId: string, agentId?: string): number {
  return useInboxStore((s) => {
    const requests = s.bySession[sessionId] ?? NO_REQUESTS;
    return agentId === undefined ? requests.length : requests.filter((r) => r.agentId === agentId).length;
  });
}

/** The request a subagent has waited the longest for, if any (live). */
export function useSubagentRequest(sessionId: string, agentId: string): PendingRequest | undefined {
  return useInboxStore((s) => s.bySession[sessionId]?.find((request) => request.agentId === agentId));
}
