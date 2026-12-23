import type { DirectoryEntryView } from "@/bindings";
import { isInside, isSamePath, joinPath, relativeTo } from "@/shared/lib/paths";
import { visibleRows, type TreeRow } from "./fileTree";
import type { GitDecorations } from "./treeDecorations";

/** What a row needs of an entry the git status names: nothing was listed, so its size and links are unknown. */
function entryOf(path: string, name: string, kind: "file" | "directory"): DirectoryEntryView {
  return { name, path, kind, symlink: false, hidden: name.startsWith("."), ignored: false, size: 0 };
}

const compare = (a: string, b: string): number => (a < b ? -1 : a > b ? 1 : 0);

/** The backend's tree order: folders first, then by name ignoring case. */
function treeOrder(a: DirectoryEntryView, b: DirectoryEntryView): number {
  if (a.kind !== b.kind) return a.kind === "directory" ? -1 : 1;
  return compare(a.name.toLowerCase(), b.name.toLowerCase()) || compare(a.name, b.name);
}

/**
 * The rows of the tree showing only changes: the changed files inside `root` (which may be a folder
 * below the worktree's root) with the folders that lead to them, all expanded but the `collapsed`
 * ones. They come from the git status alone, so no folder has to be listed.
 */
export function changedRows(root: string, changes: GitDecorations, collapsed: readonly string[]): TreeRow[] {
  const children: Record<string, DirectoryEntryView[]> = {};
  const folders = new Set<string>();
  for (const path of changes.files.keys()) {
    if (!isInside(root, path) || isSamePath(root, path)) continue;
    const names = relativeTo(root, path).split("/");
    let parent = root;
    for (const [index, name] of names.entries()) {
      const own = joinPath(parent, name);
      // The status names an untracked nested repository as a folder: it is among the folders too.
      const isFolder = index < names.length - 1 || changes.folders.has(path);
      if (!folders.has(own)) (children[parent] ??= []).push(entryOf(own, name, isFolder ? "directory" : "file"));
      if (isFolder) folders.add(own);
      parent = own;
    }
  }
  for (const entries of Object.values(children)) entries.sort(treeOrder);
  const closed = new Set(collapsed);
  return visibleRows({ root, children, expanded: [...folders].filter((folder) => !closed.has(folder)) });
}
