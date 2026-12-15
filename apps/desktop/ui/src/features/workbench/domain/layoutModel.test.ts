import { describe, expect, it } from "vitest";
import {
  afterLayoutApplied,
  afterRestore,
  closedSessionPane,
  closePlan,
  dropSessionPlan,
  dropZoneAt,
  followFocusedPane,
  headerDropSwaps,
  isSerializedLayout,
  keyboardTarget,
  removeDocumentPlan,
  restoreCleanup,
  sessionToShowFor,
  showDocument,
  showSession,
  showTool,
  splitPlan,
  staleSessionPanels,
  swapPlan,
  terminalPaneAfterFocus,
  type GridView,
  type PanelRules,
} from "./layoutModel";
import { SAVED_LAYOUT_V1 } from "./workbench.fixtures";

/**
 * The pane grid's rules without React or dockview (S88.1): grids are written as data — panes in the
 * grid's order, what each shows — and each operation's decision is read back.
 */

/** Panels as the app names them: `empty-pane:*`, documents `doc:*` (`doc:keep*` cannot be replaced), else sessions. */
const rules: PanelRules = {
  roleOf: (panelId) => (panelId.startsWith("empty-pane:") ? "empty" : panelId.startsWith("doc:") ? "document" : "session"),
  isReusable: (panelId) => !panelId.startsWith("doc:keep"),
};

function grid(panels: (string | null)[], focused: number | null = 0, lastTerminalPane: string | null = null): GridView {
  return {
    panes: panels.map((panel, index) => ({ id: `p${String(index + 1)}`, panel })),
    focused: focused === null ? null : `p${String(focused + 1)}`,
    lastTerminalPane,
  };
}

describe("showing a session", () => {
  it("focuses the pane it is in: a session never shows in two panes", () => {
    expect(showSession(grid(["s-a", "s-b"]), rules, "s-b")).toEqual({ do: "focus", pane: "p2" });
  });

  it("puts it in the focused pane, or in the terminal pane focused last while a document is focused", () => {
    expect(showSession(grid(["s-a", "s-b"], 1), rules, "s-c")).toEqual({ do: "replace", pane: "p2" });
    expect(showSession(grid(["s-a", "doc:x", "s-b"], 1, "p3"), rules, "s-c")).toEqual({ do: "replace", pane: "p3" });
    // The last terminal pane is gone: the first pane that is not a document.
    expect(showSession(grid(["doc:x", "s-a"], 0, "gone"), rules, "s-c")).toEqual({ do: "replace", pane: "p2" });
  });

  it("opens a pane on the left when every pane shows a document, or the first pane of an empty grid", () => {
    expect(showSession(grid(["doc:x"]), rules, "s-a")).toEqual({ do: "add", beside: { pane: "p1", direction: "left" } });
    expect(showSession(grid([], null), rules, "s-a")).toEqual({ do: "add", beside: { pane: null, direction: "left" } });
  });
});

describe("showing a document or a tool", () => {
  it("focuses a document already shown only when asked to", () => {
    expect(showDocument(grid(["s-a", "doc:x"]), rules, "doc:x", true)).toEqual({ do: "focus", pane: "p2" });
    expect(showDocument(grid(["s-a", "doc:x"]), rules, "doc:x", false)).toEqual({ do: "none" });
  });

  it("takes a reusable document's place, the focus staying where it was unless asked", () => {
    expect(showDocument(grid(["s-a", "doc:x"]), rules, "doc:y", false)).toEqual({ do: "replace", pane: "p2", refocus: "p1" });
    expect(showDocument(grid(["s-a", "doc:x"]), rules, "doc:y", true)).toEqual({ do: "replace", pane: "p2", refocus: null });
  });

  it("opens beside the focused pane, to the right, when no document can be replaced", () => {
    expect(showDocument(grid(["s-a", "doc:keep"], 0), rules, "doc:y", false)).toEqual({
      do: "add",
      beside: { pane: "p1", direction: "right" },
      inactive: true,
    });
    expect(showDocument(grid([], null), rules, "doc:y", true)).toEqual({
      do: "add",
      beside: { pane: null, direction: "right" },
      inactive: false,
    });
  });

  it("puts a tool in the place of one of its kind, else splits the focused terminal pane its way", () => {
    const sameKind = (panelId: string) => panelId.startsWith("doc:run");
    expect(showTool(grid(["s-a", "doc:run1"]), rules, "doc:run2", { focus: false, direction: "below", reuse: sameKind })).toEqual({
      do: "replace",
      pane: "p2",
      refocus: "p1",
    });
    // A document is focused: the split starts from the first terminal pane.
    expect(showTool(grid(["s-a", "doc:x"], 1), rules, "doc:run2", { focus: true, direction: "below" })).toEqual({
      do: "add",
      beside: { pane: "p1", direction: "below" },
      inactive: false,
    });
  });
});

