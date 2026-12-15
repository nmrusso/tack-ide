/** A changed file's path split for display: its name first, the folder it is in after. */
export function splitPath(path: string): { folder: string; name: string } {
  const slash = path.lastIndexOf("/");
  return slash < 0 ? { folder: "", name: path } : { folder: path.slice(0, slash), name: path.slice(slash + 1) };
}

/** Lists longer than this are grouped by folder. */
export const GROUP_BY_FOLDER_ABOVE = 50;

/** Items grouped by the folder of their path: the root (`""`) first, then folders by name; items keep their order. */
export function groupByFolder<T>(items: readonly T[], pathOf: (item: T) => string): { folder: string; items: T[] }[] {
  const groups = new Map<string, T[]>();
  for (const item of items) {
    const { folder } = splitPath(pathOf(item));
    const group = groups.get(folder);
    if (group) group.push(item);
    else groups.set(folder, [item]);
  }
  return [...groups.entries()]
    .sort(([a], [b]) => (a === b ? 0 : a === "" ? -1 : b === "" ? 1 : a.localeCompare(b)))
    .map(([folder, grouped]) => ({ folder, items: grouped }));
}
