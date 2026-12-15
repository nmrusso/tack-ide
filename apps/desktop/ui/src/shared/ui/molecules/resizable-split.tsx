import { useRef, type ReactNode } from "react";
import { ResizeHandle } from "@/shared/ui/atoms/resize-handle";

interface ResizableSplitProps {
  top: ReactNode;
  bottom: ReactNode;
  /** Accessible name of the handle between the two sections. */
  label: string;
  /** Share of the height the top section takes (0–1). */
  ratio: number;
  /** The share a double-click on the handle puts back. */
  defaultRatio: number;
  onRatioChange: (ratio: number) => void;
  /** Smallest share either section can get. */
  minRatio?: number;
}

/** Keyboard step of the handle (percent of the height), per the ARIA window splitter pattern. */
const KEY_STEP = 5;

const clamp = (value: number, min: number) => Math.min(1 - min, Math.max(min, value));
/** Shares are kept to a hundredth: steady values for the store and for `aria-valuenow`. */
const round = (value: number) => Math.round(value * 100) / 100;

/**
 * Two sections stacked vertically with a draggable handle between them (its owner keeps the share).
 * The handle is an ARIA window splitter whose value is the top section's share in percent:
 * focusable, the up/down arrows move it, a double-click puts the default split back.
 */
export function ResizableSplit({ top, bottom, label, ratio, defaultRatio, onRatioChange, minRatio = 0.1 }: ResizableSplitProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const shown = clamp(ratio, minRatio);
  const change = (next: number) => {
    onRatioChange(round(clamp(next, minRatio)));
  };

  return (
    <div
      ref={containerRef}
      className="grid min-h-0 flex-1"
      style={{ gridTemplateRows: `minmax(0, ${shown}fr) auto minmax(0, ${round(1 - shown)}fr)` }}
    >
      <div className="min-h-0 overflow-y-auto">{top}</div>
      <ResizeHandle
        orientation="horizontal"
        label={label}
        value={shown * 100}
        min={minRatio * 100}
        max={(1 - minRatio) * 100}
        step={KEY_STEP}
        onChange={(percent) => {
          change(percent / 100);
        }}
        onDragResize={({ position }) => {
          const box = containerRef.current?.getBoundingClientRect();
          if (box && box.height > 0) change((position - box.top) / box.height);
        }}
        onReset={() => {
          onRatioChange(defaultRatio);
        }}
        className="h-1 border-t border-border bg-transparent hover:bg-primary/30 focus-visible:bg-primary/50"
      />
      <div className="min-h-0 overflow-y-auto">{bottom}</div>
    </div>
  );
}
