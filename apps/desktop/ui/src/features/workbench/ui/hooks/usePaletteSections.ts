import { NO_RUNS, subagentsActivity, useAgentsStore, type AgentRun } from "@/features/agents";
import type { ProjectView } from "@/bindings";
import { usePaletteCatalog, type CatalogItem } from "@/features/catalog";
import { useActiveFilePath, useOpenFiles, type OpenFile } from "@/features/files";
import { useProjectsStore, useWorktreesStore, type ProjectWorktree } from "@/features/projects";
import { sidebarOrder, useSessionsStore, type SessionView } from "@/features/sessions";
import { sessionStatusTone } from "@/features/session-status";
import { hasShortcutHandler, shortcutsByScope, useShortcutBindings, type Shortcut, type ShortcutId } from "@/shared/shortcuts";
import { useActiveContext } from "../stores/activeContext";
import { listedWorktrees, recentFilesFirst, waitingFirst, type ListedWorktree } from "../../domain/paletteSections";

/** A session the palette lists, with what its entry shows: its project, whether it waits, its subagents. */
interface PaletteSession {
  readonly session: SessionView;
  readonly projectName: string;
  readonly waiting: boolean;
  readonly runs: readonly AgentRun[];
}

/** What each section of the palette lists, in its order. */
export interface PaletteSections {
  /** Waiting sessions first, then in sidebar order, each with its subagents. */
  readonly sessions: readonly PaletteSession[];
  /** The global actions that have a handler now (the palette never lists itself). */
  readonly actions: readonly Shortcut[];
  /** The skills and commands of where the active session works. */
  readonly catalog: readonly CatalogItem[];
  /** The session a skill or command is typed into. */
  readonly activeSessionId: string | null;
  readonly projects: readonly ProjectView[];
  /** The worktrees of the projects that have more than one. */
  readonly worktrees: readonly ListedWorktree<ProjectView, ProjectWorktree>[];
  /** The file shown last first, then the others, latest opened first. */
  readonly recentFiles: readonly OpenFile[];
}

/** The palette never lists itself. */
const NOT_LISTED: ReadonlySet<ShortcutId> = new Set<ShortcutId>(["palette.open"]);

/** What the palette lists, read while it is open (it follows the stores and the bindings). */
export function usePaletteSections(): PaletteSections {
  useShortcutBindings();
  const sessions = useSessionsStore((s) => s.sessions);
  const activeSessionId = useSessionsStore((s) => s.activeId);
  const projects = useProjectsStore((s) => s.projects);
  const worktreesByProject = useWorktreesStore((s) => s.byProject);
  const files = useOpenFiles();
  const activePath = useActiveFilePath();
  const runs = useAgentsStore((s) => s.runs);
  const catalog = usePaletteCatalog(useActiveContext());

  const isWaiting = (session: SessionView) =>
    sessionStatusTone(session.status, subagentsActivity(runs[session.id] ?? NO_RUNS)) === "waiting";
  const projectName = (projectId: string) => projects.find((p) => p.id === projectId)?.name ?? "";
  return {
    sessions: waitingFirst(sidebarOrder(sessions, projects), isWaiting).map((session) => ({
      session,
      projectName: projectName(session.projectId),
      waiting: isWaiting(session),
      runs: runs[session.id] ?? NO_RUNS,
    })),
    actions: shortcutsByScope("global").filter((shortcut) => !NOT_LISTED.has(shortcut.id) && hasShortcutHandler(shortcut.id)),
    catalog,
    activeSessionId,
    projects,
    worktrees: listedWorktrees(projects, worktreesByProject),
    recentFiles: recentFilesFirst(files, activePath),
  };
}
