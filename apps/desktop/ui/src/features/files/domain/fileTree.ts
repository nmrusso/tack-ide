import type { DirectoryEntryView } from "@/bindings";
import { isInside, parentOf } from "@/shared/lib/paths";
import { filterRecord } from "@/shared/lib/records";

/** The listings of a tree: entries of every folder loaded so far, by folder path. */
export type TreeListings = Readonly<Record<string, readonly DirectoryEntryView[]>>;

export interface TreeRow {
  entry: DirectoryEntryView;
  depth: number;
  expanded: boolean;
}

/** The rows the tree shows, depth first through the expanded folders whose listing is loaded. */
export function visibleRows(state: {
  root: string | null;
  children: TreeListings;
  expanded: readonly string[];
}): TreeRow[] {
  const rows: TreeRow[] = [];
  if (!state.root) return rows;
  const expanded = new Set(state.expanded);
  const walk = (folder: string, depth: number) => {
    for (const entry of state.children[folder] ?? []) {
      const isOpen = entry.kind === "directory" && expanded.has(entry.path);
      rows.push({ entry, depth, expanded: isOpen });
      if (isOpen) walk(entry.path, depth + 1);
    }
  };
  walk(state.root, 0);
  return rows;
}

/** Git's own folder (or, in a linked worktree, the file pointing to it): never listed. */
export function isGitEntry(path: string): boolean {
  return /(^|\/)\.git(\/|$)/.test(path);
}

/** Drops `path` and everything under it from a record keyed by path. */
export function withoutSubtree<T>(record: Readonly<Record<string, T>>, path: string): Readonly<Record<string, T>> {
  return filterRecord(record, (_, key) => !isInside(path, key));
}

/** The folder new entries go into: the entry's own folder, the folder it sits in, or the root. */
export function folderOf(root: string, entry: DirectoryEntryView | null): string {
  return !entry ? root : entry.kind === "directory" ? entry.path : parentOf(entry.path);
}

/** What the tree is editing inline: a new entry in a folder, or an entry's name. */
export type TreeEditing =
  | { mode: "newFile" | "newFolder"; parent: string }
  | { mode: "rename"; path: string; name: string };

export type DisplayRow =
  | { type: "entry"; row: TreeRow }
  | { type: "input"; mode: "newFile" | "newFolder"; parent: string; depth: number };

/** The tree's rows plus the inline input of a new entry, first inside its folder. */
export function displayRows(rows: readonly TreeRow[], root: string, editing: TreeEditing | null): DisplayRow[] {
  const display: DisplayRow[] = rows.map((row) => ({ type: "entry", row }));
  if (!editing || editing.mode === "rename") return display;
  const parentIndex = editing.parent === root ? -1 : rows.findIndex((r) => r.entry.path === editing.parent);
  const depth = parentIndex < 0 ? 0 : (rows[parentIndex]?.depth ?? 0) + 1;
  display.splice(parentIndex + 1, 0, { type: "input", mode: editing.mode, parent: editing.parent, depth });
  return display;
}
