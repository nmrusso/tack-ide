import type { FileStatusView, WorktreeFileStatusView } from "@/bindings";
import type { FileDecoration, GitDecoration, GitDecorations } from "@/features/files";
import { joinPath } from "@/shared/lib/paths";

const SEVERITY: Record<GitDecoration, number> = { added: 0, modified: 1, conflicted: 2 };

/** The color of a file status; `null` for a deleted file (it has no row: the Changes tab lists it). */
function decorationOf(status: FileStatusView): GitDecoration | null {
  switch (status) {
    case "added":
    case "untracked":
      return "added";
    case "modified":
    case "renamed":
      return "modified";
    case "conflicted":
      return "conflicted";
    case "deleted":
      return null;
  }
}

const stronger = (a: GitDecoration | undefined, b: GitDecoration): GitDecoration =>
  a !== undefined && SEVERITY[a] >= SEVERITY[b] ? a : b;

/** The decorations of a worktree's status, by absolute path under its root. */
export function decorationsOf(view: WorktreeFileStatusView): GitDecorations {
  const files = new Map<string, FileDecoration>();
  const folders = new Map<string, GitDecoration>();
  for (const entry of view.entries) {
    const decoration = decorationOf(entry.status);
    if (decoration !== null) {
      files.set(joinPath(view.root, entry.path), { decoration, status: entry.status, staged: entry.staged });
    }
    // A folder holding a deleted file has changes too.
    const folderDecoration = decoration ?? "modified";
    const parts = entry.path.split("/");
    for (let depth = 1; depth < parts.length; depth += 1) {
      const folder = joinPath(view.root, parts.slice(0, depth).join("/"));
      folders.set(folder, stronger(folders.get(folder), folderDecoration));
    }
  }
  return { state: "read", truncated: view.truncated, files, folders };
}
