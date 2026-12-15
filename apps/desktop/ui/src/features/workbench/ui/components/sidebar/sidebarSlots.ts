import { createContext, useContext, type ComponentType, type ReactNode } from "react";

/** What a row mark is given: the session's (or its subagent's) row it sits on. */
export interface SessionRowMarkProps {
  sessionId: string;
  subagentId?: string | null;
  className?: string;
}

/**
 * What other features show in the sessions sidebar, handed in by the composition root (the sidebar
 * knows no other feature): a section above the projects, and a mark on each session's and
 * subagent's row (the runs feature: every live run, and the running indicator).
 */
export interface SessionSidebarSlots {
  readonly aboveProjects?: ReactNode;
  readonly RowMark?: ComponentType<SessionRowMarkProps>;
}

export const SessionSidebarSlotsContext = createContext<SessionSidebarSlots>({});

/** The sidebar's slots (none outside a sidebar). */
export function useSessionSidebarSlots(): SessionSidebarSlots {
  return useContext(SessionSidebarSlotsContext);
}
