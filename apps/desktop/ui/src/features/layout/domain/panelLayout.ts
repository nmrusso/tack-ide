/**
 * Sizes of the window's side panels (TECHNICAL.md §5, Layout): the left sidebar (files over sessions)
 * and the right panel (Changes | PRs | Subagents | Artifacts | Skills). The stored widths are what the user
 * chose; what shows is clamped to the window (`effectivePanelWidths`), so a smaller window narrows the
 * panels and a bigger one gives the chosen widths back.
 */

export type PanelSide = "left" | "right";

export interface SidePanelLayout {
  /** Width the user chose, in CSS pixels. */
  width: number;
  /** Hidden behind a thin rail. */
  collapsed: boolean;
}

export interface PanelLayout {
  left: SidePanelLayout;
  right: SidePanelLayout;
  /** Share of the left sidebar's height the files section takes (the sessions list gets the rest). */
  sidebarSplit: number;
}

/** What the widths depend on. */
export type SidePanels = Pick<PanelLayout, PanelSide>;

// The right panel fits its five tab names (English and Spanish) by default.
export const DEFAULT_PANEL_WIDTH: Readonly<Record<PanelSide, number>> = { left: 256, right: 392 };
export const MIN_PANEL_WIDTH = 180;
/** A side panel never takes more than this share of the window. */
const MAX_PANEL_SHARE = 0.5;
/** Room the pane grid keeps in the center, whatever the panels ask for. */
export const MIN_CENTER_WIDTH = 320;
/** Width of a collapsed panel's rail. */
export const RAIL_WIDTH = 28;

export const DEFAULT_SIDEBAR_SPLIT = 0.4;
/** Smallest share either section of the left sidebar can get. */
const MIN_SIDEBAR_SPLIT = 0.1;

export const DEFAULT_PANEL_LAYOUT: PanelLayout = {
  left: { width: DEFAULT_PANEL_WIDTH.left, collapsed: false },
  right: { width: DEFAULT_PANEL_WIDTH.right, collapsed: false },
  sidebarSplit: DEFAULT_SIDEBAR_SPLIT,
};

const other = (side: PanelSide): PanelSide => (side === "left" ? "right" : "left");

const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), Math.max(min, max));

export const clampSidebarSplit = (ratio: number) => clamp(ratio, MIN_SIDEBAR_SPLIT, 1 - MIN_SIDEBAR_SPLIT);

/** Width each side takes in a window `windowWidth` wide (a collapsed one, its rail). */
export function effectivePanelWidths(layout: SidePanels, windowWidth: number): Record<PanelSide, number> {
  const half = Math.floor(windowWidth * MAX_PANEL_SHARE);
  const wanted = (side: PanelSide) =>
    layout[side].collapsed ? RAIL_WIDTH : clamp(layout[side].width, MIN_PANEL_WIDTH, half);
  const widths = { left: wanted("left"), right: wanted("right") };
  const overflow = widths.left + widths.right + MIN_CENTER_WIDTH - windowWidth;
  if (overflow <= 0) return widths;

  // Too small for both and the center: each open panel gives up width in proportion to what it has
  // above the minimum.
  const spare = (side: PanelSide) => (layout[side].collapsed ? 0 : widths[side] - MIN_PANEL_WIDTH);
  const totalSpare = spare("left") + spare("right");
  if (totalSpare <= 0) return widths;
  const cut = Math.min(overflow, totalSpare);
  return {
    left: Math.round(widths.left - (cut * spare("left")) / totalSpare),
    right: Math.round(widths.right - (cut * spare("right")) / totalSpare),
  };
}

/** The widest `side` can be dragged to: half the window, leaving the center and the other side their room. */
export function maxPanelWidth(side: PanelSide, layout: SidePanels, windowWidth: number): number {
  const otherWidth = effectivePanelWidths(layout, windowWidth)[other(side)];
  const room = windowWidth - MIN_CENTER_WIDTH - otherWidth;
  return Math.max(MIN_PANEL_WIDTH, Math.min(Math.floor(windowWidth * MAX_PANEL_SHARE), room));
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null;

function parseSide(value: unknown, side: PanelSide): SidePanelLayout {
  const fallback = DEFAULT_PANEL_LAYOUT[side];
  if (!isRecord(value)) return fallback;
  const { width, collapsed } = value;
  return {
    width: typeof width === "number" && Number.isFinite(width) && width > 0 ? width : fallback.width,
    collapsed: typeof collapsed === "boolean" ? collapsed : fallback.collapsed,
  };
}

/** A stored layout, with the defaults for anything missing or malformed. */
export function parsePanelLayout(value: unknown): PanelLayout {
  if (!isRecord(value)) return DEFAULT_PANEL_LAYOUT;
  const { sidebarSplit } = value;
  const validSplit =
    typeof sidebarSplit === "number" && sidebarSplit >= MIN_SIDEBAR_SPLIT && sidebarSplit <= 1 - MIN_SIDEBAR_SPLIT;
  return {
    left: parseSide(value.left, "left"),
    right: parseSide(value.right, "right"),
    sidebarSplit: validSplit ? sidebarSplit : DEFAULT_SIDEBAR_SPLIT,
  };
}
