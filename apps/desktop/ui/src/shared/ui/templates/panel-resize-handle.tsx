import { cn } from "@/shared/lib/utils";
import { ResizeHandle } from "@/shared/ui/atoms/resize-handle";

export interface PanelResizeHandleProps {
  side: "left" | "right";
  /** Accessible name of the splitter. */
  label: string;
  /** Id of the panel it resizes. */
  panelId: string;
  /** The panel's width now, in CSS pixels. */
  width: number;
  min: number;
  max: number;
  onResize: (width: number) => void;
  /** Double-click: back to the default width. */
  onReset: () => void;
  /** `Enter`: hide the panel (ARIA window splitter). */
  onCollapse: () => void;
}

/** Arrow-key step, and with Shift, in CSS pixels. */
const KEY_STEP = 16;
const BIG_KEY_STEP = 64;

/**
 * The border between a side panel and the center: drag it (or focus it and use the arrows, `Home`,
 * `End`) to resize the panel, double-click it for the default width, `Enter` to hide the panel. An
 * ARIA window splitter whose value is the panel's width.
 */
export function PanelResizeHandle({ side, label, panelId, width, min, max, onResize, onReset, onCollapse }: PanelResizeHandleProps) {
  return (
    <ResizeHandle
      orientation="vertical"
      label={label}
      controls={panelId}
      value={width}
      min={min}
      max={max}
      step={KEY_STEP}
      bigStep={BIG_KEY_STEP}
      // The left panel grows as its border moves right; the right panel, as its border moves left.
      reverse={side === "right"}
      onChange={(next) => {
        onResize(Math.round(next));
      }}
      onReset={onReset}
      onCollapse={onCollapse}
      className={cn(
        // A 7px grab area centered on the border, a line that shows on hover, focus and while dragging.
        "absolute inset-y-0 z-30 w-[7px]",
        "after:absolute after:inset-y-0 after:left-[3px] after:w-px after:transition-colors after:delay-75",
        "hover:after:w-0.5 hover:after:bg-primary/70 focus-visible:after:w-0.5 focus-visible:after:bg-primary",
        "data-[dragging]:after:w-0.5 data-[dragging]:after:bg-primary",
        side === "left" ? "-right-1" : "-left-1",
      )}
    />
  );
}
