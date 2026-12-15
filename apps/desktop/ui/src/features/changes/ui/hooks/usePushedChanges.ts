import { useEffect, useMemo } from "react";
import type { PushedBranch } from "@/features/changes/domain/pushedBranch";
import { pushedKey, usePushedChangesStore, type PushedChangesEntry } from "@/features/changes/ui/stores/pushedChangesStore";
import { useChangesEvents } from "./useChangesEvents";

/** A pushed branch's changes; `reload` reads them again ("Try again"). */
export interface PushedChanges extends Pick<PushedChangesEntry, "view" | "error"> {
  reload: () => void;
}

/**
 * What a pushed branch changes against its base, from what this repository last pushed or fetched (a
 * pull request's files): never the working tree nor commits not pushed. Read when shown, when the host
 * has another last commit, and by itself after a push or a fetch. `undefined` until the first read starts.
 */
export function usePushedChanges({ directory, branch, base, headCommit, withFiles }: PushedBranch): PushedChanges | undefined {
  useChangesEvents();
  const shown = useMemo<PushedBranch>(
    () => ({ directory, branch, base, headCommit, withFiles }),
    [directory, branch, base, headCommit, withFiles],
  );

  useEffect(() => {
    const stop = usePushedChangesStore.getState().follow(shown);
    void usePushedChangesStore.getState().load(shown);
    return stop;
  }, [shown]);

  const entry = usePushedChangesStore((s) => s.entries[pushedKey(shown)]);
  return useMemo(
    () => entry && { view: entry.view, error: entry.error, reload: () => void usePushedChangesStore.getState().load(shown) },
    [entry, shown],
  );
}
