import { afterEach, describe, expect, it, vi } from "vitest";
import {
  applyPaneLayout,
  dropSessionInPane,
  isPaneShown,
  openPane,
  paneAtPoint,
  paneLayoutJson,
  removePane,
  renamePane,
  setPaneHost,
  setPaneMinimumSize,
  setSavedPaneLayouts,
  shownPanels,
  type PaneHost,
} from "./paneHost";
import { focusPaneContent, onPaneGridResize, paneGridBounds, paneGridResized, setPaneFocus, setPaneGridMeasure } from "./paneHandles";
import { paneKindNamed, paneKindOf, paneKinds, registerPaneKind, type PaneKind } from "./paneKinds";

/** A kind owning `<prefix>:<id>` panels, with nothing to show (the grid is not rendered here). */
function kind(name: string, overrides: Partial<PaneKind> = {}): PaneKind {
  return {
    name,
    owns: (panelId) => panelId.startsWith(`${name}:`),
    placement: { as: "document" },
    Pane: () => null,
    Header: () => null,
    ...overrides,
  };
}

function fakeHost(): PaneHost {
  return {
    open: vi.fn(),
    remove: vi.fn(),
    rename: vi.fn(),
    isShown: vi.fn(() => true),
    panelIds: vi.fn(() => ["a:1"]),
    layoutJson: vi.fn(() => '{"grid":{}}'),
    applyLayout: vi.fn(() => "s-1"),
    paneAt: vi.fn(() => null),
    dropSession: vi.fn(() => true),
    contents: vi.fn(() => []),
    minimumSize: vi.fn(() => null),
    keepMinimumSize: vi.fn(),
  };
}

const stops: (() => void)[] = [];
afterEach(() => {
  for (const stop of stops.splice(0)) stop();
});

describe("pane kinds", () => {
  it("are found by name and by the panels they own, and leave when unregistered", () => {
    const runs = kind("run");
    const stop = registerPaneKind(runs);

    expect(paneKindNamed("run")).toBe(runs);
    expect(paneKindOf("run:r-1")).toBe(runs);
    expect(paneKindOf("s-1")).toBeUndefined();
    expect(paneKinds()).toContain(runs);

    stop();
    expect(paneKindNamed("run")).toBeUndefined();
    expect(paneKindOf("run:r-1")).toBeUndefined();
  });

  it("registering a kind again replaces it; the replaced registration's release does not remove the new one", () => {
    const first = kind("diff");
    const second = kind("diff", { reusable: () => true });
    const stopFirst = registerPaneKind(first);
    stops.push(registerPaneKind(second));

    stopFirst();
    expect(paneKindNamed("diff")).toBe(second);
    expect(paneKinds().filter((k) => k.name === "diff")).toHaveLength(1);
  });
});

