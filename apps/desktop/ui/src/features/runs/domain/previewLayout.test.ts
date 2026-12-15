import { describe, expect, it } from "vitest";
import { annotationsHeightWithin, clampRect, PREVIEW_LAYOUT, previewMinimumSize } from "./previewLayout";

const { chrome, toolbar, minViewport, splitter } = PREVIEW_LAYOUT;
const roomy = { width: 2000, height: 1200 };

describe("the preview pane's minimum size", () => {
  it("is dockview's default while the page fills the pane", () => {
    expect(previewMinimumSize(null, null, roomy)).toEqual({ width: 100, height: 100 });
  });

  it("a device width: the device plus the pane's chrome, and the toolbar plus a usable viewport", () => {
    expect(previewMinimumSize(375, null, roomy)).toEqual({ width: 375 + chrome, height: toolbar + minViewport });
  });

  it("open annotations add their height (and the splitter) below the page; the width stays the device's", () => {
    expect(previewMinimumSize(375, 200, roomy)).toEqual({ width: 375 + chrome, height: toolbar + minViewport + 200 + splitter });
    expect(previewMinimumSize(null, 200, roomy).height).toBe(toolbar + PREVIEW_LAYOUT.minFillViewport + 200 + splitter);
  });

  it("never asks for more than the grid can give while leaving room for a neighbour", () => {
    expect(previewMinimumSize(1280, 200, { width: 900, height: 500 })).toEqual({
      width: 900 - PREVIEW_LAYOUT.neighbour,
      height: 500 - PREVIEW_LAYOUT.neighbour,
    });
    expect(previewMinimumSize(1280, null, { width: 150, height: 150 })).toEqual({ width: 100, height: 100 });
  });
});

describe("the native view's bounds", () => {
  it("stay inside every box that contains them (the pane's page area, the grid)", () => {
    const slot = { x: 500, y: 60, width: 375, height: 600 };
    expect(clampRect(slot, [{ x: 550, y: 40, width: 700, height: 500 }])).toEqual({ x: 550, y: 60, width: 325, height: 480 });
    expect(clampRect(slot, [])).toEqual(slot);
    expect(clampRect(slot, [{ x: 0, y: 0, width: 100, height: 100 }])).toEqual({ x: 500, y: 60, width: 0, height: 0 });
  });

  it("the annotations area keeps between its minimum and what leaves the page its viewport", () => {
    expect(annotationsHeightWithin(50, 800)).toBe(PREVIEW_LAYOUT.minAnnotations);
    expect(annotationsHeightWithin(700, 800)).toBe(800 - PREVIEW_LAYOUT.minFillViewport - splitter);
    expect(annotationsHeightWithin(250, 800)).toBe(250);
    // No room measured yet: only the minimum applies.
    expect(annotationsHeightWithin(250, 0)).toBe(250);
  });
});
