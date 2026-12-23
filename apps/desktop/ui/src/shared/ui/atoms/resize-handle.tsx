import { useEffect, useRef, useState, type HTMLAttributes, type KeyboardEvent, type PointerEvent } from "react";
import { cn } from "@/shared/lib/utils";

/** A drag of the handle, in the terms of its value: positive travel grows the value. */
export interface ResizeDrag {
  /** The value when the press began. */
  startValue: number;
  /** Pointer travel along the handle's axis since the press, in CSS pixels. */
  offset: number;
  /** Pointer travel since the previous move, in CSS pixels. */
  delta: number;
  /** The pointer's `clientX` (vertical handle) or `clientY` (horizontal handle). */
  position: number;
}

export interface ResizeHandleProps
  extends Omit<
    HTMLAttributes<HTMLDivElement>,
    | "onChange"
    | "onPointerDown"
    | "onPointerMove"
    | "onPointerUp"
    | "onPointerCancel"
    | "onLostPointerCapture"
    | "onKeyDown"
    | "onDoubleClick"
    | "onDragStart"
    | "role"
    | "tabIndex"
  > {
  /** Accessible name of the splitter. */
  label: string;
  /** `vertical`: a line between left and right (moves on X); `horizontal`: between top and bottom. */
  orientation: "vertical" | "horizontal";
  /** What it sizes now; announced rounded. */
  value: number;
  min: number;
  /** An unbounded maximum (not measured yet) is left out of `aria-valuemax`. */
  max: number;
  /** Arrow-key step, in the value's unit. */
  step: number;
  /** Step with `Shift` (default: `step`). */
  bigStep?: number;
  /** The value sizes what lies after the handle (right of / below it): moving towards the end shrinks it. */
  reverse?: boolean;
  /** Id of the element it resizes. */
  controls?: string;
  /** The new value from the keyboard (clamped) or from a drag the owner does not take over. */
  onChange: (value: number) => void;
  /** Takes the drag over (a share of a measured box, a delta): `onChange` then only gets the keys. */
  onDragResize?: (drag: ResizeDrag) => void;
  /** The handle was pressed: a drag may follow. */
  onDragStart?: () => void;
  /** Pressed and released where it was: a click, never the end of a drag. */
  onPress?: (() => void) | undefined;
  /** Double-click: back to the default. */
  onReset?: (() => void) | undefined;
  /** `Enter`: collapse what it sizes, or bring it back (ARIA window splitter). */
  onCollapse?: () => void;
}

const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), max);

/** Pointer travel, in CSS pixels, from which a press is a drag. */
const DRAG_TRAVEL = 3;

interface Press {
  pointerId: number;
  /** It travelled enough to be a drag. */
  dragged: boolean;
  start: number;
  last: number;
  startValue: number;
}

/**
 * An ARIA window splitter (TECHNICAL.md §5): focusable, the arrows of its axis step it (`Shift` for
 * bigger steps), `Home`/`End` go to the minimum/maximum, `Enter` collapses or brings back, double-click resets; a
 * pointer drag captures the pointer and ends on release, `pointercancel` or lost capture alike. While
 * dragging it is marked `data-dragging` and the whole window shows the resize cursor.
 */
export function ResizeHandle({
  label,
  orientation,
  value,
  min,
  max,
  step,
  bigStep = step,
  reverse = false,
  controls,
  onChange,
  onDragResize,
  onDragStart,
  onPress,
  onReset,
  onCollapse,
  className,
  ...rest
}: ResizeHandleProps) {
  const press = useRef<Press | null>(null);
  const [dragging, setDragging] = useState(false);
  const vertical = orientation === "vertical";
  const sign = reverse ? -1 : 1;
  const along = (event: PointerEvent<HTMLDivElement>) => (vertical ? event.clientX : event.clientY);

  useEffect(() => {
    if (!dragging) return;
    document.body.style.cursor = vertical ? "col-resize" : "row-resize";
    document.body.style.userSelect = "none";
    return () => {
      document.body.style.cursor = "";
      document.body.style.userSelect = "";
    };
  }, [dragging, vertical]);

  const end = (event: PointerEvent<HTMLDivElement>) => {
    if (press.current?.pointerId !== event.pointerId) return;
    press.current = null;
    setDragging(false);
    if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
  };

  const onPointerUp = (event: PointerEvent<HTMLDivElement>) => {
    const clicked = press.current?.pointerId === event.pointerId && !press.current.dragged;
    end(event);
    if (clicked) onPress?.();
  };

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    event.preventDefault();
    const position = along(event);
    press.current = { pointerId: event.pointerId, dragged: false, start: position, last: position, startValue: value };
    event.currentTarget.setPointerCapture(event.pointerId);
    setDragging(true);
    onDragStart?.();
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const current = press.current;
    if (current?.pointerId !== event.pointerId) return;
    const position = along(event);
    const drag: ResizeDrag = {
      startValue: current.startValue,
      offset: sign * (position - current.start),
      delta: sign * (position - current.last),
      position,
    };
    current.last = position;
    if (Math.abs(position - current.start) >= DRAG_TRAVEL) current.dragged = true;
    if (onDragResize) onDragResize(drag);
    else onChange(clamp(drag.startValue + drag.offset, min, max));
  };

  // Window splitter keys (WAI-ARIA): widget behavior of the focused handle, not an app shortcut.
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const amount = event.shiftKey ? bigStep : step;
    const [back, forward] = vertical ? ["ArrowLeft", "ArrowRight"] : ["ArrowUp", "ArrowDown"];
    let next: number | null = null;
    if (event.key === forward) next = value + sign * amount;
    else if (event.key === back) next = value - sign * amount;
    else if (event.key === "Home") next = min;
    else if (event.key === "End" && Number.isFinite(max)) next = max;
    else if (event.key === "Enter" && onCollapse) {
      event.preventDefault();
      onCollapse();
      return;
    }
    if (next === null) return;
    event.preventDefault();
    onChange(clamp(next, min, max));
  };

  return (
    <div
      {...rest}
      role="separator"
      aria-orientation={orientation}
      aria-label={label}
      aria-controls={controls}
      aria-valuemin={Math.round(min)}
      aria-valuemax={Number.isFinite(max) ? Math.round(max) : undefined}
      aria-valuenow={Math.round(value)}
      tabIndex={0}
      data-dragging={dragging ? "" : undefined}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={end}
      onLostPointerCapture={end}
      onDoubleClick={onReset}
      onKeyDown={onKeyDown}
      className={cn("touch-none outline-none", vertical ? "cursor-col-resize" : "cursor-row-resize", className)}
    />
  );
}
