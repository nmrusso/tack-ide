import { useEffect, type ComponentProps } from "react";
import { useAgentsStore, useSubagentsActivity } from "@/features/agents/ui/stores/agentsStore";
import { SessionStatusBadge } from "@/features/session-status";
import type { SessionView } from "@/features/sessions";

interface SessionActivityBadgeProps extends Omit<ComponentProps<typeof SessionStatusBadge>, "status" | "subagents"> {
  session: Pick<SessionView, "id" | "status">;
}

/**
 * A session's dot or badge wherever the app draws one: its status together with what its subagents do
 * (one waiting for the user, or working while the main agent is idle).
 */
export function SessionActivityBadge({ session, ...badge }: SessionActivityBadgeProps) {
  const subagents = useSubagentsActivity(session.id);

  useEffect(() => {
    useAgentsStore.getState().ensureLoaded(session.id);
  }, [session.id]);

  return <SessionStatusBadge status={session.status} subagents={subagents} {...badge} />;
}
