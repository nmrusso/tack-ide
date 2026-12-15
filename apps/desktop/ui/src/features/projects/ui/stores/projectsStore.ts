import { create } from "zustand";
import type { ProjectView, RecentProjectView } from "@/bindings";
import * as api from "@/features/projects/adapters/projectsApi";
import { toUiError } from "@/shared/adapters/commandError";
import { successorOf } from "@/features/projects/domain/projects";
import type { ProjectError, ProjectErrorKind, ProjectSettingsSection, WorktreeMode } from "@/features/projects/domain/types";

interface ProjectsState {
  /** Open projects, in the order they were opened. */
  projects: ProjectView[];
  /** Where new sessions go by default. */
  activeProjectId: string | null;
  /** Ids of the sidebar groups the user collapsed. */
  collapsedIds: readonly string[];
  /** Whether the backend's open projects are known (until then the app shows neither welcome nor terminal). */
  loaded: boolean;
  /** The folder picker is up or the backend is opening the folder. */
  opening: boolean;
  error: ProjectError | null;
  /** The most recently opened projects (open ones flagged), most recent first. */
  recents: RecentProjectView[];
  /** The project whose settings dialog is open; `null` when it is closed. */
  settingsProjectId: string | null;
  /** The page the project settings dialog shows. */
  settingsSection: ProjectSettingsSection;
  /** Grows with every change of a project's trust: what was read about a folder's trust is old then. */
  trustRevision: number;
  /** The `trustRevision` at which each project (by id) last lost its trust on this run. */
  revokedAt: Readonly<Record<string, number>>;
  load: () => Promise<void>;
  loadRecents: () => Promise<void>;
  /** Asks for a folder and opens it as the active project (activates it if it is open already). */
  openFolder: () => Promise<void>;
  /** Opens a known folder (a recent project) as the active project, without the picker. */
  openPath: (path: string) => Promise<void>;
  closeProject: (projectId: string) => Promise<void>;
  setActive: (projectId: string) => void;
  toggleCollapsed: (projectId: string) => void;
  isCollapsed: (projectId: string) => boolean;
  dismissError: () => void;
  /** Opens (for a project, on `section`: Worktrees by default) or closes the project settings dialog. */
  setSettingsOpen: (projectId: string | null, section?: ProjectSettingsSection) => void;
  setSettingsSection: (section: ProjectSettingsSection) => void;
  /**
   * Saves a project's worktree mode and name template. Resolves to why the backend refused, or
   * `null` once saved (the project in the list is the saved one).
   */
  saveSettings: (projectId: string, mode: WorktreeMode, template: string) => Promise<ProjectErrorKind | null>;
  /**
   * Trusts a project (its folder and worktrees) or takes the trust back. Resolves to why the backend
   * refused, or `null` once saved.
   */
  setTrust: (projectId: string, trusted: boolean) => Promise<ProjectErrorKind | null>;
  /** A project's trust as the backend has it now (an event, or the answer to `setTrust`). */
  applyTrust: (projectId: string, trusted: boolean) => void;
}

const INITIAL = {
  projects: [],
  activeProjectId: null,
  collapsedIds: [],
  loaded: false,
  opening: false,
  error: null,
  recents: [],
  settingsProjectId: null,
  settingsSection: "worktrees",
  trustRevision: 0,
  revokedAt: {},
} satisfies Partial<ProjectsState>;

function toError(action: ProjectError["action"], error: unknown, path: string | null): ProjectError {
  return { action, kind: toUiError(api.isProjectCommandError, error, `projects: ${action}`).kind, path };
}

