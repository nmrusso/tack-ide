import { useEffect } from "react";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { useShortcutHandler } from "@/shared/shortcuts";
import { useProjectsEvents } from "./useProjectsEvents";

/**
 * App-level wiring of projects: loads the ones the backend has open, keeps each one's worktrees
 * current and gives `Ctrl+Shift+O` (open another folder) its action. Mount once, at the app's root.
 */
export function useProjects(): void {
  useProjectsEvents();
  useEffect(() => {
    void useProjectsStore.getState().load();
  }, []);
  useShortcutHandler("project.open", () => {
    void useProjectsStore.getState().openFolder();
  });
}
