import { useCallback, useState, type PointerEvent as ReactPointerEvent, type RefObject } from "react";
import { usePointerDrag } from "@/shared/hooks/usePointerDrag";

/** Share of a group's body, from its top and bottom, that drops as a new group above or below. */
const SPLIT_BAND = 0.3;

/** Where a dragged (or menu-moved) tab goes. */
export type DockPanelTarget =
  /** Into a group's tab strip, before the tab at `index` (`tabs.length`: at the end). */
  | { kind: "tabs"; groupId: string; index: number }
  /** A new group above or below an existing one. */
  | { kind: "split"; groupId: string; where: "above" | "below" };

/** What the drop would do, drawn while dragging: the target and where its marker goes. */
export interface DockDropIndicator {
  target: DockPanelTarget;
  /** For a drop into a tab strip: the insertion mark's x, relative to the strip. */
  markX: number | null;
}

type Box = Pick<DOMRect, "left" | "top" | "right" | "bottom" | "width" | "height">;

const inside = (box: Box, x: number, y: number) => x >= box.left && x <= box.right && y >= box.top && y <= box.bottom;

/**
 * Where a point drops, over the groups of the dock in `root` (`[data-dock-group]`, each with its tab
 * strip `[data-dock-tabs]` and tabs `[data-dock-tab]`): on a strip, before the first tab whose middle
 * is right of the point; on a group's body, a band at its top or bottom splits it, its middle adds
 * the tab at the end of its strip.
 */
function dropAt(root: HTMLElement, x: number, y: number): DockDropIndicator | null {
  for (const group of root.querySelectorAll<HTMLElement>("[data-dock-group]")) {
    const groupId = group.dataset.dockGroup ?? "";
    const box = group.getBoundingClientRect();
    if (!inside(box, x, y)) continue;
    const strip = group.querySelector<HTMLElement>("[data-dock-tabs]");
    const stripBox = strip?.getBoundingClientRect();
    const tabs = [...(strip?.querySelectorAll<HTMLElement>("[data-dock-tab]") ?? [])];
    if (strip && stripBox && y <= stripBox.bottom) {
      const index = tabs.findIndex((tab) => {
        const tabBox = tab.getBoundingClientRect();
        return x < tabBox.left + tabBox.width / 2;
      });
      const at = index < 0 ? tabs.length : index;
      const edge = tabs[at]?.getBoundingClientRect().left ?? tabs[tabs.length - 1]?.getBoundingClientRect().right ?? stripBox.left;
      return { target: { kind: "tabs", groupId, index: at }, markX: edge - stripBox.left };
    }
    const top = stripBox ? stripBox.bottom : box.top;
    const height = box.bottom - top;
    const fy = height > 0 ? (y - top) / height : 0.5;
    if (fy < SPLIT_BAND) return { target: { kind: "split", groupId, where: "above" }, markX: null };
    if (fy > 1 - SPLIT_BAND) return { target: { kind: "split", groupId, where: "below" }, markX: null };
    return { target: { kind: "tabs", groupId, index: tabs.length }, markX: null };
  }
  return null;
}

/** What the owner hears of a drag besides the drop (the app hides native previews meanwhile). */
export interface DockDragHooks {
  onDragStart?: (() => void) | undefined;
  onDragEnd?: (() => void) | undefined;
}

/**
 * Dragging the dock's tabs with the pointer (not the webview's HTML5 drag and drop): a press on a
 * tab that moves a few pixels becomes a drag; the drop target follows the pointer over `rootRef`'s
 * groups and `onDrop` gets it on release; `Esc` or a cancelled pointer drops nothing. While
 * dragging nothing gets selected, and the owner hears when it starts and ends.
 */
export function useDockDrag(
  rootRef: RefObject<HTMLElement | null>,
  onDrop: (tab: string, target: DockPanelTarget) => void,
  { onDragStart, onDragEnd }: DockDragHooks = {},
): {
  dragged: string | null;
  indicator: DockDropIndicator | null;
  onTabPointerDown: (tab: string, event: ReactPointerEvent<HTMLElement>) => void;
} {
  const [dragged, setDragged] = useState<string | null>(null);
  const [indicator, setIndicator] = useState<DockDropIndicator | null>(null);
  const drag = usePointerDrag<string>({
    cancelOnEscape: true,
    onStart: (tab) => {
      setDragged(tab);
      onDragStart?.();
      document.body.style.userSelect = "none";
      document.body.style.cursor = "grabbing";
    },
    onMove: (_tab, event) => {
      const root = rootRef.current;
      setIndicator(root ? dropAt(root, event.clientX, event.clientY) : null);
    },
    onEnd: () => {
      onDragEnd?.();
      document.body.style.userSelect = "";
      document.body.style.cursor = "";
      setDragged(null);
      setIndicator(null);
    },
    onDrop: (tab, event) => {
      const root = rootRef.current;
      const drop = root ? dropAt(root, event.clientX, event.clientY) : null;
      if (drop) onDrop(tab, drop.target);
    },
  });
  const { start } = drag;

  const onTabPointerDown = useCallback(
    (tab: string, event: ReactPointerEvent<HTMLElement>) => {
      start(event, tab);
    },
    [start],
  );

  return { dragged, indicator, onTabPointerDown };
}
