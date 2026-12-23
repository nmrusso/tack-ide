import { useLayoutEffect, useRef, type ReactNode } from "react";
import { cn } from "@/shared/lib/utils";
import { PanelResizeHandle, type PanelResizeHandleProps } from "./panel-resize-handle";

/** One side panel as the owner keeps it: what it holds, its size and state, its splitter. */
export interface AppShellPanel {
  /** Element id of the panel (what its splitter and toggle buttons control). */
  id: string;
  content: ReactNode;
  /** Its width on screen, in CSS pixels (`0` while hidden). */
  width: number;
  /** Hidden (still mounted, so it keeps its state): it takes no room. */
  collapsed: boolean;
  /** The splitter on its inner border; at the window's edge while the panel is hidden. */
  splitter: Omit<PanelResizeHandleProps, "side" | "panelId" | "collapsed" | "width" | "onGrow">;
}

export interface AppShellProps {
  left: AppShellPanel;
  main: ReactNode;
  right: AppShellPanel;
  statusBar: ReactNode;
  /** A center pane takes the window: both panels step aside (hidden, still mounted, no splitter). */
  aside?: boolean;
  /**
   * A panel hid or showed with the keyboard in it or on its splitter: the owner gives it back to what
   * the user works in. Not when an arrow on the splitter showed it: the next ones resize it.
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
 * splitter on the inner border. Hidden, the column has no width and the splitter lies over the
 * center's edge: the same element, so a drag goes on across both.
 */
function SidePanel({ side, panel, aside, onFocusLost }: SidePanelProps) {
  const { id, content, width, collapsed, splitter } = panel;
  const columnRef = useRef<HTMLDivElement>(null);
  const previous = useRef(collapsed);
  /** An arrow on the splitter is showing the panel: a held one must not end up typed elsewhere. */
  const growing = useRef(false);

  // The keyboard was in what just hid, or on the splitter that hid or showed it.
  useLayoutEffect(() => {
    if (previous.current === collapsed) return;
    previous.current = collapsed;
    const keepsKeyboard = growing.current;
    growing.current = false;
    if (keepsKeyboard) return;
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
      {!aside && (
        <PanelResizeHandle
          {...splitter}
          side={side}
          panelId={id}
          collapsed={collapsed}
          width={width}
          onGrow={() => {
            growing.current = true;
            splitter.onExpand();
          }}
        />
      )}
    </div>
  );
}

/**
 * Window layout: left panel | main | right panel, with the status bar along the bottom. Each side
 * panel is resizable from its inner border and can hide completely; while `aside`, both step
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