export const useProjectsStore = create<ProjectsState>()((set, get) => {
  const remove = (projectId: string) => {
    set((state) => ({
      projects: state.projects.filter((p) => p.id !== projectId),
      activeProjectId:
        state.activeProjectId === projectId
          ? successorOf(state.projects, projectId)
          : state.activeProjectId,
      collapsedIds: state.collapsedIds.filter((id) => id !== projectId),
      settingsProjectId: state.settingsProjectId === projectId ? null : state.settingsProjectId,
    }));
  };

  /** Opens the folder `choose` gives (`null`: the user cancelled) as the active project. */
  const opening = async (choose: () => Promise<string | null>) => {
    if (get().opening) return;
    set({ opening: true, error: null });
    let path: string | null = null;
    try {
      path = await choose();
      if (path === null) return;
      const project = await api.openProject(path);
      set((state) => ({
        projects: state.projects.some((p) => p.id === project.id)
          ? state.projects
          : [...state.projects, project],
        activeProjectId: project.id,
        collapsedIds: state.collapsedIds.filter((id) => id !== project.id),
      }));
    } catch (error) {
      set({ error: toError("open", error, path) });
    } finally {
      set({ opening: false });
    }
  };

  return {
    ...INITIAL,
    load: async () => {
      try {
        const listed = await api.listOpenProjects();
        set((state) => {
          const known = new Set(listed.map((p) => p.id));
          const projects = [...listed, ...state.projects.filter((p) => !known.has(p.id))];
          return { projects, activeProjectId: state.activeProjectId ?? projects[0]?.id ?? null };
        });
      } catch (error) {
        console.warn("cannot list the open projects", error);
      } finally {
        set({ loaded: true });
      }
    },
    loadRecents: async () => {
      try {
        set({ recents: await api.listRecentProjects() });
      } catch (error) {
        console.warn("cannot list the recent projects", error);
      }
    },
    openFolder: async () => {
      await opening(() => api.pickFolder());
    },
    openPath: async (path) => {
      await opening(() => Promise.resolve(path));
    },
    closeProject: async (projectId) => {
      const project = get().projects.find((p) => p.id === projectId);
      if (!project) return;
      set({ error: null });
      try {
        await api.closeProject(projectId);
        remove(projectId);
      } catch (error) {
        // The backend does not have it open: the sidebar should not either.
        if (api.isProjectCommandError(error) && error.kind === "notFound") remove(projectId);
        else set({ error: toError("close", error, project.root) });
      }
    },
    setActive: (projectId) => {
      set({ activeProjectId: projectId });
    },
    toggleCollapsed: (projectId) => {
      set((state) => ({
        collapsedIds: state.collapsedIds.includes(projectId)
          ? state.collapsedIds.filter((id) => id !== projectId)
          : [...state.collapsedIds, projectId],
      }));
    },
    isCollapsed: (projectId) => get().collapsedIds.includes(projectId),
    dismissError: () => {
      set({ error: null });
    },
    setSettingsOpen: (projectId, section = "worktrees") => {
      set({ settingsProjectId: projectId, settingsSection: section });
    },
    setSettingsSection: (section) => {
      set({ settingsSection: section });
    },
    saveSettings: async (projectId, mode, template) => {
      try {
        const saved = await api.updateProjectSettings(projectId, mode, template);
        set((state) => ({ projects: state.projects.map((p) => (p.id === saved.id ? saved : p)) }));
        return null;
      } catch (error) {
        return toUiError(api.isProjectCommandError, error, "projects: saving the settings").kind;
      }
    },
    setTrust: async (projectId, trusted) => {
      try {
        const saved = await api.setProjectTrust(projectId, trusted);
        get().applyTrust(saved.id, saved.trusted);
        return null;
      } catch (error) {
        return toUiError(api.isProjectCommandError, error, "projects: changing the trust").kind;
      }
    },
    applyTrust: (projectId, trusted) => {
      set((state) => {
        const trustRevision = state.trustRevision + 1;
        return {
          projects: state.projects.map((p) => (p.id === projectId ? { ...p, trusted } : p)),
          trustRevision,
          revokedAt: trusted ? state.revokedAt : { ...state.revokedAt, [projectId]: trustRevision },
        };
      });
    },
  };
});

/** The open projects, in the order they were opened (the order the sidebar groups sessions by). */
export function useOpenProjects(): readonly ProjectView[] {
  return useProjectsStore((s) => s.projects);
}
