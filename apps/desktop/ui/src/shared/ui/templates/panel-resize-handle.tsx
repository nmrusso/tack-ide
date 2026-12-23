import { cn } from "@/shared/lib/utils";
import { ResizeHandle } from "@/shared/ui/atoms/resize-handle";

export interface PanelResizeHandleProps {
  side: "left" | "right";
  /** Accessible name of the splitter; what it does now (resize the panel, or show the hidden one). */
  label: string;
  /** Tooltip. */
  title?: string | undefined;
  /** Id of the panel it resizes. */
  panelId: string;
  /** The panel is hidden: the handle is a strip at the window's edge. */
  collapsed: boolean;
  /** The panel's width now, in CSS pixels. */
  width: number;
  min: number;
  max: number;
  /** Width of the strip at the window's edge, in CSS pixels. */
  edgeWidth: number;
  /** The width the keys ask for, between `min` and `max`. */
  onResize: (width: number) => void;
  /** The border was pressed: a drag may follow. */
  onDragStart: () => void;
  /** The width the pointer asks for, as it is: below `min` or negative too. The owner decides. */
  onDrag: (width: number) => void;
  /** Double-click: back to the default width. */
  onReset: () => void;
  /** `Enter`: hide the panel (ARIA window splitter). */
  onCollapse: () => void;
  /** `Enter` or a click on the strip: show the hidden panel. */
  onExpand: () => void;
  /** A growing key on the strip: show the hidden panel, the next ones resize it. */
  onGrow: () => void;
}

/** Arrow-key step, and with Shift, in CSS pixels. */
const KEY_STEP = 16;
const BIG_KEY_STEP = 64;

/** A 7px grab area centered on the border, a line that shows on hover, focus and while dragging. */
const BORDER = cn(
  "z-30 w-[7px]",
  "after:absolute after:inset-y-0 after:left-[3px] after:w-px after:transition-colors after:delay-75",
  "hover:after:w-0.5 hover:after:bg-primary/70 focus-visible:after:w-0.5 focus-visible:after:bg-primary",
  "data-[dragging]:after:w-0.5 data-[dragging]:after:bg-primary",
);

/** A strip over the center's edge, not seen until the pointer or the keyboard is on it. */
const EDGE_STRIP = cn(
  "z-40 transition-colors delay-75",
  "hover:bg-primary/70 focus-visible:bg-primary data-[dragging]:bg-primary",
);

/**
 * The border between a side panel and the center: drag it (or focus it and use the arrows, `Home`,
 * `End`) to resize the panel, double-click it for the default width, `Enter` to hide the panel. An
 * ARIA window splitter whose value is the panel's width. While the panel is hidden (`0`) it is a
 * strip at the window's edge that shows it: a click, a drag, `Enter`. One element in both states, so
 * a drag that hides the panel keeps the pointer and can bring it back.
 */
export function PanelResizeHandle(props: PanelResizeHandleProps) {
  const { side, label, title, panelId, collapsed, width, min, max, edgeWidth } = props;
  const { onResize, onDragStart, onDrag, onReset, onCollapse, onExpand, onGrow } = props;
  return (
    <ResizeHandle
      orientation="vertical"
      label={label}
      title={title}
      controls={panelId}
      value={collapsed ? 0 : width}
      min={collapsed ? 0 : min}
      max={max}
      step={KEY_STEP}
      bigStep={BIG_KEY_STEP}
      // The left panel grows as its border moves right; the right panel, as its border moves left.
      reverse={side === "right"}
      onChange={(next) => {
        if (!collapsed) onResize(Math.round(next));
        else if (next > 0) onGrow();
      }}
      onDragStart={onDragStart}
      onDragResize={({ startValue, offset }) => {
        onDrag(startValue + offset);
      }}
      onPress={collapsed ? onExpand : undefined}
      onReset={collapsed ? undefined : onReset}
      onCollapse={collapsed ? onExpand : onCollapse}
      style={collapsed ? { width: edgeWidth } : undefined}
      className={cn(
        "absolute inset-y-0",
        collapsed ? EDGE_STRIP : BORDER,
        side === "left" ? (collapsed ? "left-0" : "-right-1") : collapsed ? "right-0" : "-left-1",
      )}
    />
  );
}
