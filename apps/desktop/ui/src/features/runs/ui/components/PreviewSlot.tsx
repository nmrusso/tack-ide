import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  edgeHandleRoomNow,
  interfaceScale,
  onEdgeHandleRoomChange,
  onPaneGridResize,
  paneGridBounds,
  useInterfaceSizeStore,
  type PaneGridBounds,
} from "@/features/layout";
import { PREVIEW_WIDTHS, type PreviewWidth } from "@/features/runs/domain/previews";
import { clampRect, edgeInsets, type Rect } from "../../domain/previewLayout";
import { removePreviewSlot, setPreviewSlot } from "../actions/previewHost";

interface PreviewSlotProps {
  /** One slot per preview pane (its project). */
  slotId: string;
  /** The project whose grid shows the pane: the slot never leaves that grid's box. */
  projectId: string;
  runId: string;
  worktree: string;
  /** Its pane is on screen (its project's grid shows). */
  onScreen: boolean;
  width: PreviewWidth;
}

function rectOf(box: PaneGridBounds): Rect {
  return { x: box.left, y: box.top, width: box.width, height: box.height };
}

/**
 * The place a run's native preview is laid over (TECHNICAL.md §3.5 Preview): its rect is sent on
 * every size or layout change (a `ResizeObserver` on it, on the page area around it and on its
 * grid, window resizes), `null` while off screen; at a width preset it is centered at that width. The
 * page is not zoomed with the interface: a preset is that many pixels of the window, at any interface size.
 * The rect sent never leaves the page area nor the grid (a native view is drawn above everything),
 * and where the page area reaches the window's edge it stays clear of a hidden side panel's handle.
 * When the pane cannot be as wide as the preset (the window is too small), the page shows narrower
 * and a hint above it says so. What it shows itself is only seen while the preview hides (an
 * overlay is open over it).
 */
export function PreviewSlot({ slotId, projectId, runId, worktree, onScreen, width }: PreviewSlotProps) {
  const { t } = useTranslation();
  const ref = useRef<HTMLDivElement>(null);
  const fixed = PREVIEW_WIDTHS[width];
  const scale = useInterfaceSizeStore(interfaceScale);
  /** The width the page has when it is narrower than the preset. */
  const [narrowed, setNarrowed] = useState<number | null>(null);

  useEffect(() => {
    const element = ref.current;
    const frame = element?.parentElement;
    if (!element || !frame) return;
    const report = () => {
      const box = rectOf(frame.getBoundingClientRect());
      const clear = edgeInsets(box, edgeHandleRoomNow(), window.innerWidth);
      // As padding, so a device width stays centered in what is left.
      frame.style.paddingLeft = `${String(clear.left)}px`;
      frame.style.paddingRight = `${String(clear.right)}px`;
      const area = { ...box, x: box.x + clear.left, width: box.width - clear.left - clear.right };
      const room = Math.round(area.width * scale);
      setNarrowed(fixed !== null && room > 0 && room < fixed ? room : null);
      // The grid's box, as the workbench measures it.
      const grid = paneGridBounds(projectId);
      const bounds = grid ? [area, rectOf(grid)] : [area];
      setPreviewSlot(slotId, { runId, worktree, rect: onScreen ? clampRect(rectOf(element.getBoundingClientRect()), bounds) : null });
    };
    report();
    if (!onScreen) {
      return () => {
        removePreviewSlot(slotId);
      };
    }
    let next = 0;
    // A layout change moves the slot on the next frame: measure once it has settled.
    const later = () => {
      cancelAnimationFrame(next);
      next = requestAnimationFrame(report);
      report();
    };
    const observer = new ResizeObserver(later);
    observer.observe(element);
    // A sash moved: the page area changes even when a preset keeps the slot's own width.
    observer.observe(frame);
    const stopGrid = onPaneGridResize(projectId, later);
    const stopEdges = onEdgeHandleRoomChange(later);
    window.addEventListener("resize", later);
    return () => {
      cancelAnimationFrame(next);
      observer.disconnect();
      stopGrid();
      stopEdges();
      window.removeEventListener("resize", later);
      removePreviewSlot(slotId);
    };
  }, [slotId, projectId, runId, worktree, onScreen, fixed, scale]);

  return (
    <div className="flex h-full min-h-0 w-full flex-col bg-muted/30">
      {narrowed !== null && fixed !== null && (
        <p role="status" className="shrink-0 truncate bg-warning/15 px-2 py-0.5 text-center text-[11px] text-warning">
          {t("runs.preview.narrowed", { width: narrowed, device: fixed })}
        </p>
      )}
      <div data-preview-frame className="flex min-h-0 w-full flex-1 justify-center overflow-hidden">
        <div
          ref={ref}
          data-preview-slot={runId}
          style={fixed === null ? undefined : { width: `min(${String(fixed / scale)}px, 100%)` }}
          className="flex h-full w-full items-center justify-center bg-background text-xs text-muted-foreground"
        >
          <span className="px-4 text-center">{t("runs.preview.suspended")}</span>
        </div>
      </div>
    </div>
  );
}
