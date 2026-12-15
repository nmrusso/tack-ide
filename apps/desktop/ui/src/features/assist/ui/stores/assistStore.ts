import { create } from "zustand";
import * as api from "@/features/assist/adapters/assistApi";
import type {
  AssistCommandErrorKind,
  AssistFailureKind,
  AssistMode,
  AssistProgress,
  AssistProvider,
  AssistTarget,
  StartAssist,
} from "@/features/assist/domain/types";
import { toUiError } from "@/shared/adapters/commandError";
import { omitKey } from "@/shared/lib/records";
import { sharedSubscription } from "@/shared/lib/subscription";
import { mentionsIn } from "../../domain/mentions";

/** What a new request is about: the file, its language, the target and the code around it. */
export interface AssistInit {
  /** The file's worktree root: the agent's working directory. */
  root: string;
  /** Absolute path of the file. */
  path: string;
  language: string | null;
  target: AssistTarget;
  contextBefore: string;
  contextAfter: string;
}

/**
 * Where a request is: the prompt being written, running, done with a result, or ended with an
 * error.
 */
type AssistPhase = "prompt" | "running" | "done" | "error";

export type AssistResult = { kind: "edit"; replacement: string } | { kind: "ask"; markdown: string };

/** Why a request ended without a result: the backend's kind, or `unexpected` (IPC broke). */
type AssistErrorKind = AssistFailureKind | AssistCommandErrorKind | "unexpected";

export interface AssistError {
  kind: AssistErrorKind;
  /** The backend's message (what to do), shown as the detail. */
  message: string;
}

/** The step the agent is on (`Read` a file, `Grep` a pattern…). */
export interface AssistActivity {
  tool: string;
  target: string | null;
}

/** One assist request of an open file, from its prompt to its result. */
export interface AssistSession extends AssistInit {
  /** Unique per opened session: the editor's widget follows it. */
  key: number;
  mode: AssistMode;
  /** Overrides Settings → Assistant's provider; `null`: the configured one. */
  provider: AssistProvider | null;
  /** The instruction being written. */
  draft: string;
  phase: AssistPhase;
  /** The instruction of the request running or answered. */
  instruction: string;
  /** The attempt the request refines (a follow-up), or `null`. */
  followUp: { previousInstruction: string; previousAnswer: string } | null;
  /** The running request's id; `null` before the backend gives it (or when nothing runs). */
  requestId: string | null;
  /** The agent's text so far. */
  streamed: string;
  activity: AssistActivity | null;
  result: AssistResult | null;
  error: AssistError | null;
}

interface AssistState {
  /** The open request of each file, by absolute path. */
  sessions: Readonly<Partial<Record<string, AssistSession>>>;
  /** Opens the prompt on a file (Edit mode); a file with one open keeps it. Returns the file's session. */
  open: (init: AssistInit) => AssistSession;
  setDraft: (path: string, draft: string) => void;
  setMode: (path: string, mode: AssistMode) => void;
  setProvider: (path: string, provider: AssistProvider | null) => void;
  /** Sends the draft (not when blank). */
  send: (path: string) => Promise<void>;
  /** Refines the last answer with `instruction`. */
  followUp: (path: string, instruction: string) => Promise<void>;
  /** Sends the last instruction again (after an error). */
  retry: (path: string) => Promise<void>;
  /** Back to the prompt with the last instruction to edit. */
  editInstruction: (path: string) => void;
  /** Stops a running request; back to the prompt with its instruction. */
  cancel: (path: string) => void;
  /** Closes the file's request (a running one is cancelled). */
  close: (path: string) => void;
  /** A progress event of some request (the store listens on its own before a request starts). */
  apply: (event: AssistProgress) => void;
}

let nextKey = 0;
/**
 * How many progress steps (text, tool) are kept for requests whose id has not arrived yet. Beyond
 * it, steps are dropped; the end of a request (done, error) is always kept.
 */
export const EARLY_EVENTS_CAP = 500;
/**
 * Events of requests whose id has not arrived yet (it may arrive after their first events). Only
 * kept while a request is starting: once none is, nothing left can claim them.
 */
