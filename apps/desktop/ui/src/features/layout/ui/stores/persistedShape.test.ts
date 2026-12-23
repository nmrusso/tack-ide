/**
 * S81.1: the layout stores read what earlier builds saved (same keys, same shapes) and write it back
 * unchanged, so moving them into the `layout` feature forgets nobody's panels, dock or appearance.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const PANEL_KEY = "tack-ide.panelLayout";
const APPEARANCE_KEY = "tack-ide.appearance";
const DOCK_KEY = "tack-ide.rightPanelDock./repo";

const savedPanels = {
  left: { width: 300, collapsed: true },
  right: { width: 420, collapsed: false },
  sidebarSplit: 0.3,
};
const savedDock = {
  groups: [
    { tabs: ["skills", "changes"], active: "skills", size: 2 },
    { tabs: ["subagents", "artifacts"], active: "artifacts", size: 1 },
  ],
};

const stored = (key: string): unknown => JSON.parse(localStorage.getItem(key) ?? "null");

/** The layout modules as a fresh app start loads them (stores read the storage when created). */
async function freshLayout() {
  vi.resetModules();
  const [panels, appearance, dock] = await Promise.all([
    import("./panelLayoutStore"),
    import("./appearanceStore"),
    import("./rightPanelStore"),
  ]);
  return { panels, appearance, dock };
}

beforeEach(() => {
  localStorage.clear();
});

afterEach(() => {
  localStorage.clear();
});

describe("layout stores keep their persisted shape", () => {
  it("restores the side panels saved in the current shape and saves them back in it", async () => {
    localStorage.setItem(PANEL_KEY, JSON.stringify({ version: 1, value: savedPanels }));
    const { panels } = await freshLayout();

    const { left, right, sidebarSplit } = panels.usePanelLayoutStore.getState();
    expect({ left, right, sidebarSplit }).toEqual(savedPanels);
    expect(panels.PANEL_LAYOUT_STORAGE_KEY).toBe(PANEL_KEY);

    panels.usePanelLayoutStore.getState().setWidth("left", 310);
    expect(stored(PANEL_KEY)).toEqual({ version: 1, value: { ...savedPanels, left: { width: 310, collapsed: true } } });
  });

  it("restores the side panels saved in the older `{ version, layout }` shape", async () => {
    localStorage.setItem(PANEL_KEY, JSON.stringify({ version: 1, layout: savedPanels }));
    const { panels } = await freshLayout();

    const { left, right, sidebarSplit } = panels.usePanelLayoutStore.getState();
    expect({ left, right, sidebarSplit }).toEqual(savedPanels);
  });

  it("restores the appearance preferences saved before there were a theme and an interface size (Dark, Automatic), and adds them on the next save", async () => {
    localStorage.setItem(APPEARANCE_KEY, JSON.stringify({ version: 1, value: { compactPanelTabs: "on" } }));
    const { appearance } = await freshLayout();

    expect(appearance.useAppearanceStore.getState()).toMatchObject({ theme: "dark", compactPanelTabs: "on", interfaceSize: "auto" });
    appearance.useAppearanceStore.getState().setCompactPanelTabs("off");
    expect(stored(APPEARANCE_KEY)).toEqual({ version: 1, value: { theme: "dark", compactPanelTabs: "off", interfaceSize: "auto" } });
  });

  it("restores a chosen interface size; one that is not a size reads as 100 % and leaves the rest", async () => {
    localStorage.setItem(APPEARANCE_KEY, JSON.stringify({ version: 1, value: { compactPanelTabs: "on", interfaceSize: 150 } }));
    expect((await freshLayout()).appearance.useAppearanceStore.getState().interfaceSize).toBe(150);

    localStorage.setItem(APPEARANCE_KEY, JSON.stringify({ version: 1, value: { compactPanelTabs: "on", interfaceSize: 5000 } }));
    const { appearance } = await freshLayout();
    expect(appearance.useAppearanceStore.getState()).toMatchObject({ compactPanelTabs: "on", interfaceSize: 100 });
  });

  it("restores a chosen theme; one that is not a theme reads as Dark and leaves the rest", async () => {
    localStorage.setItem(APPEARANCE_KEY, JSON.stringify({ version: 1, value: { compactPanelTabs: "on", interfaceSize: 150, theme: "light" } }));
    expect((await freshLayout()).appearance.useAppearanceStore.getState().theme).toBe("light");

    localStorage.setItem(APPEARANCE_KEY, JSON.stringify({ version: 1, value: { interfaceSize: 150, theme: "sepia" } }));
    const { appearance } = await freshLayout();
    expect(appearance.useAppearanceStore.getState()).toMatchObject({ theme: "dark", interfaceSize: 150 });
  });

  it("restores a project's saved right dock and saves it back in the same shape", async () => {
    localStorage.setItem(DOCK_KEY, JSON.stringify({ version: 1, value: savedDock }));
    const { dock } = await freshLayout();

    // The composition registers the tabs; the order of the two calls does not matter.
    dock.useRightPanelStore.getState().switchTo("/repo");
    dock.useRightPanelStore.getState().setTabs(["changes", "subagents", "artifacts", "skills"]);
    const groups = dock.useRightPanelStore.getState().layout.groups.map(({ tabs, active, size }) => ({ tabs, active, size }));
    expect(groups).toEqual(savedDock.groups);

    dock.useRightPanelStore.getState().show("changes");
    expect(stored(DOCK_KEY)).toEqual({
      version: 1,
      value: { groups: [{ ...savedDock.groups[0], active: "changes" }, savedDock.groups[1]] },
    });
  });
});