describe("splitting", () => {
  it("the new pane shows the project's first session not shown yet, beside the focused pane", () => {
    expect(splitPlan(grid(["s-a", "s-b"], 0), "right", ["s-a", "s-b", "s-c"])).toEqual({
      beside: { pane: "p1", direction: "right" },
      session: "s-c",
    });
    expect(splitPlan(grid(["s-a"], 0), "down", ["s-a"])).toEqual({ beside: { pane: "p1", direction: "below" }, session: null });
    expect(splitPlan(grid(["s-a", "s-b"], null), "down", [])).toEqual({ beside: { pane: "p1", direction: "below" }, session: null });
  });
});

describe("moving", () => {
  it("a dragged session splits on an edge, replaces in the middle, and is focused where it already shows", () => {
    expect(dropSessionPlan(grid(["s-a"]), "s-b", "p1", "right")).toEqual({ do: "add", beside: { pane: "p1", direction: "right" } });
    expect(dropSessionPlan(grid(["s-a"]), "s-b", "p1", "top")).toEqual({ do: "add", beside: { pane: "p1", direction: "above" } });
    expect(dropSessionPlan(grid(["s-a"]), "s-b", "p1", "center")).toEqual({ do: "replace", pane: "p1" });
    expect(dropSessionPlan(grid(["s-a", "s-b"]), "s-b", "p1", "center")).toEqual({ do: "focus" });
    expect(dropSessionPlan(grid(["s-a"]), "s-b", "gone", "center")).toBeNull();
  });

  it("a pane header dropped on another pane's middle or header swaps them; on an edge dockview moves it", () => {
    expect(headerDropSwaps("center", "content")).toBe(true);
    expect(headerDropSwaps("left", "tab")).toBe(true);
    expect(headerDropSwaps("right", "header_space")).toBe(true);
    expect(headerDropSwaps("right", "content")).toBe(false);
    expect(swapPlan(grid(["s-a", "s-b"]), "p1", "p2")).toEqual({ from: "p1", to: "p2" });
    expect(swapPlan(grid(["s-a", "s-b"]), "p1", "p1")).toBeNull();
    expect(swapPlan(grid(["s-a", null]), "p1", "p2")).toBeNull();
  });

  it("splits by the edge nearest to the point; the middle replaces", () => {
    const rect = { left: 0, top: 0, width: 100, height: 100 };
    expect(dropZoneAt(rect, 10, 50)).toBe("left");
    expect(dropZoneAt(rect, 95, 50)).toBe("right");
    expect(dropZoneAt(rect, 50, 5)).toBe("top");
    expect(dropZoneAt(rect, 50, 90)).toBe("bottom");
    expect(dropZoneAt(rect, 50, 50)).toBe("center");
    expect(dropZoneAt({ ...rect, width: 0 }, 0, 0)).toBe("center");
  });
});

