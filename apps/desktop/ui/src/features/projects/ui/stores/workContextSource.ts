import type { WorkContext } from "@/features/projects/domain/workContext";

/**
 * Where features below the workbench read the work context (TECHNICAL.md §3.5 Context): the workbench
 * computes it (it is the one feature that sees sessions, subagents, worktrees and pins together) and
 * provides it here once, when it loads, before anything renders. Panels take it as a prop instead;
 * this port serves what has no parent to pass it (shortcuts, pane kinds, the Run control).
 */
export interface WorkContextSource {
  /** The context now (shortcuts, event handlers). */
  current: () => WorkContext | null;
  /** The context, live: a React hook, re-rendering only when the context changes. */
  use: () => WorkContext | null;
}

const NONE: WorkContextSource = { current: () => null, use: () => null };

let source: WorkContextSource = NONE;

/** The workbench provides the context (`null`: none again). Called before the first render. */
export function provideWorkContext(next: WorkContextSource | null): void {
  source = next ?? NONE;
}

/** The work context now; `null` with no project open (or nothing provided it). */
export function currentWorkContext(): WorkContext | null {
  return source.current();
}

/** The work context, live; `null` with no project open (or nothing provided it). */
export function useWorkContext(): WorkContext | null {
  return source.use();
}
