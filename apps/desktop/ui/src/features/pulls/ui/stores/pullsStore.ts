import { create } from "zustand";
import * as api from "@/features/pulls/adapters/pullsApi";
import { branchKey, type PullLookup, type PullLookupError } from "@/features/pulls/domain/pullLookups";
import type { PullRequest, PullRequestChange } from "@/features/pulls/domain/types";
import { toUiError } from "@/shared/adapters/commandError";
import { filterRecord, omitKey } from "@/shared/lib/records";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";
import { onSessionClosed } from "@/shared/lib/sessionClosed";

/**
 * The pull requests of the branches sessions and subagents work on (TECHNICAL.md §3.5 Pull
 * requests). Each worktree asks once (`ensure`); after that the backend's `pull-request-changed`
 * keeps it current: it names the branch and every worktree on it, so worktrees on the same branch
 * share one entry. When a session closes, what no view shows any more is forgotten.
 */
interface PullsState {
  /** By branch (`repo` + `branch`): what the backend last said. */
  byBranch: Readonly<Record<string, PullRequest>>;
  /** By worktree folder: which branch entry it shows. */
  byPath: Readonly<Record<string, PullLookup>>;
  /** Worktree folders a refresh is running for. */
  refreshing: Readonly<Record<string, true>>;
  /** How many views show each worktree folder now (`follow`). */
  followed: Readonly<Record<string, number>>;
  /** Asks about a worktree's pull request unless it was asked already (or is being asked). */
  ensure: (path: string) => void;
  /** A view shows a worktree's pull request: it is kept while shown. Returns the function that stops it. */
  follow: (path: string) => () => void;
  /** Asks GitHub now (the Refresh button). */
  refresh: (path: string) => Promise<void>;
  /** Follows one `pull-request-changed`. */
  apply: (change: PullRequestChange) => void;
  /** A session closed: the lookups and branches no view shows any more go. */
  forgetUnshown: () => void;
}

function errorKind(error: unknown, what: string): PullLookupError {
  return toUiError(api.isPullsCommandError, error, what).kind;
}

const LOAD_STATES: Readonly<Record<PullLookup["state"], LoadState>> = {
  loading: "loading",
  known: "loaded",
  failed: "failed",
};

/** A lookup's answer, with the news count when it was asked. */
interface Answer {
  view: PullRequest | null;
  since: number;
}

export const usePullsStore = create<PullsState>()((set, get) => {
  /**
   * News heard per branch, numbered: a lookup that started before the latest news does not undo it.
   * The count only grows, so after a reset (nothing known) no old number is newer than a new lookup.
   */
  let heard = 0;
  const heardAt = new Map<string, number>();

  /** Records an answer for `path`: its entry unless news about that branch arrived after `since`. */
  const remember = (path: string, view: PullRequest | null, since: number) => {
    set((state) => {
      if (view === null) return { byPath: { ...state.byPath, [path]: { state: "known", key: null } } };
      const key = branchKey(view);
      const stale = (heardAt.get(key) ?? 0) > since && state.byBranch[key] !== undefined;
      return {
        byBranch: stale ? state.byBranch : { ...state.byBranch, [key]: view },
        byPath: { ...state.byPath, [path]: { state: "known", key } },
      };
    });
  };

  const loader = createKeyedLoader<string, Answer>({
    key: (path) => path,
    fetch: async (path) => {
      const since = heard;
      return { view: await api.pullRequestFor(path), since };
    },
    stateOf: (path) => {
      const lookup = get().byPath[path];
      return lookup && LOAD_STATES[lookup.state];
    },
    onStart: (path) => {
      set((state) => ({ byPath: { ...state.byPath, [path]: { state: "loading", key: null } } }));
    },
    onLoad: (path, { view, since }) => {
      remember(path, view, since);
    },
    onFail: (path, error) => {
      const failure = errorKind(error, "pulls: reading the pull request");
      set((state) => ({ byPath: { ...state.byPath, [path]: { state: "failed", key: null, error: failure } } }));
    },
  });

  return {
    byBranch: {},
    byPath: {},
    refreshing: {},
    followed: {},
    ensure: (path) => {
      void loader.ensure(path);
    },
    follow: (path) => {
      set((state) => ({ followed: { ...state.followed, [path]: (state.followed[path] ?? 0) + 1 } }));
      let following = true;
      return () => {
        if (!following) return;
        following = false;
        set((state) => {
          const count = (state.followed[path] ?? 0) - 1;
          return { followed: count > 0 ? { ...state.followed, [path]: count } : omitKey(state.followed, path) };
        });
      };
    },
    refresh: async (path) => {
      set((state) => ({ refreshing: { ...state.refreshing, [path]: true } }));
      try {
        const view = await api.refreshPullRequest(path);
        remember(path, view, Number.POSITIVE_INFINITY);
      } catch (error) {
        const failure = errorKind(error, "pulls: refreshing the pull request");
        // What was known stays shown; only a worktree with nothing known shows the failure.
        set((state) =>
          state.byPath[path]?.state === "known"
            ? {}
            : { byPath: { ...state.byPath, [path]: { state: "failed", key: null, error: failure } } },
        );
      } finally {
        set((state) => ({ refreshing: omitKey(state.refreshing, path) }));
      }
    },
    apply: (change) => {
      const key = branchKey(change);
      heard += 1;
      heardAt.set(key, heard);
      set((state) => {
        // A worktree that left this branch is asked again by whoever shows it.
        const left = new Set(
          (state.byBranch[key]?.worktrees ?? []).filter(
            (path) => !change.worktrees.includes(path) && state.byPath[path]?.key === key,
          ),
        );
        const byPath: Record<string, PullLookup> = { ...filterRecord(state.byPath, (_, path) => !left.has(path)) };
        for (const path of change.worktrees) byPath[path] = { state: "known", key };
        return { byBranch: { ...state.byBranch, [key]: change }, byPath };
      });
    },
    forgetUnshown: () => {
      const { byPath, byBranch, followed } = get();
      const shown = filterRecord(byPath, (_, path) => (followed[path] ?? 0) > 0);
      for (const path of Object.keys(byPath)) if (!Object.hasOwn(shown, path)) loader.forget(path);
      const used = new Set(Object.values(shown).map((lookup) => lookup.key));
      const kept = filterRecord(byBranch, (_, key) => used.has(key));
      for (const key of Object.keys(byBranch)) if (!Object.hasOwn(kept, key)) heardAt.delete(key);
      set({ byPath: shown, byBranch: kept });
    },
  };
});

onSessionClosed(() => {
  usePullsStore.getState().forgetUnshown();
});