describe("closing", () => {
  it("a session's pane goes; the focus moves to the pane before it, or stays when another pane closes", () => {
    expect(closePlan(grid(["s-a", "s-b", "s-c"], 1), rules, "p2")).toEqual({ do: "remove", pane: "p2", next: "p1" });
    expect(closePlan(grid(["s-a", "s-b", "s-c"], 0), rules, "p1")).toEqual({ do: "remove", pane: "p1", next: "p2" });
    expect(closePlan(grid(["s-a", "s-b", "s-c"], 2), rules, "p1")).toEqual({ do: "remove", pane: "p1", next: "p3" });
    expect(closePlan(grid(["s-a"], 0), rules, "p1")).toEqual({ do: "remove", pane: "p1", next: null });
  });

  it("a document's pane is closed by its kind", () => {
    expect(closePlan(grid(["s-a", "doc:x"], 1), rules, "p2")).toEqual({ do: "closeDocument", panel: "doc:x" });
    expect(closePlan(grid(["s-a"]), rules, "gone")).toBeNull();
  });

  it("a removed document's pane goes, or the last pane empties; the pane before it takes the focus it had", () => {
    expect(removeDocumentPlan(grid(["s-a", "doc:x"], 1), "doc:x")).toEqual({ pane: "p2", how: "remove", refocus: "p1" });
    expect(removeDocumentPlan(grid(["s-a", "doc:x"], 0), "doc:x")).toEqual({ pane: "p2", how: "remove", refocus: null });
    expect(removeDocumentPlan(grid(["doc:x"], 0), "doc:x")).toEqual({ pane: "p1", how: "empty", refocus: "p1" });
    expect(removeDocumentPlan(grid(["s-a"]), "doc:x")).toBeNull();
  });

  it("a closed session's focused pane shows the session taking over, else it goes", () => {
    const view = grid(["s-a", "s-b"], 1);
    expect(staleSessionPanels(view, rules, new Set(["s-a"]))).toEqual(["s-b"]);
    expect(closedSessionPane(view, "s-b", "s-c")).toEqual({ do: "show", pane: "p2", session: "s-c" });
    // The one taking over shows already, or there is none: the pane goes.
    expect(closedSessionPane(view, "s-b", "s-a")).toEqual({ do: "remove", pane: "p2" });
    expect(closedSessionPane(grid(["s-a", "s-b"], 0), "s-b", "s-c")).toEqual({ do: "remove", pane: "p2" });
    expect(closedSessionPane(grid(["s-b"]), "s-b", null)).toEqual({ do: "removePanel", panel: "s-b" });
  });
});

describe("focus", () => {
  it("the keyboard goes to what the pane shows", () => {
    expect(keyboardTarget(rules, { id: "p1", panel: "s-a" })).toEqual({ to: "session", session: "s-a" });
    expect(keyboardTarget(rules, { id: "p1", panel: "doc:x" })).toEqual({ to: "document", panel: "doc:x" });
    expect(keyboardTarget(rules, { id: "p1", panel: "empty-pane:1" })).toEqual({ to: "nothing" });
    expect(keyboardTarget(rules, undefined)).toEqual({ to: "nothing" });
  });

  it("a pane the user focused activates its session; a document leaves the active one", () => {
    expect(followFocusedPane(rules, { id: "p1", panel: "s-b" }, "s-a")).toEqual({ do: "activate", session: "s-b" });
    expect(followFocusedPane(rules, { id: "p1", panel: "s-a" }, "s-a")).toEqual({ do: "nothing" });
    expect(followFocusedPane(rules, { id: "p1", panel: "empty-pane:1" }, "s-a")).toEqual({ do: "clear" });
    expect(followFocusedPane(rules, { id: "p1", panel: "doc:x" }, "s-a")).toEqual({ do: "nothing" });
  });

  it("remembers the terminal pane focused last, not a document's", () => {
    expect(terminalPaneAfterFocus(rules, { id: "p2", panel: "s-b" }, "p1")).toBe("p2");
    expect(terminalPaneAfterFocus(rules, { id: "p2", panel: "doc:x" }, "p1")).toBe("p1");
    expect(terminalPaneAfterFocus(rules, undefined, "p1")).toBe("p1");
  });

  it("another project's grid shows: its focused pane's session, else its first pane's, else its first session", () => {
    expect(sessionToShowFor(grid(["s-a", "s-b"], 1), rules, "s-x")).toBe("s-b");
    expect(sessionToShowFor(grid(["s-a", "s-b"], null), rules, "s-x")).toBe("s-a");
    expect(sessionToShowFor(grid(["empty-pane:1"], 0), rules, "s-x")).toBe("s-x");
    expect(sessionToShowFor(undefined, rules, null)).toBeNull();
  });
});

