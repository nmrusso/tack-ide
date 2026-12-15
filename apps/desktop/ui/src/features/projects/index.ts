/**
 * Public API of the projects module, for other modules.
 *
 * - `useOpenProjects()`: the open projects, in opening order (the sidebar's order).
 * - `useProjectsStore`: the open projects and the shown one (the workbench's grids follow it);
 *   `ProjectSettingsSection`: the pages of Project settings; `ProjectErrorKind`: why an action failed.
 * - `useWorktreesStore`, `useProjectWorktrees(projectId)`, `worktreeName(worktree)`,
 *   `worktreeContaining(worktrees, path)`, `NO_WORKTREES`, `ProjectWorktree`: each project's worktrees,
 *   which one holds a folder, and how one is named. `WorktreeLabel`: a linked worktree's branch label.
 * - The work context (TECHNICAL.md §3.5 Context): `WorkContext` / `LocationOrigin` and
 *   `sessionContextKey(sessionId)`; `useWorkContextStore`, the worktree picked to look at, per project;
 *   `useWorkContext()` / `currentWorkContext()`, the context the workbench provides
 *   (`provideWorkContext`).
 * - For the sidebar: `ProjectList` (each open project as a group), `OpenFolderButton`, `ProjectErrorAlert`.
 * - Folder trust (TECHNICAL.md §3.5): `useFolderTrust(path)`, whether a folder is trusted and by which
 *   project, live, and `getFolderTrust(path)`, once; `TrustOffer`, what a notice about an untrusted folder
 *   offers; `onProjectTrustChanged`, for what must be read again when a project's trust changes.
 * - For Project settings: `WorktreeSettingsPage` and `TrustSettingsPage`, its Worktrees and Trust pages.
 * - `useProjectsFeed()`: the open projects in a window of its own (the popped-out diff).
 * - For the composition root: `useProjects()` (its wiring, mount once) and `WelcomeScreen` (the main
 *   area while no project is open).
 */
export { OpenFolderButton } from "./ui/components/OpenFolderButton";
export { ProjectErrorAlert } from "./ui/components/ProjectErrorAlert";
export { ProjectList } from "./ui/components/ProjectList";
export { TrustOffer } from "./ui/components/TrustOffer";
export { TrustSettingsPage } from "./ui/components/TrustSettingsPage";
export { WorktreeLabel } from "./ui/components/WorktreeLabel";
export { WorktreeSettingsPage } from "./ui/components/WorktreeSettingsPage";
export { sessionContextKey, type LocationOrigin, type WorkContext } from "./domain/workContext";
export type { ProjectErrorKind, ProjectTrustChange, ProjectSettingsSection, ProjectWorktree } from "./domain/types";
export { worktreeContaining, worktreeName } from "./domain/worktrees";
export { useOpenProjects, useProjectsStore } from "./ui/stores/projectsStore";
export { useWorkContextStore, type WorkPin } from "./ui/stores/workContextStore";
export { currentWorkContext, provideWorkContext, useWorkContext, type WorkContextSource } from "./ui/stores/workContextSource";
export { NO_WORKTREES, useProjectWorktrees, useWorktreesStore } from "./ui/stores/worktreesStore";
export { useFolderTrust } from "./ui/hooks/useFolderTrust";
export { useProjectsFeed } from "./ui/hooks/useProjectsFeed";
export { getFolderTrust, onProjectTrustChanged } from "./adapters/projectsApi";
export { useProjects } from "./ui/hooks/useProjects";
export { WelcomeScreen } from "./ui/components/WelcomeScreen";
