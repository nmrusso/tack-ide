import type { ArtifactView_Serialize, TaskListFile, TaskListView_Serialize } from "@/bindings";
import { baseName } from "@/shared/lib/paths";

/* The task lists of a place: which files have one, and what became of each when they were read. */

/** A task list file of the panel; `list: null` when it could not be read. */
export interface TaskListEntry {
  key: string;
  /** The artifact's label, plus the file's name when the artifact has several (a glob). */
  label: string;
  list: TaskListView_Serialize | null;
}

interface TaskListAnswer {
  artifacts: readonly ArtifactView_Serialize[];
  /** The listing ran out of room: a file without progress may just not have been read. */
  isCut: boolean;
  taskLists: readonly TaskListView_Serialize[];
  /** The answer with the lists ran out of room: the last files asked for may be missing from it. */
  taskListsCut: boolean;
}

function keyOf({ artifactId, path }: TaskListFile): string {
  return `${artifactId}:${path}`;
}

/** Every existing task list file, in profile order: what the panel asks for in one call. */
export function taskListFiles(artifacts: readonly ArtifactView_Serialize[]): TaskListFile[] {
  return artifacts
    .filter((artifact) => artifact.kind === "tasks")
    .flatMap((artifact) =>
      artifact.files.filter((file) => file.exists).map((file) => ({ artifactId: artifact.id, path: file.path })),
    );
}

/**
 * The task lists in profile order, with the files that could not be read in their place, and how
 * many were left out. The answer only has the lists that were read, in the order asked for, so a
 * missing one was left out when the answer was cut and nothing after it was read, unless the
 * listing could not read it either.
 */
export function taskListEntries({ artifacts, isCut, taskLists, taskListsCut }: TaskListAnswer): {
  entries: TaskListEntry[];
  leftOut: number;
} {
  const read = new Map(taskLists.map((list) => [keyOf(list), list]));
  const entries: TaskListEntry[] = [];
  let leftOut = 0;
  let pending = read.size;
  for (const artifact of artifacts) {
    if (artifact.kind !== "tasks") continue;
    for (const file of artifact.files) {
      if (!file.exists) continue;
      const key = keyOf({ artifactId: artifact.id, path: file.path });
      const list = read.get(key) ?? null;
      const wasUnreadable = !isCut && file.progress === null;
      if (list !== null) {
        pending -= 1;
      } else if (taskListsCut && pending === 0 && !wasUnreadable) {
        leftOut += 1;
        continue;
      }
      const label = artifact.files.length <= 1 ? artifact.label : `${artifact.label} · ${baseName(file.path)}`;
      entries.push({ key, label, list });
    }
  }
  return { entries, leftOut };
}

/** The tasks of `list`'s file that the answer does not have. */
export function missingTasks(list: TaskListView_Serialize): number {
  return Math.max(0, list.progress.total - list.tasks.length);
}