describe("restoring", () => {
  const ours = (sessionId: string) => ["s-a", "s-c", "s-d"].includes(sessionId);

  it("reads only what looks like a saved arrangement", () => {
    expect(isSerializedLayout(SAVED_LAYOUT_V1.value)).toBe(true);
    expect(isSerializedLayout({ grid: {} })).toBe(false);
    expect(isSerializedLayout(null)).toBe(false);
    expect(isSerializedLayout("{not json")).toBe(false);
  });

  it("documents go (the last pane empties) and panes of sessions not open here come back empty", () => {
    const view = grid(["s-a", "doc:x", "s-b", "doc:y", "empty-pane:1", "s-c"], 0);
    expect(restoreCleanup(view, rules, ours)).toEqual([
      { do: "remove", pane: "p2" },
      { do: "remove", pane: "p4" },
      { do: "empty", pane: "p3" },
    ]);
    expect(restoreCleanup(grid(["doc:x"]), rules, ours)).toEqual([{ do: "empty", pane: "p1" }]);
    expect(restoreCleanup(grid(["doc:x", "doc:y"]), rules, ours)).toEqual([
      { do: "remove", pane: "p1" },
      { do: "empty", pane: "p2" },
    ]);
  });

  it("a layout saved by the T87 grid restores the same way: its diff goes and a gone session's pane empties", () => {
    // The panes of the saved layout, in the grid's order (what dockview reads from it).
    const saved = SAVED_LAYOUT_V1.value;
    const view: GridView = {
      panes: SAVED_LAYOUT_V1.panes.map(([id, panel]) => ({ id, panel })),
      focused: saved.activeGroup,
      lastTerminalPane: null,
    };
    const roles: PanelRules = {
      roleOf: (panelId) => {
        const component = saved.panels[panelId]?.contentComponent;
        return component === "empty" ? "empty" : component === "session" ? "session" : "document";
      },
      isReusable: () => true,
    };
    const [, , gone, , , diff] = SAVED_LAYOUT_V1.panes;
    expect(restoreCleanup(view, roles, ours)).toEqual([
      { do: "remove", pane: diff[0] },
      { do: "empty", pane: gone[0] },
    ]);
  });

  it("the restored focused pane's session takes the keyboard, else the active session shows", () => {
    expect(afterRestore(grid(["s-a", "s-b"], 1), rules, { shown: true, activeHere: "s-a" })).toEqual({ do: "activate", session: "s-b" });
    expect(afterRestore(grid(["s-a", "empty-pane:1"], 1), rules, { shown: true, activeHere: "s-a" })).toEqual({
      do: "show",
      session: "s-a",
    });
    expect(afterRestore(grid(["s-a", "s-b"], 1), rules, { shown: false, activeHere: "s-a" })).toEqual({ do: "show", session: "s-a" });
    expect(afterRestore(grid(["s-a"], 0), rules, { shown: false, activeHere: null })).toEqual({ do: "nothing" });
  });

  it("an applied layout's focused pane (or first) is remembered when it hosts terminals, and names its session", () => {
    expect(afterLayoutApplied(grid(["s-a", "s-b"], 1), rules)).toEqual({ terminalPane: "p2", session: "s-b" });
    expect(afterLayoutApplied(grid(["s-a", "s-b"], null), rules)).toEqual({ terminalPane: "p1", session: "s-a" });
    expect(afterLayoutApplied(grid(["doc:x"], 0), rules)).toEqual({ terminalPane: null, session: null });
  });
});
