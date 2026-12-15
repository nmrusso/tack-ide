import { afterEach, describe, expect, it } from "vitest";
import { loadLayout, saveLayout } from "./layoutStorage";

afterEach(() => {
  localStorage.clear();
});

describe("layoutStorage", () => {
  it("keeps one layout per project root", () => {
    saveLayout("/work/alpha", { grid: "a" });
    saveLayout("/work/beta", { grid: "b" });
    expect(loadLayout("/work/alpha")).toEqual({ grid: "a" });
    expect(loadLayout("/work/beta")).toEqual({ grid: "b" });
    expect(loadLayout("/work/gamma")).toBeNull();
  });

  it("restores a layout saved in the older shape", () => {
    localStorage.setItem("tack-ide.paneLayout./work/alpha", JSON.stringify({ version: 1, layout: { grid: "a" } }));
    expect(loadLayout("/work/alpha")).toEqual({ grid: "a" });
  });
});