let early = new Map<string, AssistProgress[]>();
/** How many progress steps `early` holds (towards `EARLY_EVENTS_CAP`). */
let earlySteps = 0;
/** Requests started and not answered yet, by file: their id is still unknown. */
let starting = new Map<string, number>();
/** Requests cancelled before their id arrived, by file and attempt. */
let cancelledEarly = new Set<string>();
let attempts = 0;

function isEnd(event: AssistProgress): boolean {
  return event.kind === "done" || event.kind === "error";
}

function forgetEarly(requestId: string): AssistProgress[] {
  const buffered = early.get(requestId) ?? [];
  early.delete(requestId);
  earlySteps -= buffered.filter((event) => !isEnd(event)).length;
  return buffered;
}

/** A request started and answered (resolve or reject): with none starting, nothing kept is claimable. */
function settled(path: string, attempt: number): void {
  if (starting.get(path) === attempt) starting.delete(path);
  if (starting.size === 0) {
    early = new Map();
    earlySteps = 0;
  }
}

/** Keeps an event of a request whose id may still be on its way. */
function keepEarly(event: AssistProgress): void {
  if (!isEnd(event)) {
    if (earlySteps >= EARLY_EVENTS_CAP) return;
    earlySteps += 1;
  }
  const kept = early.get(event.requestId);
  if (kept) kept.push(event);
  else early.set(event.requestId, [event]);
}

function errorOf(error: unknown): AssistError {
  const failure = toUiError(api.isAssistCommandError, error, "assist: the request");
  // The panel shows the message as detail: an IPC failure has none worth showing.
  return failure.kind === "unexpected" ? { kind: "unexpected", message: "" } : failure;
}

function resultOf(session: AssistSession, event: Extract<AssistProgress, { kind: "done" }>): AssistResult | null {
  if (session.mode === "edit") {
    return typeof event.replacement === "string" ? { kind: "edit", replacement: event.replacement } : null;
  }
  return typeof event.markdown === "string" && event.markdown.trim() ? { kind: "ask", markdown: event.markdown } : null;
}

const RUNNING_RESET = { streamed: "", activity: null, result: null, error: null } as const;

/**
 * The `assist-progress` subscription: started before the first request (an event may arrive before
 * its id does), kept for the next ones; a failed one is tried again by the next request.
 */
const progress = sharedSubscription(
  () =>
    api.onAssistProgress((event) => {
      useAssistStore.getState().apply(event);
    }),
  "assist-progress",
);

