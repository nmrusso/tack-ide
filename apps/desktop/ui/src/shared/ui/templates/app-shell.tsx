import { useLayoutEffect, useRef, type ReactNode } from "react";
import { cn } from "@/shared/lib/utils";
import { PanelResizeHandle } from "./panel-resize-handle";

/** One side panel as the owner keeps it: what it holds, its size and state, its rail and splitter. */
export interface AppShellPanel {
  /** Element id of the panel (what its splitter, rail and toggle buttons control). */
  id: string;
  content: ReactNode;
  /** Its width on screen, in CSS pixels. */
  width: number;
  /** Hidden behind its rail (still mounted, so it keeps its state). */
  collapsed: boolean;
  /** What the hidden panel leaves: something that shows it again (a thin full-height button). */
  rail: ReactNode;
  /** The splitter on its inner border. */
  splitter: {
    /** Accessible name. */
    label: string;
    min: number;
    max: number;
    onResize: (width: number) => void;
    /** Double-click: back to the default width. */
    onReset: () => void;
    /** `Enter`: hide the panel. */
    onCollapse: () => void;
  };
}

export interface AppShellProps {
  left: AppShellPanel;
  main: ReactNode;
  right: AppShellPanel;
  statusBar: ReactNode;
  /** A center pane takes the window: both panels step aside (hidden, still mounted, no rail). */
  aside?: boolean;
  /**
   * Hiding or showing a panel took the keyboard away (it was in the panel, on its splitter or on its
   * rail): the owner gives it back.
   */
  onFocusLost?: (() => void) | undefined;
}

interface SidePanelProps {
  side: "left" | "right";
  panel: AppShellPanel;
  aside: boolean;
  onFocusLost?: (() => void) | undefined;
}

/**
 * One side panel's column: the panel (kept mounted while hidden, so it keeps its state) with its
 * splitter on the inner border, or the rail when it is hidden.
 */
function SidePanel({ side, panel, aside, onFocusLost }: SidePanelProps) {
  const { id, content, width, collapsed, rail, splitter } = panel;
  const columnRef = useRef<HTMLDivElement>(null);
  const previous = useRef(collapsed);

  // The keyboard was in what just hid (the panel, its splitter) or on what just went (the rail).
  useLayoutEffect(() => {
    if (previous.current === collapsed) return;
    previous.current = collapsed;
    const active = document.activeElement;
    if (!active || active === document.body || columnRef.current?.contains(active)) onFocusLost?.();
  }, [collapsed, onFocusLost]);

  return (
    // The column stays in the grid even when the panel steps aside (a hidden grid item would leave
    // the grid and the center would fall into its 0px track); what hides is the panel inside.
    <div ref={columnRef} data-panel={side} className={cn("relative flex min-h-0 min-w-0", aside && "overflow-hidden")}>
      <div
        id={id}
        hidden={collapsed || aside}
        className="grid min-h-0 min-w-0 flex-1 grid-cols-[minmax(0,1fr)] grid-rows-[minmax(0,1fr)]"
      >
        {content}
      </div>
      {aside ? null : collapsed ? (
        rail
      ) : (
        <PanelResizeHandle
          side={side}
          label={splitter.label}
          panelId={id}
          width={width}
          min={splitter.min}
          max={splitter.max}
          onResize={splitter.onResize}
          onReset={splitter.onReset}
          onCollapse={splitter.onCollapse}
        />
      )}
    </div>
  );
}

/**
 * Window layout: left panel | main | right panel, with the status bar along the bottom. Each side
 * panel is resizable from its inner border and can hide behind its rail; while `aside`, both step
 * aside and the center takes the window. The center only gets a new size: what it holds refits on
 * its own (each part watches its container).
 */
export function AppShell({ left, main, right, statusBar, aside = false, onFocusLost }: AppShellProps) {
  const leftWidth = aside ? 0 : left.width;
  const rightWidth = aside ? 0 : right.width;
  return (
    <div
      data-app-shell=""
      className="grid h-full grid-rows-[minmax(0,1fr)_auto] bg-background text-foreground"
      style={{ gridTemplateColumns: `${String(leftWidth)}px minmax(0, 1fr) ${String(rightWidth)}px` }}
    >
      <SidePanel side="left" panel={left} aside={aside} onFocusLost={onFocusLost} />
      <div className="flex min-w-0 flex-col">{main}</div>
      <SidePanel side="right" panel={right} aside={aside} onFocusLost={onFocusLost} />
      <div className="col-span-3">{statusBar}</div>
    </div>
  );
}
