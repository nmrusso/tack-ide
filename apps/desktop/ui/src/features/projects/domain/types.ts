import type {
  FolderTrustView_Serialize,
  ProjectCommandError,
  ProjectTrustChangedEvent,
  ProjectWorktreeView_Serialize,
  WorktreeModeView,
} from "@/bindings";

/** Whether new sessions of a project get their own worktree: never, always, or asked each time. */
export type WorktreeMode = WorktreeModeView;

/** A worktree of a project's repository, as git lists it (the main one first). */
export type ProjectWorktree = ProjectWorktreeView_Serialize;

/** A project's worktrees changed (added, removed, branch or lock): the whole list now. */
export interface ProjectWorktreesChange {
  projectId: string;
  worktrees: ProjectWorktree[];
}

/** Whether a folder is trusted, and the project that decides it (`projectId: null`: it is in none). */
export type FolderTrust = FolderTrustView_Serialize;

/** The user trusted a project or took the trust back. */
export type ProjectTrustChange = ProjectTrustChangedEvent;

/** Why the last project action failed: the backend's kind, or `unexpected` (picker or IPC broke). */
export type ProjectErrorKind = ProjectCommandError["kind"] | "unexpected";

/** The pages of the project settings dialog. */
export type ProjectSettingsSection = "worktrees" | "artifacts" | "run" | "trust";

export interface ProjectError {
  action: "open" | "close";
  kind: ProjectErrorKind;
  /** The folder involved, when known. */
  path: string | null;
}
