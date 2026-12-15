import {
  commands,
  events,
  type ChangeSetView_Serialize,
  type ChangesCommandError,
  type ChangesUpdatedEvent,
  type LineHunkView,
  type PushedChangesView_Serialize,
  type RevisionContentView,
  type RepositoryOverviewView_Serialize,
  type WorktreeComparisonView_Serialize,
  type WorktreeFileStatusView,
} from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { PushedBranch } from "../domain/pushedBranch";

/** Whether a rejection is the backend's `ChangesCommandError` (`{ kind, message }`). */
export const isChangesCommandError = isCommandError<ChangesCommandError["kind"]>({
  invalidInput: true,
  unknownRoot: true,
  notAGitRepository: true,
  notFound: true,
  inaccessible: true,
  gitUnavailable: true,
  timedOut: true,
  gitFailed: true,
  needsTrust: true,
  internal: true,
});

/**
 * What changed in the worktree `directory` is in: uncommitted and on the branch. Rejects with a
 * `ChangesCommandError` (`notAGitRepository` for a folder outside git).
 */
export function listChanges(directory: string): Promise<ChangeSetView_Serialize> {
  return commands.listChanges({ directory });
}

/**
 * What a pushed branch changes against its base, from the remote-tracking refs: a pull request's files.
 * Fetches nothing; the answer says when the host has commits that are not here.
 */
export function listPushedChanges(pushed: PushedBranch): Promise<PushedChangesView_Serialize> {
  return commands.listPushedChanges({ ...pushed });
}

/** One side of a diff: `path` at `revision`, or on disk when `revision` is `null`. */
export function readFileAtRevision(
  directory: string,
  path: string,
  revision: string | null,
): Promise<RevisionContentView> {
  return commands.readFileAtRevision({ directory, path, revision });
}

/** Chooses the base branch of the repository `directory` is in (every worktree shares it). */
export async function setBaseBranch(directory: string, branch: string): Promise<void> {
  await commands.setBaseBranch({ directory, branch });
}

/** Every worktree of the repository `directory` is in, with its changes and the files at risk. */
export function listWorktreeChanges(directory: string): Promise<RepositoryOverviewView_Serialize> {
  return commands.listWorktreeChanges({ directory });
}

/** Two worktrees of one repository compared, `left` to `right`. */
export function compareWorktrees(left: string, right: string): Promise<WorktreeComparisonView_Serialize> {
  return commands.compareWorktrees({ left, right });
}

/** Asks the backend to announce `changes-updated` for the worktree `directory` is in. */
export async function refreshChanges(directory: string): Promise<void> {
  await commands.refreshChanges({ directory });
}

/**
 * The git status of every file that is not clean in the worktree `root` is in (paths relative to
 * the worktree root the answer names). The worktree is followed: `changes-updated` says when to
 * read it again.
 */
export function worktreeFileStatus(root: string): Promise<WorktreeFileStatusView> {
  return commands.worktreeFileStatus({ root });
}

/** The lines of `path` (relative to the worktree root) on disk that differ from `HEAD`. */
export function fileLineChanges(root: string, path: string): Promise<LineHunkView[]> {
  return commands.fileLineChanges({ root, path });
}

/** Calls `listener` whenever a worktree's changes may be different. Resolves to the unsubscribe function. */
export function onChangesUpdated(listener: (event: ChangesUpdatedEvent) => void): Promise<() => void> {
  return events.changesUpdated.listen((event) => {
    listener(event.payload);
  });
}
