import type { FileStatusView } from "@/bindings";

/** How a tree row is colored: green new, amber modified, red conflicted. */
export type GitDecoration = "added" | "modified" | "conflicted";

export interface FileDecoration {
  decoration: GitDecoration;
  status: FileStatusView;
  staged: boolean;
}

/**
 * A worktree's git status by absolute path, as the file tree colors it: files to color and folders
 * that contain changes. The workbench passes it (changes reads the status).
 */
export interface GitDecorations {
  files: ReadonlyMap<string, FileDecoration>;
  /** Each folder above a change (the worktree root excluded), with the strongest change inside. */
  folders: ReadonlyMap<string, GitDecoration>;
}

export const NO_DECORATIONS: GitDecorations = { files: new Map(), folders: new Map() };
