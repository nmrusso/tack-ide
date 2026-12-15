import { create } from "zustand";
import type { DropZone } from "@/features/layout";

/** Where a session dragged from the sidebar would land if dropped now. */
export type SessionDropTarget =
  | {
      kind: "pane";
      paneId: string;
      zone: DropZone;
      /** The pane's box on screen (viewport coordinates), to draw the drop zone over it. */
      rect: { left: number; top: number; width: number; height: number };
    }
  | { kind: "reorder"; overId: string };

interface SessionDrag {
  sessionId: string;
  /** Pointer position (viewport coordinates), for the drag chip. */
  x: number;
  y: number;
  target: SessionDropTarget | null;
}

interface SessionDragState {
  /** The session being dragged from the sidebar, if any. */
  drag: SessionDrag | null;
  setDrag: (drag: SessionDrag | null) => void;
}

/** The sidebar → pane grid drag in progress (pointer events, not the webview's drag and drop). */
export const useSessionDragStore = create<SessionDragState>()((set) => ({
  drag: null,
  setDrag: (drag) => {
    set({ drag });
  },
}));
