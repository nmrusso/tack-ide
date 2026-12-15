import { useEffect } from "react";
import { useProjectsStore } from "@/features/projects";
import { useEscapeRestoresMaximizedPane } from "@/features/layout";
import { followStores } from "../actions/paneGrid";
import { ProjectPaneGrid } from "./ProjectPaneGrid";
import { SessionDropOverlay } from "./SessionDropOverlay";
import { usePaneShortcuts } from "../hooks/usePaneShortcuts";

/**
 * The center of the window: each open project's pane grid (only the active project's on screen; the
 * others keep their arrangement), the drop zones of a session dragged from the sidebar, the pane
 * shortcuts, and `Esc` restoring a maximized pane when nothing else takes it.
 */
export function SessionWorkspace() {
  const projects = useProjectsStore((s) => s.projects);
  const activeProjectId = useProjectsStore((s) => s.activeProjectId);
  usePaneShortcuts();
  useEscapeRestoresMaximizedPane();
  useEffect(() => followStores(), []);

  return (
    <main className="relative min-h-0 flex-1 bg-background">
      {projects.map((project) => (
        <ProjectPaneGrid key={project.id} project={project} active={project.id === activeProjectId} />
      ))}
      <SessionDropOverlay />
    </main>
  );
}
