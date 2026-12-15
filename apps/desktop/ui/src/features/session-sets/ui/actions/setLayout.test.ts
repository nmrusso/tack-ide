import { describe, expect, it } from "vitest";
import { parseSetLayout, placeBeside, remapSetLayout, singlePaneLayout } from "./setLayout";

/** Two panes side by side (old-a | old-b), a third pane empty; old-b's pane focused. */
const saved = {
  grid: {
    root: {
      type: "branch",
      data: [
        { type: "leaf", data: { views: ["old-a"], activeView: "old-a", id: "pane-1" }, size: 400 },
        {
          type: "branch",
          data: [
            { type: "leaf", data: { views: ["old-b"], activeView: "old-b", id: "pane-2" }, size: 300 },
            { type: "leaf", data: { views: ["empty-pane:1"], activeView: "empty-pane:1", id: "pane-3" }, size: 300 },
          ],
          size: 400,
        },
      ],
      size: 600,
    },
    width: 800,
    height: 600,
    orientation: "HORIZONTAL",
  },
  panels: {
    "old-a": { id: "old-a", contentComponent: "session" },
    "old-b": { id: "old-b", contentComponent: "session" },
    "empty-pane:1": { id: "empty-pane:1", contentComponent: "empty" },
  },
  activeGroup: "pane-2",
};

describe("remapSetLayout", () => {
  it("renames each session's pane to the session that holds its entry now, keeping the arrangement", () => {
    const layout = remapSetLayout(JSON.stringify(saved), new Map([["old-a", "new-a"], ["old-b", "new-b"]]));

    expect(layout).toEqual({
      ...saved,
      grid: {
        ...saved.grid,
        root: {
          ...saved.grid.root,
          data: [
            { type: "leaf", data: { views: ["new-a"], activeView: "new-a", id: "pane-1" }, size: 400 },
            {
              type: "branch",
              data: [
                { type: "leaf", data: { views: ["new-b"], activeView: "new-b", id: "pane-2" }, size: 300 },
                { type: "leaf", data: { views: ["empty-pane:1"], activeView: "empty-pane:1", id: "pane-3" }, size: 300 },
              ],
              size: 400,
            },
          ],
        },
      },
      panels: {
        "new-a": { id: "new-a", contentComponent: "session" },
        "new-b": { id: "new-b", contentComponent: "session" },
        "empty-pane:1": { id: "empty-pane:1", contentComponent: "empty" },
      },
    });
  });

  it("leaves the pane of an entry that did not come back under its old id (the grid empties it)", () => {
    const layout = remapSetLayout(JSON.stringify(saved), new Map([["old-a", "new-a"]]));

    expect(Object.keys(layout?.panels as object)).toEqual(["new-a", "old-b", "empty-pane:1"]);
  });

  it("has nothing to arrange when the text is not a saved grid", () => {
    expect(remapSetLayout("null", new Map())).toBeNull();
    expect(remapSetLayout("{not json", new Map())).toBeNull();
    expect(parseSetLayout(JSON.stringify({ grid: {} }))).toBeNull();
  });
});

/** A grid of `orientation` whose root holds these leaves (pane id = `pane-<panel>`). */
function grid(orientation: "HORIZONTAL" | "VERTICAL", panels: string[], activeGroup?: string) {
  return {
    grid: {
      root: {
        type: "branch",
        data: panels.map((id) => ({ type: "leaf", data: { views: [id], activeView: id, id: `pane-${id}` }, size: 300 })),
        size: 600,
      },
      width: 900,
      height: 600,
      orientation,
    },
    panels: Object.fromEntries(panels.map((id) => [id, { id, contentComponent: id.startsWith("empty-pane:") ? "empty" : "session" }])),
    ...(activeGroup ? { activeGroup } : {}),
  };
}

interface Node {
  type: string;
  data: unknown;
  size: number;
}
const rootOf = (layout: Record<string, unknown>) => (layout.grid as { root: Node }).root;
const leafPanels = (node: Node): string[] =>
  node.type === "leaf" ? ((node.data as { views: string[] }).views) : (node.data as Node[]).flatMap(leafPanels);

describe("placeBeside", () => {
  let ids = 0;
  const newPaneId = () => `fresh-${String((ids += 1))}`;

  it("keeps the current panes and puts the added arrangement to their right, its focus focused", () => {
    ids = 0;
    const merged = placeBeside(grid("HORIZONTAL", ["s-a", "s-b"], "pane-s-a"), grid("HORIZONTAL", ["n-1", "n-2"], "pane-n-2"), newPaneId);

    const root = rootOf(merged);
    expect(leafPanels(root)).toEqual(["s-a", "s-b", "n-1", "n-2"]);
    expect((merged.grid as { orientation: string }).orientation).toBe("HORIZONTAL");
    expect(Object.keys(merged.panels as object)).toEqual(["s-a", "s-b", "n-1", "n-2"]);
    // Half the width each side.
    expect((root.data as Node[]).map((child) => child.size)).toEqual([225, 225, 225, 225]);
    expect(merged.activeGroup).toBe("fresh-2");
  });

  it("nests a stacked arrangement as one column", () => {
    ids = 0;
    const merged = placeBeside(grid("HORIZONTAL", ["s-a"]), grid("VERTICAL", ["n-1", "n-2"], "pane-n-1"), newPaneId);

    const children = rootOf(merged).data as Node[];
    expect(children.map((child) => child.type)).toEqual(["leaf", "branch"]);
    const [, column] = children;
    if (!column) throw new Error("no second column");
    expect(leafPanels(column)).toEqual(["n-1", "n-2"]);
    expect(merged.activeGroup).toBe("fresh-1");
  });

  it("gives the added panes new pane ids, and empties a pane whose session the current grid shows already", () => {
    ids = 0;
    let empties = 0;
    const newEmptyId = () => `empty-pane:new-${String((empties += 1))}`;
    const merged = placeBeside(grid("HORIZONTAL", ["s-a"]), grid("HORIZONTAL", ["s-a", "n-1", "empty-pane:x"]), newPaneId, newEmptyId);

    const groups = (rootOf(merged).data as Node[]).map((leaf) => (leaf.data as { id: string }).id);
    expect(groups).toEqual(["pane-s-a", "fresh-1", "fresh-2", "fresh-3"]);
    expect(leafPanels(rootOf(merged)).filter((id) => id === "s-a")).toHaveLength(1);
    expect(Object.keys(merged.panels as object).filter((id) => id.startsWith("empty-pane:new"))).toHaveLength(2);
  });
});

describe("singlePaneLayout", () => {
  it("shows one session in one pane, focused", () => {
    const layout = singlePaneLayout("n-1", () => "pane-x");

    expect(leafPanels(rootOf(layout))).toEqual(["n-1"]);
    expect(layout.activeGroup).toBe("pane-x");
    expect(parseSetLayout(JSON.stringify(layout))).not.toBeNull();
  });
});
