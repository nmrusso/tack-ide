import { branchKey, pullRequestAt, type PullLookup, type PullLookupError } from "./pullLookups";
import { comparePullRequests, PULL_REQUEST_GROUPS, pullRequestGroup, type PullRequestGroup } from "./pullRequestOrder";
import type { HostAvailability, PullRequest, PullRequestStatus } from "./types";

/** Who works (or worked) on a branch: a session's main agent (`agentId` `null`) or one of its subagents. */
export interface PullRequestWorker {
  sessionId: string;
  agentId: string | null;
  /** The subagent has not ended (a session always counts as active). */
  isActive: boolean;
  /** The worktree it works in. */
  path: string;
}

/** One pull request of the project: a branch of a repository, with everyone on it. */
export interface PullRequestEntry {
  key: string;
  status: PullRequestStatus;
  /** The one a click goes to. */
  worker: PullRequestWorker;
  others: readonly PullRequestWorker[];
}

/** The pull requests of a project's workers, and what stands in the way of knowing the rest. */
export interface ProjectPullRequests {
  /** The groups with something in them, in order (`PULL_REQUEST_GROUPS`). */
  groups: readonly { group: PullRequestGroup; entries: readonly PullRequestEntry[] }[];
  /** Some worktree is still being asked about. */
  isLoading: boolean;
  /** Why GitHub cannot be asked, each reason once. */
  unavailable: readonly Exclude<HostAvailability, "ok">[];
  /** The worktrees that could not be asked about, with the first reason. */
  failed: { error: PullLookupError; paths: readonly string[] } | null;
}

interface Lookups {
  byBranch: Readonly<Record<string, PullRequest>>;
  byPath: Readonly<Record<string, PullLookup>>;
}

/** Sessions before subagents, running subagents before ended ones; the order given otherwise. */
const rank = (worker: PullRequestWorker) => (worker.agentId === null ? 0 : worker.isActive ? 1 : 2);

/**
 * The pull requests `workers` work on, one entry per (repository, branch), by what they ask of the user
 * (`pullRequestGroup`). Of everyone on a branch, the session itself is the one to go to, then a subagent
 * that still runs.
 */
export function projectPullRequests(workers: readonly PullRequestWorker[], lookups: Lookups): ProjectPullRequests {
  const found = new Map<string, { status: PullRequestStatus; workers: PullRequestWorker[] }>();
  const unavailable = new Set<Exclude<HostAvailability, "ok">>();
  const failedPaths = new Set<string>();
  let error: PullLookupError | null = null;
  let isLoading = false;

  for (const worker of workers) {
    const lookup = lookups.byPath[worker.path];
    if (lookup?.state === "failed") {
      error ??= lookup.error ?? "unexpected";
      failedPaths.add(worker.path);
      continue;
    }
    const view = pullRequestAt(lookups, worker.path);
    if (view === undefined) isLoading = true;
    if (!view) continue;
    if (view.availability !== "ok") unavailable.add(view.availability);
    if (!view.status) continue;
    const key = branchKey(view);
    const entry = found.get(key) ?? { status: view.status, workers: [] };
    entry.workers.push(worker);
    found.set(key, entry);
  }

  const groups = new Map<PullRequestGroup, PullRequestEntry[]>();
  for (const [key, { status, workers: onIt }] of found) {
    const [worker, ...others] = onIt.sort((a, b) => rank(a) - rank(b));
    if (!worker) continue;
    const group = pullRequestGroup(status);
    groups.set(group, [...(groups.get(group) ?? []), { key, status, worker, others }]);
  }

  return {
    groups: PULL_REQUEST_GROUPS.flatMap((group) => {
      const entries = groups.get(group);
      return entries ? [{ group, entries: entries.sort((a, b) => comparePullRequests(a.status, b.status)) }] : [];
    }),
    isLoading,
    unavailable: [...unavailable],
    failed: error === null ? null : { error, paths: [...failedPaths] },
  };
}
