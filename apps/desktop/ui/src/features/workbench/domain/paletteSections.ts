/**
 * The command palette's ordering rules (TECHNICAL.md §5), as pure functions: what each section lists
 * and in which order. The palette reads the stores (`components/palette/usePaletteSections.ts`).
 */

/** Waiting items first, then the others; each group keeps its order (the sidebar's, for sessions). */
export function waitingFirst<T>(items: readonly T[], isWaiting: (item: T) => boolean): T[] {
  return [...items.filter(isWaiting), ...items.filter((item) => !isWaiting(item))];
}

/** The file shown last first, then the others, latest opened first (`files` is in opening order). */
export function recentFilesFirst<F extends { readonly path: string }>(files: readonly F[], activePath: string | null): F[] {
  return [...files].reverse().sort((a, b) => Number(b.path === activePath) - Number(a.path === activePath));
}

/** A worktree the palette lists, with its project. */
export interface ListedWorktree<P, W> {
  readonly project: P;
  readonly worktree: W;
}

/**
 * Every worktree of the projects that have more than one, in the projects' order (a single checkout
 * is the project itself, listed with the projects).
 */
export function listedWorktrees<P extends { readonly id: string }, W>(
  projects: readonly P[],
  byProject: Readonly<Partial<Record<string, readonly W[]>>>,
): ListedWorktree<P, W>[] {
  return projects.flatMap((project) => {
    const list = byProject[project.id] ?? [];
    return list.length < 2 ? [] : list.map((worktree) => ({ project, worktree }));
  });
}
