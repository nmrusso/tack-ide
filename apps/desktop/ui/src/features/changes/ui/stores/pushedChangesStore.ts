import { create } from "zustand";
import type { ChangesUpdatedEvent, PushedChangesView_Serialize } from "@/bindings";
import * as api from "@/features/changes/adapters/changesApi";
import type { PushedBranch } from "@/features/changes/domain/pushedBranch";
import type { ChangesErrorReason } from "@/features/changes/domain/types";
import { toUiError } from "@/shared/adapters/commandError";
import { isInside } from "@/shared/lib/paths";
import { filterRecord } from "@/shared/lib/records";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";
import { onSessionClosed } from "@/shared/lib/sessionClosed";

/** How long announcements about a branch are gathered before it is read again. */
export const PUSHED_REFRESH_DELAY_MS = 150;

/** What can change what was pushed, or how it stands: not a file being written, nor the index. */
const PUSH_REASONS: readonly ChangesUpdatedEvent["reasons"][number][] = ["head", "refs", "onDemand"];

/** What is known about a pushed branch. */
export interface PushedChangesEntry {
  /** As it was last asked for. */
  branch: PushedBranch;
  state: LoadState;
  /** The last answer; it stays while the branch is read again. */
  view: PushedChangesView_Serialize | null;
  error: ChangesErrorReason | null;
}

interface PushedChangesState {
  /** By `pushedKey`. */
  entries: Readonly<Record<string, PushedChangesEntry>>;
  /** How many views show each branch now (`follow`): only those are read again by themselves. */
  followed: Readonly<Record<string, number>>;
  /** Reads what a pushed branch changes (again: after the read running, never beside it). */
  load: (branch: PushedBranch) => Promise<void>;
  /** A view shows a branch. Returns the function that says it no longer does. */
  follow: (branch: PushedBranch) => () => void;
  /** The backend says a worktree's changes may be different (a push or a fetch too). Only
   * the reasons that can change what was pushed read it again. */
  handleChangesUpdated: (event: ChangesUpdatedEvent) => void;
  /** A session closed: what no view shows any more goes. */
  forgetUnshown: () => void;
}

/** A branch's entry, its files' apart from how it stands; the host's last commit is not part of it, so news of a push keep what is shown. */
export function pushedKey({ directory, branch, base, withFiles }: PushedBranch): string {
  return [directory, branch, base, withFiles ? "files" : "state"].join("\n");
}

export const usePushedChangesStore = create<PushedChangesState>()((set, get) => {
  const timers = new Map<string, ReturnType<typeof setTimeout>>();

  const loader = createKeyedLoader<PushedBranch, PushedChangesView_Serialize>({
    key: pushedKey,
    fetch: (branch) => api.listPushedChanges(branch),
    stateOf: (key) => get().entries[key]?.state,
    onStart: (key, branch) => {
      set(({ entries }) => ({
        entries: { ...entries, [key]: { branch, state: "loading", view: entries[key]?.view ?? null, error: null } },
      }));
    },
    onLoad: (key, view, read) => {
      set(({ entries }) => ({
        entries: { ...entries, [key]: { branch: entries[key]?.branch ?? read, state: "loaded", view, error: null } },
      }));
    },
    onFail: (key, reason, read) => {
      const error = toUiError(api.isChangesCommandError, reason, "changes: list what was pushed").kind;
      set(({ entries }) => ({
        entries: { ...entries, [key]: { branch: entries[key]?.branch ?? read, state: "failed", view: null, error } },
      }));
    },
  });

  return {
    entries: {},
    followed: {},
    load: (branch) => {
      const key = pushedKey(branch);
      // The next read is for this one, also when one for an older commit still runs.
      set(({ entries }) => (entries[key] ? { entries: { ...entries, [key]: { ...entries[key], branch } } } : {}));
      return loader.loadInTurn(branch);
    },
    follow: (branch) => {
      const key = pushedKey(branch);
      const count = (by: number) => {
        set(({ followed }) => ({ followed: { ...followed, [key]: (followed[key] ?? 0) + by } }));
      };
      count(1);
      return () => {
        count(-1);
      };
    },
    handleChangesUpdated: ({ root, reasons }) => {
      if (!reasons.some((reason) => PUSH_REASONS.includes(reason))) return;
      for (const [key, { branch, view }] of Object.entries(get().entries)) {
        const about = view ? view.root === root : isInside(root, branch.directory);
        if (!about || !get().followed[key]) continue;
        clearTimeout(timers.get(key));
        timers.set(
          key,
          setTimeout(() => {
            timers.delete(key);
            const now = get().entries[key];
            if (now) void loader.loadInTurn(now.branch);
          }, PUSHED_REFRESH_DELAY_MS),
        );
      }
    },
    forgetUnshown: () => {
      const { entries, followed } = get();
      const shown = filterRecord(entries, (_, key) => (followed[key] ?? 0) > 0);
      for (const key of Object.keys(entries)) if (!Object.hasOwn(shown, key)) loader.forget(key);
      set({ entries: shown, followed: filterRecord(followed, (count) => count > 0) });
    },
  };
});

onSessionClosed(() => {
  usePushedChangesStore.getState().forgetUnshown();
});
