import { useRef, type PointerEvent } from "react";
import { dropSessionInPane, paneAtPoint } from "@/features/layout";
import { useProjectsStore } from "@/features/projects";
import {
  reorderSessions,
  sidebarOrder,
  useSessionDragStore,
  useSessionsStore,
  type SessionDropTarget,
  type SessionView,
} from "@/features/sessions";
import { usePointerDrag } from "@/shared/hooks/usePointerDrag";

/** `ids` with `id` moved to where `overId` is. */
function moveTo(ids: readonly string[], id: string, overId: string): string[] {
  const target = ids.indexOf(overId);
  const moved = ids.filter((other) => other !== id);
  moved.splice(target, 0, id);
  return moved;
}

/**
 * What is under the pointer: another session of the same project in the sidebar (reorder), or a pane
 * of the session's own project grid (split / replace). Anything else does not take the drop.
 */
function targetAt(session: SessionView, x: number, y: number): SessionDropTarget | null {
  const item = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-session-item]");
  if (item) {
    const overId = item.dataset.sessionId;
    const sameProject = item.dataset.projectId === session.projectId;
    return overId && sameProject && overId !== session.id ? { kind: "reorder", overId } : null;
  }
  if (useProjectsStore.getState().activeProjectId !== session.projectId) return null;
  const pane = paneAtPoint(x, y);
  if (!pane) return null;
  const { left, top, width, height } = pane.rect;
  return { kind: "pane", paneId: pane.paneId, zone: pane.zone, rect: { left, top, width, height } };
}

function commit(session: SessionView, target: SessionDropTarget): void {
  if (target.kind === "pane") {
    dropSessionInPane(session.id, target.paneId, target.zone);
    return;
  }
  const ids = sidebarOrder(useSessionsStore.getState().sessions, useProjectsStore.getState().projects)
    .filter((s) => s.projectId === session.projectId)
    .map((s) => s.id);
  void reorderSessions(moveTo(ids, session.id, target.overId));
}

/**
 * Dragging a session out of the sidebar (pointer events, so it does not depend on the webview's drag
 * and drop): onto another session of its project it reorders them; onto a pane of its project it
 * splits it (edges) or shows there (middle), with the drop zone highlighted meanwhile.
 * `wasDragged()` tells the click that ends a drag apart from a real click.
 */
export function useSessionDrag(session: SessionView) {
  const dragged = useRef(false);
  const target = useRef<SessionDropTarget | null>(null);
  const drag = usePointerDrag<SessionView>({
    onMove: (item, event) => {
      target.current = targetAt(item, event.clientX, event.clientY);
      useSessionDragStore.getState().setDrag({ sessionId: item.id, x: event.clientX, y: event.clientY, target: target.current });
    },
    onEnd: () => {
      useSessionDragStore.getState().setDrag(null);
      dragged.current = true;
    },
    onDrop: (item) => {
      if (target.current) commit(item, target.current);
    },
  });

  const onPointerDown = (event: PointerEvent<HTMLElement>) => {
    if (event.button !== 0) return;
    drag.start(event, session);
    dragged.current = false;
    target.current = null;
  };

  const wasDragged = () => {
    const result = dragged.current;
    dragged.current = false;
    return result;
  };

  return { onPointerDown, wasDragged };
}
