import type { ArtifactView_Serialize } from "@/bindings";

/*
 * Long lists (TECHNICAL.md §5): what is drawn of an answer with thousands of rows. A first part, and
 * as much again each time the user asks for more; ordinary lists are shorter than the first part.
 */

/** The rows of a list drawn at first, and added by each "Show more". */
export const LIST_PART = 500;

/** The rows of all the task lists together drawn at first, and added by each "Show more". */
export const TASK_LISTS_PART = 2 * LIST_PART;

/** How many of the first `items` fit in `limit` rows; at least one, so there is always something to see. */
export function countThatFit<T>(items: readonly T[], rowsOf: (item: T) => number, limit: number): number {
  let used = 0;
  let count = 0;
  for (const item of items) {
    used += rowsOf(item);
    if (used > limit && count > 0) break;
    count += 1;
  }
  return count;
}

/** The first `limit` files of `artifacts`, under their artifact, and how many more there are. */
export function firstFiles(
  artifacts: readonly ArtifactView_Serialize[],
  limit: number,
): { shown: ArtifactView_Serialize[]; hidden: number } {
  const shown: ArtifactView_Serialize[] = [];
  let room = limit;
  let hidden = 0;
  for (const artifact of artifacts) {
    const { files } = artifact;
    const kept = Math.min(files.length, room);
    room -= kept;
    hidden += files.length - kept;
    if (kept === files.length) shown.push(artifact);
    else if (kept > 0) shown.push({ ...artifact, files: files.slice(0, kept) });
  }
  return { shown, hidden };
}
