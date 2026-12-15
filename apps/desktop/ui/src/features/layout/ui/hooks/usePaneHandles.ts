import { useEffect, useRef, useState } from "react";
import { onPaneGridResize, paneGridBounds, setPaneFocus } from "../stores/paneHandles";

/**
 * While mounted, the pane given `pane` (its panel `api`) takes the keyboard with `focus` (the latest
 * one rendered) whenever the grid focuses it.
 */
export function usePaneFocus(pane: object, focus: () => void): void {
  const latest = useRef(focus);
  useEffect(() => {
    latest.current = focus;
  });
  useEffect(
    () =>
      setPaneFocus(pane, () => {
        latest.current();
      }),
    [pane],
  );
}

/** A project's grid's size, following it (`null` until it is measured). */
export function usePaneGridSize(projectId: string): { width: number; height: number } | null {
  const [size, setSize] = useState<{ width: number; height: number } | null>(null);
  useEffect(() => {
    const measure = () => {
      const box = paneGridBounds(projectId);
      if (box === null) return;
      setSize((before) =>
        before?.width === box.width && before.height === box.height ? before : { width: box.width, height: box.height },
      );
    };
    measure();
    return onPaneGridResize(projectId, measure);
  }, [projectId]);
  return size;
}
