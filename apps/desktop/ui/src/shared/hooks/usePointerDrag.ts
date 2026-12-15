import { useCallback, useEffect, useRef, type PointerEvent as ReactPointerEvent } from "react";

/** How far (CSS pixels) the pointer travels before a press becomes a drag. */
const DRAG_THRESHOLD_PX = 5;

export interface PointerDragOptions<T> {
  /** Travel before the press becomes a drag (default `DRAG_THRESHOLD_PX`). */
  threshold?: number;
  /** `Escape` during a drag cancels it (and goes no further). */
  cancelOnEscape?: boolean;
  /** The press became a drag (the move that crossed the threshold follows with `onMove`). */
  onStart?: (item: T, event: PointerEvent) => void;
  /** Every move of a drag. */
  onMove: (item: T, event: PointerEvent) => void;
  /** The drag ended: released (`dropped`), cancelled, replaced by a new press or unmounted. */
  onEnd?: (item: T, dropped: boolean) => void;
  /** Released over the page, after `onEnd`. */
  onDrop: (item: T, event: PointerEvent) => void;
}

export interface PointerDrag<T> {
  /** Call from the item's `pointerdown`: only the primary button starts. */
  start: (event: ReactPointerEvent, item: T) => void;
  /** Ends what is going on without dropping. */
  cancel: () => void;
}

/**
 * A threshold pointer drag (not the webview's HTML5 drag and drop): a press that travels past the
 * threshold becomes a drag that follows the pressing pointer through window listeners until it is
 * released, cancelled (`pointercancel`, `Escape` when asked, a new press) or the owner unmounts. The
 * handlers are read when each event comes, so they may change between renders.
 */
export function usePointerDrag<T>(options: PointerDragOptions<T>): PointerDrag<T> {
  const latest = useRef(options);
  useEffect(() => {
    latest.current = options;
  });
  const stop = useRef<((dropped: boolean) => void) | null>(null);

  const cancel = useCallback(() => {
    stop.current?.(false);
  }, []);

  const start = useCallback((event: ReactPointerEvent, item: T) => {
    if (event.button !== 0) return;
    stop.current?.(false);
    const { pointerId } = event;
    const startX = event.clientX;
    const startY = event.clientY;
    let dragging = false;

    const move = (e: PointerEvent) => {
      if (e.pointerId !== pointerId) return;
      const handlers = latest.current;
      if (!dragging) {
        if (Math.hypot(e.clientX - startX, e.clientY - startY) < (handlers.threshold ?? DRAG_THRESHOLD_PX)) return;
        dragging = true;
        handlers.onStart?.(item, e);
      }
      handlers.onMove(item, e);
    };
    const up = (e: PointerEvent) => {
      if (e.pointerId !== pointerId) return;
      const wasDragging = dragging;
      finish(true);
      if (wasDragging) latest.current.onDrop(item, e);
    };
    const pointerCancel = (e: PointerEvent) => {
      if (e.pointerId === pointerId) finish(false);
    };
    const keydown = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || !dragging || !latest.current.cancelOnEscape) return;
      e.preventDefault();
      e.stopPropagation();
      finish(false);
    };
    const finish = (dropped: boolean) => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", pointerCancel);
      window.removeEventListener("keydown", keydown, true);
      stop.current = null;
      if (dragging) latest.current.onEnd?.(item, dropped);
    };

    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", pointerCancel);
    window.addEventListener("keydown", keydown, true);
    stop.current = finish;
  }, []);

  useEffect(
    () => () => {
      stop.current?.(false);
    },
    [],
  );

  return { start, cancel };
}
