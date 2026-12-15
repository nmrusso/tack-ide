/// <reference types="node" />
import { readFileSync } from "node:fs";
import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { BrandMark } from "./brand-mark";

/** The shapes of an SVG, in order: what each draws and its color. */
function shapes(svg: Element) {
  return [...svg.querySelectorAll("rect, path")].map((shape) =>
    ["d", "width", "height", "rx", "fill"].map((name) => shape.getAttribute(name)),
  );
}

describe("BrandMark", () => {
  it("draws the logo the app's icons are rendered from", () => {
    const source = readFileSync("../src-tauri/icons/tack-ide.svg", "utf8");
    const logo = new DOMParser().parseFromString(source, "image/svg+xml").documentElement;

    const mark = render(<BrandMark />).container.querySelector("svg");

    expect(mark).toHaveAttribute("viewBox", logo.getAttribute("viewBox"));
    expect(shapes(mark as Element)).toEqual(shapes(logo));
  });

  it("is decorative, and sized by its class", () => {
    const mark = render(<BrandMark className="size-8" />).container.querySelector("svg");

    expect(mark).toHaveAttribute("aria-hidden", "true");
    expect(mark).toHaveClass("size-8");
  });
});
