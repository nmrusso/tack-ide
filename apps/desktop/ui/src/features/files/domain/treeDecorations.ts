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
  /** Whether the status was read; `unavailable`: outside git, or git could not say. */
  state: "pending" | "read" | "unavailable";
  /** The status was too long and was cut: some changed files are missing. */
  truncated: boolean;
  files: ReadonlyMap<string, FileDecoration>;
  /** Each folder above a change (the worktree root excluded), with the strongest change inside. */
  folders: ReadonlyMap<string, GitDecoration>;
}

/** There is no status to show. */
export const NO_DECORATIONS: GitDecorations = {
  state: "unavailable",
  truncated: false,
  files: new Map(),
  folders: new Map(),
};

/** The status is not read yet. */
export const PENDING_DECORATIONS: GitDecorations = { ...NO_DECORATIONS, state: "pending" };
