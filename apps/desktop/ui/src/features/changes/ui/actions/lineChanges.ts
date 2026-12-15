import type { LineHunkView } from "@/bindings";
import * as api from "@/features/changes/adapters/changesApi";

const NONE: readonly LineHunkView[] = [];

/**
 * The lines of the file at `worktreePath` (relative to the worktree `root`) that differ from `HEAD`,
 * for the editor gutter. A failure marks nothing: the backend's refusals quietly, anything else logged.
 */
export async function readLineChanges(root: string, worktreePath: string): Promise<readonly LineHunkView[]> {
  try {
    return await api.fileLineChanges(root, worktreePath);
  } catch (error: unknown) {
    if (!api.isChangesCommandError(error)) console.warn("cannot read the line changes", error);
    return NONE;
  }
}
