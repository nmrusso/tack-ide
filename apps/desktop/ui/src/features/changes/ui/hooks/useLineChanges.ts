import { useEffect, useState } from "react";
import type { LineHunkView } from "@/bindings";
import { readLineChanges } from "../actions/lineChanges";
import { useWorktreeFileStatus } from "./useWorktreeFileStatus";
import { isInside, isSamePath, relativeTo } from "@/shared/lib/paths";

const NONE: readonly LineHunkView[] = [];

export interface LineChanges {
  hunks: readonly LineHunkView[];
  /** The file's path relative to its worktree root; `null` outside git (nothing to diff). */
  worktreePath: string | null;
}

/**
 * The lines of the file `path` (absolute, under `root`) that differ from `HEAD`, for the editor
 * gutter. Read again whenever the worktree's status is (`changes-updated`: a save, an agent's
 * edit, a `git add`) and when `version` changes (the file was saved or reloaded). A file the
 * status lists as clean is not asked about.
 */
export function useLineChanges(root: string, path: string, version: string | null): LineChanges {
  const status = useWorktreeFileStatus(root, { reload: false });
  const view = status?.view ?? null;
  const generation = status?.generation ?? 0;
  const worktreePath =
    view !== null && isInside(view.root, path) && !isSamePath(view.root, path) ? relativeTo(view.root, path) : null;
  const changed =
    view !== null && worktreePath !== null && (view.truncated || view.entries.some((e) => e.path === worktreePath));
  const key = changed ? [root, worktreePath, generation, version].join("\n") : null;
  const [answer, setAnswer] = useState<{ key: string; hunks: readonly LineHunkView[] } | null>(null);

  useEffect(() => {
    if (key === null || worktreePath === null) return;
    let cancelled = false;
    void readLineChanges(root, worktreePath).then((hunks) => {
      if (!cancelled) setAnswer({ key, hunks });
    });
    return () => {
      cancelled = true;
    };
  }, [key, root, worktreePath]);

  // While a new answer is on its way the last one stays (no flicker); a clean file has none.
  const hunks = key === null ? NONE : (answer?.hunks ?? NONE);
  return { hunks, worktreePath };
}
