import type { IDockviewPanelProps } from "dockview-react";
import { SubagentRequestBar } from "@/features/inbox";
import { PartBoundary } from "@/features/layout";
import { useProjectsStore } from "@/features/projects";
import { SessionPane, useSessionsStore } from "@/features/sessions";

/**
 * A session's pane: its terminal and, over its first lines while the session is on screen, the request
 * one of its subagents has for the user.
 */
export function SessionPaneWithRequests(props: IDockviewPanelProps) {
  const sessionId = props.api.id;
  const projectId = useSessionsStore((s) => s.sessions.find((session) => session.id === sessionId)?.projectId);
  const onScreen = useProjectsStore((s) => projectId !== undefined && s.activeProjectId === projectId);
  return (
    <div className="relative h-full w-full">
      <SessionPane {...props} />
      {onScreen && (
        <PartBoundary part="part" resetKeys={[sessionId]}>
          <SubagentRequestBar sessionId={sessionId} />
        </PartBoundary>
      )}
    </div>
  );
}
