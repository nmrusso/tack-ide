import { open } from "@tauri-apps/plugin-dialog";
import { commands, events, type ProjectCommandError, type ProjectView, type RecentProjectView } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { FolderTrust, ProjectTrustChange, WorktreeMode } from "@/features/projects/domain/types";

/** Whether a rejection is the backend's `ProjectCommandError` (`{ kind, message }`). */
export const isProjectCommandError = isCommandError<ProjectCommandError["kind"]>({
  invalidInput: true,
  pathNotFound: true,
  notADirectory: true,
  inaccessible: true,
  notFound: true,
  notAGitRepository: true,
  worktreeNameTaken: true,
  worktreesFolderLinked: true,
  worktreeOutsideProject: true,
  git: true,
  storageReadOnly: true,
  storage: true,
  internal: true,
});

/** Asks the user for a folder with the system picker. `null` when they cancel. */
export async function pickFolder(): Promise<string | null> {
  return open({ directory: true, multiple: false });
}

/**
 * Opens a folder as a project, or returns the project already rooted there. Rejects with a
 * `ProjectCommandError`.
 */
export function openProject(path: string): Promise<ProjectView> {
  return commands.openProject({ path });
}

/** Closes an open project. Rejects with a `ProjectCommandError`. */
export async function closeProject(projectId: string): Promise<void> {
  await commands.closeProject({ projectId });
}

/** The projects the backend has open, in the order they were opened. */
export function listOpenProjects(): Promise<ProjectView[]> {
  return commands.listOpenProjects();
}

/** The most recently opened projects (open ones flagged `isOpen`), most recent first, at most 10. */
export function listRecentProjects(): Promise<RecentProjectView[]> {
  return commands.listRecentProjects();
}

/**
 * Saves a project's worktree mode and name template; resolves to the project as it is now. Rejects
 * with a `ProjectCommandError` (`notAGitRepository` for `create`/`ask` outside git, `invalidInput`
 * for a template with an unknown placeholder).
 */
export function updateProjectSettings(
  projectId: string,
  worktreeMode: WorktreeMode,
  worktreeNameTemplate: string,
): Promise<ProjectView> {
  return commands.updateProjectSettings({ projectId, worktreeMode, worktreeNameTemplate });
}

/**
 * Trusts a project's folder and its worktrees, or takes the trust back; resolves to the project as it
 * is now. Rejects with a `ProjectCommandError`.
 */
export function setProjectTrust(projectId: string, trusted: boolean): Promise<ProjectView> {
  return commands.setProjectTrust({ projectId, trusted });
}

/** Whether a folder is trusted, and the project that decides it (`null`: it is in none). */
export async function getFolderTrust(path: string): Promise<FolderTrust> {
  return commands.getFolderTrust({ path });
}

/**
 * Calls `listener` whenever a project is trusted or its trust is taken back, from anywhere. Resolves
 * to the unsubscribe function.
 */
export async function onProjectTrustChanged(listener: (change: ProjectTrustChange) => void): Promise<() => void> {
  return events.projectTrustChanged.listen((event) => {
    listener(event.payload);
  });
}
