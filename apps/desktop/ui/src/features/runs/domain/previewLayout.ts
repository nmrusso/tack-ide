/**
 * The preview pane's geometry (TECHNICAL.md §5, Runs and preview), pure: the minimum size its pane
 * asks of the grid while the page shows at a device width (so the sash stops there instead of
 * squeezing the page), the native view's bounds clamped to the boxes that contain it, clear of the
 * window's edge handles and put in the window's pixels, and the height of the annotations area below the page.
 */

export const PREVIEW_LAYOUT = {
  /** Horizontal pixels of the pane around the page (borders). */
  chrome: 2,
  /** The toolbar wrapped on three rows at a phone's width, the "Runs here" row and the picking bar. */
  toolbar: 120,
  /** The least height of the page at a device width. */
  minViewport: 240,
  /** The least height of the page while it fills the pane and annotations show below it. */
  minFillViewport: 120,
  /** The border between the page and the annotations. */
  splitter: 6,
  /** The annotations area: its default and least height. */
  defaultAnnotations: 240,
  minAnnotations: 120,
  /** Room the grid keeps for a neighbouring pane (dockview's own minimum, and a sash). */
  neighbour: 120,
} as const;

/** dockview's minimum for a pane, which applies again once the page fills the pane. */
const DOCKVIEW_MINIMUM = 100;

export interface Size {
  width: number;
  height: number;
}

/**
 * The pane's minimum size: at a device width, that width plus the chrome and the toolbar plus a
 * usable page; the open annotations (`annotationsHeight`) add theirs below. Capped to what the
 * grid (`available`) can give while leaving room for a neighbour; dockview's default otherwise.
 */
export function previewMinimumSize(device: number | null, annotationsHeight: number | null, available: Size | null): Size {
  const below = annotationsHeight === null ? 0 : annotationsHeight + PREVIEW_LAYOUT.splitter;
  const width = device === null ? DOCKVIEW_MINIMUM : device + PREVIEW_LAYOUT.chrome;
  const height =
    device !== null
      ? PREVIEW_LAYOUT.toolbar + PREVIEW_LAYOUT.minViewport + below
      : annotationsHeight === null
        ? DOCKVIEW_MINIMUM
        : PREVIEW_LAYOUT.toolbar + PREVIEW_LAYOUT.minFillViewport + below;
  const cap = (wanted: number, room: number | undefined) =>
    room === undefined || room <= 0 ? wanted : Math.max(DOCKVIEW_MINIMUM, Math.min(wanted, room - PREVIEW_LAYOUT.neighbour));
  return { width: cap(width, available?.width), height: cap(height, available?.height) };
}

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * How far `area` reaches into the strips kept free at the window's edges (`room`, for the handles of
 * hidden side panels), on each side: what a native view laid over it has to leave.
 */
export function edgeInsets(
  area: Rect,
  room: { readonly left: number; readonly right: number },
  windowWidth: number,
): { left: number; right: number } {
  return {
    left: room.left === 0 ? 0 : Math.max(0, room.left - area.x),
    right: room.right === 0 ? 0 : Math.max(0, area.x + area.width - (windowWidth - room.right)),
  };
}

/** `rect` cut to what lies inside every one of `bounds` (no area left: zero width and height). */
export function clampRect(rect: Rect, bounds: readonly Rect[]): Rect {
  let left = rect.x;
  let top = rect.y;
  let right = rect.x + rect.width;
  let bottom = rect.y + rect.height;
  for (const box of bounds) {
    left = Math.max(left, box.x);
    top = Math.max(top, box.y);
    right = Math.min(right, box.x + box.width);
    bottom = Math.min(bottom, box.y + box.height);
  }
  if (right <= left || bottom <= top) return { x: rect.x, y: rect.y, width: 0, height: 0 };
  return { x: left, y: top, width: right - left, height: bottom - top };
}

/**
 * `rect` (CSS pixels of the page) in the window's pixels, whole ones: `scale` window pixels per CSS
 * pixel (the interface size). The size is rounded by itself, so a device width stays exact, and the
 * far edges never pass the pixel they end in.
 */
export function windowRect(rect: Rect, scale: number): Rect {
  // An edge meant to be whole may come out a hair past it.
  const HAIR = 0.01;
  const along = (start: number, size: number) => {
    const from = Math.round(start * scale);
    return { from, length: Math.max(0, Math.min(Math.round(size * scale), Math.ceil((start + size) * scale - HAIR) - from)) };
  };
  const [x, y] = [along(rect.x, rect.width), along(rect.y, rect.height)];
  return { x: x.from, y: y.from, width: x.length, height: y.length };
}

/** The annotations area's height for `wanted`, within the room the pane's body has (`0`: unknown). */
export function annotationsHeightWithin(wanted: number, room: number): number {
  const most = room > 0 ? room - PREVIEW_LAYOUT.minFillViewport - PREVIEW_LAYOUT.splitter : Number.POSITIVE_INFINITY;
  return Math.round(Math.max(PREVIEW_LAYOUT.minAnnotations, Math.min(wanted, most)));
}
