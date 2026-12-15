import type {
  ChangeSetView_Serialize,
  ChangesCommandError,
  FileChangeView_Serialize,
  PushedChangesView_Serialize,
  RepositoryOverviewView_Serialize,
  WorktreeComparisonView_Serialize,
  WorktreeView_Serialize,
} from "@/bindings";

/** Test data for the changes module (synthetic paths and commits). */

export function fileChange(
  path: string,
  status: FileChangeView_Serialize["status"] = "modified",
  counts: { additions?: number | null; deletions?: number | null; previousPath?: string } = {},
): FileChangeView_Serialize {
  return {
    path,
    previousPath: counts.previousPath ?? null,
    status,
    additions: counts.additions === undefined ? 1 : counts.additions,
    deletions: counts.deletions === undefined ? 0 : counts.deletions,
  };
}

export function changeSet(overrides: Partial<ChangeSetView_Serialize> = {}): ChangeSetView_Serialize {
  return {
    root: "/work/alpha",
    branch: "feature",
    head: "h1",
    base: "main",
    mergeBase: "mb1",
    uncommitted: [],
    onBranch: [],
    ...overrides,
  };
}

/** A pushed branch with no files, all of it here. */
export function pushedChanges(overrides: Partial<PushedChangesView_Serialize> = {}): PushedChangesView_Serialize {
  return {
    root: "/work/alpha",
    head: "p1",
    mergeBase: "mb1",
    files: [],
    isOutdated: false,
    notPushed: 0,
    notHere: 0,
    ...overrides,
  };
}

function worktree(overrides: Partial<WorktreeView_Serialize> = {}): WorktreeView_Serialize {
  return { root: "/work/alpha", branch: "main", head: "h0", main: true, available: true, ...overrides };
}

export const mainWorktree = worktree();
export const featureWorktree = worktree({ root: "/work/alpha-feature", branch: "feature", head: "h1", main: false });
export const goneWorktree = worktree({ root: "/work/alpha-gone", branch: "old", head: "h9", main: false, available: false });

export function overview(overrides: Partial<RepositoryOverviewView_Serialize> = {}): RepositoryOverviewView_Serialize {
  return {
    repository: "/work/alpha/.git",
    base: "main",
    worktrees: [
      {
        worktree: mainWorktree,
        changes: changeSet({ root: mainWorktree.root, branch: "main", head: "h0", uncommitted: [fileChange("src/shared.ts")] }),
      },
      {
        worktree: featureWorktree,
        changes: changeSet({
          root: featureWorktree.root,
          uncommitted: [fileChange("README.md")],
          onBranch: [fileChange("src/shared.ts"), fileChange("src/feature.ts", "added", { additions: 10 })],
        }),
      },
      { worktree: goneWorktree, changes: null },
    ],
    atRiskFiles: [{ path: "src/shared.ts", worktrees: [mainWorktree.root, featureWorktree.root] }],
    ...overrides,
  };
}

export function comparison(overrides: Partial<WorktreeComparisonView_Serialize> = {}): WorktreeComparisonView_Serialize {
  return {
    left: mainWorktree,
    right: featureWorktree,
    committed: [fileChange("src/feature.ts", "added", { additions: 10 })],
    uncommitted: [fileChange("README.md", "modified", { additions: 2, deletions: 1 })],
    ...overrides,
  };
}

export function rejection(kind: ChangesCommandError["kind"]): ChangesCommandError {
  return { kind, message: `backend says ${kind}` };
}
