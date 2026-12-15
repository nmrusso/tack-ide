import { describe, expect, it } from "vitest";
import {
  DEFAULT_PANEL_LAYOUT,
  MIN_CENTER_WIDTH,
  MIN_PANEL_WIDTH,
  RAIL_WIDTH,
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

  it("gives a collapsed panel the rail's width", () => {
    const collapsed = layout({ right: { width: 400, collapsed: true } });
    expect(effectivePanelWidths(collapsed, 1700).right).toBe(RAIL_WIDTH);
  });

  it("lets a panel grow up to half the window, minus what the center and the other panel need", () => {
    expect(maxPanelWidth("left", layout(), 1700)).toBe(850);
    expect(maxPanelWidth("left", layout(), 1000)).toBe(1000 - MIN_CENTER_WIDTH - 392);
    expect(maxPanelWidth("right", layout({ left: { width: 256, collapsed: true } }), 1000)).toBe(500);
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
