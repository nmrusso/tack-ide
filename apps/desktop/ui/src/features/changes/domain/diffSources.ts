import type {
  ChangeSetView_Serialize,
  FileChangeView_Serialize,
  PushedChangesView_Serialize,
  WorktreeComparisonView_Serialize,
} from "@/bindings";

/** Which list a diff was opened from; it decides what each side of the diff is read from. */
type DiffGroup = "uncommitted" | "onBranch" | "pushed" | "committed" | "onDisk";

/** Where one side of a diff is read: `path` at `revision`, or on disk when `revision` is `null`. */
export interface DiffSide {
  directory: string;
  path: string;
  revision: string | null;
}

/** A file's diff as the viewer opens it. A `null` side does not exist (added or deleted file). */
export interface DiffSource {
  /** Identifies the row it was opened from (the same file can be in several groups). */
  key: string;
  group: DiffGroup;
  /** The root of the worktree whose work the diff shows (the right side's): what a review of it is about. */
  worktree: string;
  file: FileChangeView_Serialize;
  left: DiffSide | null;
  right: DiffSide | null;
}

function keyOf(group: DiffGroup, leftRoot: string, rightRoot: string, path: string): string {
  return [group, leftRoot, rightRoot, path].join("\n");
}

/** The path the left side reads: a renamed file is read under its old name. */
function leftPath(file: FileChangeView_Serialize): string {
  return file.previousPath ?? file.path;
}

function hasLeft(file: FileChangeView_Serialize): boolean {
  return file.status !== "added";
}

function hasRight(file: FileChangeView_Serialize): boolean {
  return file.status !== "deleted";
}

/** Uncommitted: `HEAD` (left) vs the working tree (right). */
export function uncommittedDiff(changes: ChangeSetView_Serialize, file: FileChangeView_Serialize): DiffSource {
  const { root, head } = changes;
  return {
    key: keyOf("uncommitted", root, root, file.path),
    group: "uncommitted",
    worktree: root,
    file,
    left: hasLeft(file) && head !== null ? { directory: root, path: leftPath(file), revision: head } : null,
    right: hasRight(file) ? { directory: root, path: file.path, revision: null } : null,
  };
}

/** On the branch: the merge-base with the base branch (left) vs `HEAD` (right). */
export function onBranchDiff(changes: ChangeSetView_Serialize, file: FileChangeView_Serialize): DiffSource {
  const { root, head, mergeBase } = changes;
  return {
    key: keyOf("onBranch", root, root, file.path),
    group: "onBranch",
    worktree: root,
    file,
    left:
      hasLeft(file) && mergeBase !== null
        ? { directory: root, path: leftPath(file), revision: mergeBase }
        : null,
    right: hasRight(file) && head !== null ? { directory: root, path: file.path, revision: head } : null,
  };
}

/** A pull request's file as pushed: where its branch left its base (left) vs its last pushed commit (right). */
export function pushedDiff({ root, head, mergeBase }: PushedChangesView_Serialize, file: FileChangeView_Serialize): DiffSource {
  const side = (path: string, revision: string | null, exists: boolean): DiffSide | null =>
    exists && revision !== null ? { directory: root, path, revision } : null;
  return {
    key: keyOf("pushed", root, root, file.path),
    group: "pushed",
    worktree: root,
    file,
    left: side(leftPath(file), mergeBase, hasLeft(file)),
    right: side(file.path, head, hasRight(file)),
  };
}

/** Two worktrees, committed: the left head vs the right head, both read from the left worktree. */
export function committedDiff(
  comparison: WorktreeComparisonView_Serialize,
  file: FileChangeView_Serialize,
): DiffSource {
  const { left, right } = comparison;
  return {
    key: keyOf("committed", left.root, right.root, file.path),
    group: "committed",
    worktree: right.root,
    file,
    left:
      hasLeft(file) && left.head !== null
        ? { directory: left.root, path: leftPath(file), revision: left.head }
        : null,
    right:
      hasRight(file) && right.head !== null
        ? { directory: left.root, path: file.path, revision: right.head }
        : null,
  };
}

/** Two worktrees, on disk: the left worktree's file vs the right one's. */
export function onDiskDiff(
  comparison: WorktreeComparisonView_Serialize,
  file: FileChangeView_Serialize,
): DiffSource {
  const { left, right } = comparison;
  return {
    key: keyOf("onDisk", left.root, right.root, file.path),
    group: "onDisk",
    worktree: right.root,
    file,
    left: hasLeft(file) ? { directory: left.root, path: leftPath(file), revision: null } : null,
    right: hasRight(file) ? { directory: right.root, path: file.path, revision: null } : null,
  };
}

/** The worktree folders a diff reads from: a change announced for one of them may change it. */
export function diffDirectories(source: DiffSource): string[] {
  return [source.left?.directory, source.right?.directory].filter((d): d is string => d !== undefined);
}
