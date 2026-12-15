import { describe, expect, it } from "vitest";
import {
  defaultDock,
  equalizeGroups,
  moveTab,
  moveTabToNeighbour,
  normalizeDock,
  parseDock,
  resizeGroups,
  selectTab,
  serializeDock,
  stepTab,
  type DockLayout,
} from "./rightDock";

/** The tabs the composition registers, in their default order. */
const TABS = ["changes", "subagents", "artifacts", "skills"];

const tabsOf = (layout: DockLayout) => layout.groups.map((group) => group.tabs);

function split(): DockLayout {
  const base = defaultDock(TABS);
  const id = base.groups[0]?.id ?? "";
  const once = moveTab(base, "artifacts", { kind: "split", groupId: id, where: "below" });
  const bottom = once.groups[1]?.id ?? "";
  return moveTab(once, "skills", { kind: "tabs", groupId: bottom, index: 1 });
}

describe("right panel dock", () => {
  it("starts with one group holding the four tabs, on Changes", () => {
    const layout = defaultDock(TABS);
    expect(tabsOf(layout)).toEqual([["changes", "subagents", "artifacts", "skills"]]);
    expect(layout.groups[0]?.active).toBe("changes");
  });

  it("reorders a tab inside its group", () => {
    const layout = defaultDock(TABS);
    const id = layout.groups[0]?.id ?? "";
    const moved = moveTab(layout, "skills", { kind: "tabs", groupId: id, index: 0 });
    expect(tabsOf(moved)).toEqual([["skills", "changes", "subagents", "artifacts"]]);
    expect(moved.groups[0]?.active).toBe("skills");
    // Dropped right after itself: nothing moves.
    expect(tabsOf(moveTab(layout, "changes", { kind: "tabs", groupId: id, index: 1 }))).toEqual(tabsOf(layout));
  });

  it("splits a tab off into a new group below (or above), sharing the height", () => {
    const layout = split();
    expect(tabsOf(layout)).toEqual([
      ["changes", "subagents"],
      ["artifacts", "skills"],
    ]);
    expect(layout.groups.map((group) => group.active)).toEqual(["changes", "skills"]);
    expect(layout.groups.map((group) => group.size)).toEqual([0.5, 0.5]);

    const top = layout.groups[0]?.id ?? "";
    const above = moveTab(layout, "subagents", { kind: "split", groupId: top, where: "above" });
    expect(tabsOf(above)).toEqual([["subagents"], ["changes"], ["artifacts", "skills"]]);
  });

  it("removes a group left empty and moves tabs back", () => {
    const layout = split();
    const backUp = moveTabToNeighbour(moveTabToNeighbour(layout, "artifacts", -1), "skills", -1);
    expect(tabsOf(backUp)).toEqual([["changes", "subagents", "artifacts", "skills"]]);
    expect(backUp.groups).toHaveLength(1);
    // A group with a single tab cannot split off itself.
    const lone = moveTab(backUp, "changes", { kind: "split", groupId: backUp.groups[0]?.id ?? "", where: "below" });
    expect(tabsOf(lone)).toEqual([["subagents", "artifacts", "skills"], ["changes"]]);
    expect(moveTab(lone, "changes", { kind: "split", groupId: lone.groups[1]?.id ?? "", where: "above" })).toBe(lone);
  });

  it("shows the neighbour of a moved tab that was showing", () => {
    const layout = selectTab(defaultDock(TABS), "artifacts");
    const id = layout.groups[0]?.id ?? "";
    const moved = moveTab(layout, "artifacts", { kind: "split", groupId: id, where: "below" });
    expect(moved.groups[0]?.active).toBe("subagents");
  });

  it("steps a tab left and right along its group", () => {
    const layout = stepTab(defaultDock(TABS), "subagents", 1);
    expect(tabsOf(layout)).toEqual([["changes", "artifacts", "subagents", "skills"]]);
    expect(tabsOf(stepTab(layout, "subagents", -1))).toEqual([["changes", "subagents", "artifacts", "skills"]]);
    expect(stepTab(layout, "changes", -1)).toBe(layout);
  });

  it("resizes the border between groups, keeping a minimum, and equalizes", () => {
    const layout = split();
    const resized = resizeGroups(layout, 0, 0.2);
    expect(resized.groups.map((group) => group.size)).toEqual([0.7, 0.3]);
    const clamped = resizeGroups(layout, 0, 0.9);
    expect(clamped.groups[1]?.size).toBeCloseTo(0.12);
    expect(equalizeGroups(resized).groups.map((group) => group.size)).toEqual([1, 1]);
  });

  it("reads back what it saved, and repairs a broken entry", () => {
    const layout = split();
    expect(tabsOf(parseDock(JSON.parse(JSON.stringify(serializeDock(layout))), TABS))).toEqual(tabsOf(layout));
    expect(tabsOf(parseDock(null, TABS))).toEqual(tabsOf(defaultDock(TABS)));
    const broken = parseDock({ groups: [{ tabs: ["skills", "skills", "nope"], active: "changes", size: -3 }, { tabs: [] }] }, TABS);
    expect(tabsOf(broken)).toEqual([["skills", "changes", "subagents", "artifacts"]]);
    expect(broken.groups[0]?.active).toBe("skills");
    expect(broken.groups[0]?.size).toBe(1);
    expect(normalizeDock({ groups: [] }, TABS).groups).toHaveLength(1);
  });

  it("keeps only the registered tabs, adding the ones a saved layout lacks", () => {
    const saved = { groups: [{ tabs: ["skills", "retired"], active: "retired", size: 1 }] };
    const layout = parseDock(saved, ["changes", "skills"]);
    expect(tabsOf(layout)).toEqual([["skills", "changes"]]);
    expect(layout.groups[0]?.active).toBe("skills");
    expect(normalizeDock(layout, ["skills", "runs"]).groups.map((group) => group.tabs)).toEqual([["skills", "runs"]]);
    // A dock split before a tab existed keeps its groups, order, sizes and shown tabs; the new tab comes last.
    const before = { groups: [{ tabs: ["skills", "changes"], active: "skills", size: 2 }, { tabs: ["subagents", "artifacts"], active: "artifacts", size: 1 }] };
    const after = parseDock(before, ["changes", "pulls", "subagents", "artifacts", "skills"]);
    expect(after.groups.map(({ tabs, active, size }) => ({ tabs, active, size }))).toEqual([
      { tabs: ["skills", "changes"], active: "skills", size: 2 },
      { tabs: ["subagents", "artifacts", "pulls"], active: "artifacts", size: 1 },
    ]);
    // No tab registered yet: an empty dock.
    expect(defaultDock([]).groups).toEqual([]);
  });
});
