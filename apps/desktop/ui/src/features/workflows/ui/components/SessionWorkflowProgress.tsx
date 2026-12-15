import { useEffect, useRef } from "react";
import type { WorkflowLocation } from "@/features/workflows/domain/types";
import { useSessionProgressStore } from "@/features/workflows/ui/stores/sessionProgressStore";
import { locationKey } from "@/features/workflows/domain/progress";
import { WorkflowProgressBadge } from "./WorkflowProgressBadge";

interface SessionWorkflowProgressProps {
  sessionId: string;
  /** Where the session works: its folder, branch (`null` = checked out there) and name. */
  location: WorkflowLocation;
  className?: string;
}

/**
 * The mini `3/8` of a session's plan, next to it in the sessions list; nothing without a plan. Read
 * once per place (a new place reads it), then again only when that place's artifacts change
 * (`useWorkflowProgress`), never because the session's status changed.
 */
export function SessionWorkflowProgress({ sessionId, location, className }: SessionWorkflowProgressProps) {
  const key = locationKey(location);
  const progress = useSessionProgressStore((s) => s.progress[key] ?? null);
  const latest = useRef(location);
  useEffect(() => {
    latest.current = location;
  });

  useEffect(() => {
    useSessionProgressStore.getState().ensure(sessionId, latest.current);
  }, [sessionId, key]);

  if (!progress) return null;
  return <WorkflowProgressBadge progress={progress} {...(className ? { className } : {})} />;
}
