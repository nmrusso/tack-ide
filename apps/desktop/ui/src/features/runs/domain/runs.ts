import type { RunConfiguration, RunView } from "./types";

/**
 * What the runs feature decides about runs and run configurations (TECHNICAL.md §3.5 Runs): pure
 * functions over the backend's views, used by the runs store and its readers.
 */

export type ConfigurationsState =
  | { state: "loading"; items: readonly RunConfiguration[] }
  | { state: "loaded"; items: readonly RunConfiguration[] }
  | { state: "failed"; items: readonly RunConfiguration[] };

/** Never a fresh `[]` from a selector. */
export const NO_CONFIGURATIONS: readonly RunConfiguration[] = [];

export function configurationsKey(projectId: string, worktree: string | null): string {
  return `${projectId}\n${worktree ?? ""}`;
}

/** Running, stopping or restarting: it holds its terminal and port. */
export function isRunLive(run: Pick<RunView, "status">): boolean {
  return run.status === "running" || run.status === "stopping" || run.status === "restarting";
}

/** It exited by itself with a non-zero code: something to fix. */
export function hasFailedExit(run: Pick<RunView, "status" | "exitCode">): boolean {
  return run.status === "exited" && run.exitCode !== null && run.exitCode !== 0;
}

/** The runs still up. */
export function liveRuns(runs: readonly RunView[]): RunView[] {
  return runs.filter(isRunLive);
}

/** The runs a session started for itself (`subagentId` null) or for one of its subagents. */
export function runsOfOwner(
  runs: readonly RunView[],
  sessionId: string,
  subagentId: string | null,
): RunView[] {
  return runs.filter((run) => run.sessionId === sessionId && run.subagentId === subagentId);
}

/** The configuration a project runs by default: the chosen one while listed, else the first one. */
export function chosenConfiguration(
  configurations: readonly RunConfiguration[],
  chosenKey: string | undefined,
): RunConfiguration | undefined {
  return configurations.find((c) => c.key === chosenKey) ?? configurations[0];
}

/** A configuration's run in a worktree, if there is one (live or ended, not forgotten). */
export function runOf(
  runs: readonly RunView[],
  projectId: string,
  configurationKey: string,
  worktree: string,
): RunView | undefined {
  return runs.find(
    (run) => run.projectId === projectId && run.configurationKey === configurationKey && run.worktree === worktree,
  );
}

/**
 * The run a worktree's preview shows: the one it follows (opened there last), else the newest live
 * one with a URL, else the newest live one, else the newest that ended.
 */
export function previewedRun(
  runs: readonly RunView[],
  worktree: string,
  followedId: string | undefined,
): RunView | undefined {
  const here = runs.filter((run) => run.worktree === worktree);
  const followed = here.find((run) => run.id === followedId);
  if (followed) return followed;
  const newest = [...here].reverse();
  return newest.find((run) => isRunLive(run) && run.url !== null) ?? newest.find(isRunLive) ?? newest[0];
}