export const useAssistStore = create<AssistState>()((set, get) => {
  const update = (path: string, change: (session: AssistSession) => Partial<AssistSession> | null) => {
    set((state) => {
      const session = state.sessions[path];
      if (!session) return state;
      const next = change(session);
      return next ? { sessions: { ...state.sessions, [path]: { ...session, ...next } } } : state;
    });
  };

  /** Runs a request on the session's target; `followUp` refines the last answer. */
  const start = async (path: string, instruction: string, followUp: AssistSession["followUp"]) => {
    const session = get().sessions[path];
    if (!session || !instruction.trim()) return;
    attempts += 1;
    const attempt = attempts;
    starting.set(path, attempt);
    update(path, () => ({ ...RUNNING_RESET, phase: "running", instruction, followUp, requestId: null }));
    const command: StartAssist = {
      mode: session.mode,
      root: session.root,
      filePath: session.path,
      language: session.language,
      target: session.target,
      contextBefore: session.contextBefore,
      contextAfter: session.contextAfter,
      instruction,
      mentions: mentionsIn(instruction),
      followUp,
      ...(session.provider ? { provider: session.provider } : {}),
    };
    let requestId: string;
    try {
      await progress.ensure();
      requestId = await api.startAssist(command);
    } catch (error) {
      const current = starting.get(path) === attempt;
      settled(path, attempt);
      if (!current) return;
      update(path, () => ({ phase: "error", error: errorOf(error) }));
      return;
    }
    const buffered = forgetEarly(requestId);
    const current = starting.get(path) === attempt;
    settled(path, attempt);
    const cancelKey = `${path}\n${attempt}`;
    if (cancelledEarly.has(cancelKey) || !current) {
      cancelledEarly.delete(cancelKey);
      void api.cancelAssist(requestId).catch((error: unknown) => {
        console.warn("cannot cancel the assist request", error);
      });
      return;
    }
    update(path, () => ({ requestId }));
    for (const event of buffered) get().apply(event);
  };

  const stop = (session: AssistSession) => {
    const attempt = starting.get(session.path);
    if (attempt !== undefined) {
      cancelledEarly.add(`${session.path}\n${attempt}`);
      starting.delete(session.path);
    }
    if (session.phase === "running" && session.requestId) {
      void api.cancelAssist(session.requestId).catch((error: unknown) => {
        console.warn("cannot cancel the assist request", error);
      });
    }
  };

  return {
    sessions: {},
    open: (init) => {
      const existing = get().sessions[init.path];
      if (existing) return existing;
      nextKey += 1;
      const session: AssistSession = {
        ...init,
        key: nextKey,
        mode: "edit",
        provider: null,
        draft: "",
        phase: "prompt",
        instruction: "",
        followUp: null,
        requestId: null,
        ...RUNNING_RESET,
      };
      set((state) => ({ sessions: { ...state.sessions, [init.path]: session } }));
      return session;
    },
    setDraft: (path, draft) => {
      update(path, () => ({ draft }));
    },
    setMode: (path, mode) => {
      update(path, (session) => (session.phase === "running" ? null : { mode }));
    },
    setProvider: (path, provider) => {
      update(path, (session) => (session.phase === "running" ? null : { provider }));
    },
    send: (path) => {
      const session = get().sessions[path];
      if (!session || session.phase === "running") return Promise.resolve();
      return start(path, session.draft.trim(), null);
    },
    followUp: (path, instruction) => {
      const session = get().sessions[path];
      if (session?.phase !== "done" || !session.result) return Promise.resolve();
      const previousAnswer = session.result.kind === "edit" ? session.result.replacement : session.result.markdown;
      return start(path, instruction.trim(), { previousInstruction: session.instruction, previousAnswer });
    },
    retry: (path) => {
      const session = get().sessions[path];
      if (!session || session.phase === "running") return Promise.resolve();
      return start(path, session.instruction, session.followUp);
    },
    editInstruction: (path) => {
      update(path, (session) =>
        session.phase === "running" ? null : { ...RUNNING_RESET, phase: "prompt", draft: session.instruction, requestId: null },
      );
    },
    cancel: (path) => {
      const session = get().sessions[path];
      if (session?.phase !== "running") return;
      stop(session);
      update(path, (current) => ({ ...RUNNING_RESET, phase: "prompt", draft: current.instruction, requestId: null }));
    },
    close: (path) => {
      const session = get().sessions[path];
      if (!session) return;
      stop(session);
      set((state) => ({ sessions: omitKey(state.sessions, path) }));
    },
    apply: (event) => {
      const session = Object.values(get().sessions).find(
        (candidate) => candidate?.phase === "running" && candidate.requestId === event.requestId,
      );
      if (!session) {
        // Its id may still be on its way: keep it until `startAssist` answers.
        if (starting.size > 0) keepEarly(event);
        return;
      }
      const { path } = session;
      switch (event.kind) {
        case "text":
          update(path, (current) => ({ streamed: current.streamed + event.text }));
          break;
        case "tool":
          update(path, () => ({ activity: { tool: event.tool, target: event.target ?? null } }));
          break;
        case "done": {
          const result = resultOf(session, event);
          update(path, () =>
            result
              ? { phase: "done", result, requestId: null }
              : { phase: "error", error: { kind: "badOutput", message: "" }, requestId: null },
          );
          break;
        }
        case "error":
          update(path, () => ({ phase: "error", error: { kind: event.error, message: event.message }, requestId: null }));
          break;
      }
    },
  };
});

/** No sessions, no subscription, nothing pending (tests). */
export function resetAssistStore(): void {
  progress.stop();
  early = new Map();
  earlySteps = 0;
  starting = new Map();
  cancelledEarly = new Set();
  useAssistStore.setState({ sessions: {} });
}

/** How many events are kept for requests whose id has not arrived (tests). */
export function bufferedAssistEvents(): number {
  return [...early.values()].reduce((count, events) => count + events.length, 0);
}