describe("pane ports", () => {
  it("do nothing and answer 'nothing shown' while no grid is up", () => {
    openPane("run:r-1", { projectId: "p-1", focus: true });
    removePane("run:r-1");
    renamePane("file:/a", "file:/b", { path: "/b" });

    expect(isPaneShown("run:r-1", "p-1")).toBe(false);
    expect(shownPanels()).toEqual([]);
    expect(paneLayoutJson("p-1")).toBe("null");
    expect(applyPaneLayout("p-1", {})).toBeNull();
    expect(paneAtPoint(1, 2)).toBeNull();
    expect(dropSessionInPane("s-1", "pane-1", "center")).toBe(false);
    setPaneMinimumSize("p-1", "preview:context", { width: 300, height: 200 });
  });

  it("reach the grid the workbench registered, until it goes", () => {
    const host = fakeHost();
    const stop = setPaneHost(host);

    openPane("run:r-1", { projectId: "p-1", params: { runId: "r-1" }, focus: false });
    expect(host.open).toHaveBeenCalledWith("run:r-1", { projectId: "p-1", params: { runId: "r-1" }, focus: false });
    removePane("run:r-1");
    expect(host.remove).toHaveBeenCalledWith("run:r-1");
    renamePane("file:/a", "file:/b", { path: "/b" });
    expect(host.rename).toHaveBeenCalledWith("file:/a", "file:/b", { path: "/b" });
    expect(isPaneShown("preview:context", "p-1")).toBe(true);
    expect(host.isShown).toHaveBeenCalledWith("preview:context", "p-1");
    expect(shownPanels()).toEqual(["a:1"]);
    expect(paneLayoutJson("p-1")).toBe('{"grid":{}}');
    expect(applyPaneLayout("p-1", { grid: {} })).toBe("s-1");
    expect(dropSessionInPane("s-1", "pane-1", "left")).toBe(true);
    expect(host.dropSession).toHaveBeenCalledWith("s-1", "pane-1", "left");
    setPaneMinimumSize("p-1", "preview:context", { width: 300, height: 200 });
    expect(host.keepMinimumSize).toHaveBeenCalledWith("p-1", "preview:context", { width: 300, height: 200 });

    stop();
    expect(isPaneShown("preview:context", "p-1")).toBe(false);
  });

  it("with no grid up, read and write the arrangements saved for the projects; a grid up answers itself", () => {
    const saved = { layoutJson: vi.fn(() => '{"saved":true}'), applyLayout: vi.fn(() => null) };
    const stopSaved = setSavedPaneLayouts(saved);
    stops.push(stopSaved);

    expect(paneLayoutJson("p-1")).toBe('{"saved":true}');
    expect(saved.layoutJson).toHaveBeenCalledWith("p-1");
    expect(applyPaneLayout("p-1", { grid: {} })).toBeNull();
    expect(saved.applyLayout).toHaveBeenCalledWith("p-1", { grid: {} });

    const host = fakeHost();
    stops.push(setPaneHost(host));
    expect(paneLayoutJson("p-1")).toBe('{"grid":{}}');
    expect(applyPaneLayout("p-1", { grid: {} })).toBe("s-1");
    expect(saved.applyLayout).toHaveBeenCalledTimes(1);

    stops.pop()?.();
    stopSaved();
    expect(paneLayoutJson("p-1")).toBe("null");
  });

  it("a host replaced meanwhile stays when the previous one stops", () => {
    const stopFirst = setPaneHost(fakeHost());
    const second = fakeHost();
    stops.push(setPaneHost(second));

    stopFirst();
    openPane("diff:changes");
    expect(second.open).toHaveBeenCalledWith("diff:changes", {});
  });
});

describe("pane handles", () => {
  it("a pane's content takes the keyboard as it said, named by its panel api; not once it forgets it", () => {
    const pane = {};
    const other = {};
    const focus = vi.fn();
    const forget = setPaneFocus(pane, focus);

    expect(focusPaneContent(pane)).toBe(true);
    expect(focus).toHaveBeenCalledTimes(1);
    expect(focusPaneContent(other)).toBe(false);

    // A newer registration for the same pane stays when the older one is forgotten.
    const newer = vi.fn();
    stops.push(setPaneFocus(pane, newer));
    forget();
    focusPaneContent(pane);
    expect(newer).toHaveBeenCalledTimes(1);
    expect(focus).toHaveBeenCalledTimes(1);
  });

  it("a project's grid box is read while the workbench measures it, and its changes are followed", () => {
    const followed = vi.fn();
    stops.push(onPaneGridResize("p-1", followed));
    expect(paneGridBounds("p-1")).toBeNull();

    const stop = setPaneGridMeasure("p-1", () => ({ left: 10, top: 20, width: 800, height: 600 }));
    expect(followed).toHaveBeenCalledTimes(1);
    expect(paneGridBounds("p-1")).toEqual({ left: 10, top: 20, width: 800, height: 600 });
    expect(paneGridBounds("p-2")).toBeNull();

    paneGridResized("p-1");
    paneGridResized("p-2");
    expect(followed).toHaveBeenCalledTimes(2);

    stop();
    expect(paneGridBounds("p-1")).toBeNull();
  });
});
