import { describe, expect, it } from "vitest";
import {
  DEFAULT_PANEL_LAYOUT,
  MIN_CENTER_WIDTH,
  MIN_PANEL_WIDTH,
  EDGE_HANDLE_WIDTH,
  draggedPanel,
  edgeHandleRoom,
  effectivePanelWidths,
  maxPanelWidth,
  parsePanelLayout,
  type PanelLayout,
} from "./panelLayout";

const layout = (patch: Partial<PanelLayout> = {}): PanelLayout => ({ ...DEFAULT_PANEL_LAYOUT, ...patch });

describe("panel widths", () => {
  it("uses the stored widths when the window has room for them", () => {
    expect(effectivePanelWidths(layout(), 1700)).toEqual({ left: 256, right: 392 });
  });

  it("caps each side panel at half the window", () => {
    const wide = layout({ left: { width: 1200, collapsed: false }, right: { width: 200, collapsed: true } });
    expect(effectivePanelWidths(wide, 1600).left).toBe(800);
  });

  it("never goes below the minimum width", () => {
    const narrow = layout({ left: { width: 40, collapsed: false } });
    expect(effectivePanelWidths(narrow, 1700).left).toBe(MIN_PANEL_WIDTH);
  });

  it("shrinks both panels when the window is too small to leave the center its room", () => {
    const wide = layout({ left: { width: 500, collapsed: false }, right: { width: 500, collapsed: false } });
    const { left, right } = effectivePanelWidths(wide, 1000);
    expect(left + right + MIN_CENTER_WIDTH).toBeLessThanOrEqual(1000);
    expect(left).toBe(right);
    expect(left).toBeGreaterThanOrEqual(MIN_PANEL_WIDTH);
  });

  it("gives a hidden panel no width at all (S10)", () => {
    const collapsed = layout({ right: { width: 400, collapsed: true } });
    expect(effectivePanelWidths(collapsed, 1700).right).toBe(0);
  });

  it("lets a panel grow up to half the window, minus what the center and the other panel need", () => {
    expect(maxPanelWidth("left", layout(), 1700)).toBe(850);
    expect(maxPanelWidth("left", layout(), 1000)).toBe(1000 - MIN_CENTER_WIDTH - 392);
    expect(maxPanelWidth("right", layout({ left: { width: 256, collapsed: true } }), 1000)).toBe(500);
  });
});

describe("a dragged panel (S10, S11)", () => {
  it("follows the pointer between the minimum and the maximum", () => {
    expect(draggedPanel(300.4, 256, 850)).toEqual({ width: 300, collapsed: false });
    expect(draggedPanel(2000, 256, 850)).toEqual({ width: 850, collapsed: false });
    expect(draggedPanel(MIN_PANEL_WIDTH / 2, 256, 850)).toEqual({ width: MIN_PANEL_WIDTH, collapsed: false });
  });

  it("hides below half the minimum, keeping the width it had before the drag", () => {
    expect(draggedPanel(MIN_PANEL_WIDTH / 2 - 1, 256, 850)).toEqual({ width: 256, collapsed: true });
    expect(draggedPanel(-40, 256, 850)).toEqual({ width: 256, collapsed: true });
  });
});

describe("the strips the edge handles take", () => {
  it("are only at the edges whose panel is hidden, and nowhere while a pane is maximized", () => {
    const right = layout({ right: { width: 392, collapsed: true } });
    expect(edgeHandleRoom(layout(), false)).toEqual({ left: 0, right: 0 });
    expect(edgeHandleRoom(right, false)).toEqual({ left: 0, right: EDGE_HANDLE_WIDTH });
    expect(edgeHandleRoom(right, true)).toEqual({ left: 0, right: 0 });
  });
});

describe("stored panel layout", () => {
  it("reads what was saved", () => {
    const saved = { left: { width: 300, collapsed: true }, right: { width: 280, collapsed: false }, sidebarSplit: 0.6 };
    expect(parsePanelLayout(saved)).toEqual(saved);
  });

  it("falls back to the defaults for anything missing or malformed", () => {
    expect(parsePanelLayout(null)).toEqual(DEFAULT_PANEL_LAYOUT);
    expect(parsePanelLayout({ left: { width: "x" }, sidebarSplit: 7 })).toEqual(DEFAULT_PANEL_LAYOUT);
    expect(parsePanelLayout({ right: { width: 260, collapsed: "no" } }).right).toEqual({
      width: 260,
      collapsed: false,
    });
  });
});
