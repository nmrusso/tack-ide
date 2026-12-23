import { edgeHandleRoom, type PanelSide } from "../../domain/panelLayout";
import { usePaneMaximizeStore } from "./paneMaximize";
import { usePanelLayoutStore } from "./panelLayoutStore";

/**
 * The strips at the window's edges where hidden side panels keep their handles (TECHNICAL.md §5,
 * Layout), for what is drawn over the page: a native view there would take the pointer.
 */

/** Width of the strip at each edge now, in CSS pixels (`0`: none). */
export const edgeHandleRoomNow = (): Record<PanelSide, number> =>
  edgeHandleRoom(usePanelLayoutStore.getState(), usePaneMaximizeStore.getState().paneId !== null);

/** Calls `listener` whenever a strip comes or goes. Returns the function that stops it. */
export function onEdgeHandleRoomChange(listener: () => void): () => void {
  let before = edgeHandleRoomNow();
  const check = () => {
    const now = edgeHandleRoomNow();
    if (now.left === before.left && now.right === before.right) return;
    before = now;
    listener();
  };
  const stops = [usePanelLayoutStore.subscribe(check), usePaneMaximizeStore.subscribe(check)];
  return () => {
    for (const stop of stops) stop();
  };
}
