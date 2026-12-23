import { afterEach, describe, expect, it } from "vitest";
import { DEFAULT_VISIBILITY, loadVisibility, saveVisibility } from "./visibilityStorage";

afterEach(() => {
  localStorage.clear();
});

describe("visibilityStorage", () => {
  it("reads back what it saved, and the defaults for a project it never saw", () => {
    saveVisibility("p1", { showHidden: false, showIgnored: true, onlyChanges: true });
    expect(loadVisibility("p1")).toEqual({ showHidden: false, showIgnored: true, onlyChanges: true });
    expect(loadVisibility("p2")).toEqual(DEFAULT_VISIBILITY);
  });

  it("keeps what an older, unversioned entry saved", () => {
    localStorage.setItem("tack-ide.treeVisibility.p1", JSON.stringify({ showHidden: false, showIgnored: false }));
    expect(loadVisibility("p1")).toEqual({ showHidden: false, showIgnored: false, onlyChanges: false });
  });

  it("falls back to the defaults field by field", () => {
    localStorage.setItem("tack-ide.treeVisibility.p1", JSON.stringify({ showHidden: "no" }));
    expect(loadVisibility("p1")).toEqual(DEFAULT_VISIBILITY);
  });
});
