import { useShallow } from "zustand/react/shallow";
import { useOpenProjects } from "@/features/projects";
import { sidebarOrder } from "../../domain/sidebarOrder";
import type { SessionView } from "../../domain/types";
import { useSessionsStore } from "../stores/sessionsStore";

/**
 * The sessions as the sidebar lists them, following both the sessions and the project order; the
 * same list (by reference) while neither changes what it holds.
 */
export function useSidebarOrder(): SessionView[] {
  const projects = useOpenProjects();
  return useSessionsStore(useShallow((s) => sidebarOrder(s.sessions, projects)));
}
