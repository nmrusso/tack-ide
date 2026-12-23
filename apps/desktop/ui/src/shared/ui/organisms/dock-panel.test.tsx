/**
 * S82.1: the dock shows the tabs its owner registers (any ids, labels and icons), lays out the groups
 * it is given and reports every move, selection, resize and drag through its actions.
 */
import { act, fireEvent, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Leaf, Mountain, Waves } from "lucide-react";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import type { CompactTabs } from "@/shared/hooks/useCompactLabels";
import { renderApp } from "@/shared/testing/renderApp";
import { DockPanel, type DockPanelActions, type DockPanelGroup, type DockPanelLabels, type DockPanelTab } from "./dock-panel";

const TABS: readonly DockPanelTab[] = [
  { id: "forest", label: "Forest", icon: Leaf, content: <p>forest content</p> },
  { id: "sea", label: "Sea", icon: Waves, content: <p>sea content</p> },
  // No content: the placeholder shows.
  { id: "peak", label: "Peak", icon: Mountain },
];

const LABELS: DockPanelLabels = {
  panel: "Landscapes",
  tabs: "Landscape tabs",
  group: (position, count) => `Landscapes, group ${String(position)} of ${String(count)}`,
  resizeGroups: (position) => `Resize group ${String(position)}`,
  empty: "Nothing here",
  moveLeft: "Move left",
  moveRight: "Move right",
  moveUp: "Move up",
  moveDown: "Move down",
  splitDown: "Split down",
  reset: "Reset",
};

const ONE_GROUP: readonly DockPanelGroup[] = [{ id: "g1", tabs: ["forest", "sea", "peak"], active: "forest", size: 1 }];
const TWO_GROUPS: readonly DockPanelGroup[] = [
  { id: "g1", tabs: ["forest", "peak"], active: "peak", size: 1 },
  { id: "g2", tabs: ["sea"], active: "sea", size: 1 },
];

let actions: { [K in keyof DockPanelActions]: Mock<DockPanelActions[K]> };
let onDragStart: Mock<() => void>;
let onDragEnd: Mock<() => void>;

beforeEach(() => {
  actions = {
    show: vi.fn(),
    move: vi.fn(),
    step: vi.fn(),
    moveToNeighbour: vi.fn(),
    resize: vi.fn(),
    equalize: vi.fn(),
    reset: vi.fn(),
  };
  onDragStart = vi.fn();
  onDragEnd = vi.fn();
});

it("reads a tab's badge after its name, in text and as an icon", async () => {
  const tabs = TABS.map((tab) => (tab.id === "sea" ? { ...tab, badge: <span>, 3 new</span> } : tab));
  for (const compact of ["off", "on"] as const) {
    const { view } = await renderApp(() => (
      <DockPanel tabs={tabs} groups={ONE_GROUP} minGroupShare={0.12} compact={compact} labels={LABELS} actions={actions} onDragStart={onDragStart} onDragEnd={onDragEnd} />
    ));
    expect(screen.getByRole("tab", { name: "Sea, 3 new" })).toBeInTheDocument();
    view.unmount();
  }
});

function renderDock(groups: readonly DockPanelGroup[], compact: CompactTabs = "off") {
  return renderApp(() => (
    <DockPanel
      tabs={TABS}
      groups={groups}
      minGroupShare={0.12}
      compact={compact}
      labels={LABELS}
      actions={actions}
      onDragStart={onDragStart}
      onDragEnd={onDragEnd}
    />
  ));
}

const namesIn = (list: HTMLElement) => within(list).getAllByRole("tab").map((tab) => tab.textContent);

async function menuAction(tab: string, item: string) {
  fireEvent.contextMenu(screen.getByRole("tab", { name: tab }));
  await userEvent.click(await screen.findByRole("menuitem", { name: item }));
}

describe("DockPanel", () => {
  it("shows the registered tabs of each group under the panel's name, with each group's tab in front", async () => {
    await renderDock(ONE_GROUP);

    expect(screen.getByRole("complementary", { name: "Landscapes" })).toBeInTheDocument();
    const list = screen.getByRole("tablist", { name: "Landscape tabs" });
    expect(namesIn(list)).toEqual(["Forest", "Sea", "Peak"]);
    expect(screen.getByRole("tab", { name: "Forest" })).toHaveAttribute("aria-selected", "true");
    expect(screen.getByText("forest content")).toBeInTheDocument();
    expect(screen.queryByRole("separator")).not.toBeInTheDocument();
  });

  it("stacks several groups, names each strip by its place and shows a placeholder for a tab with no content", async () => {
    await renderDock(TWO_GROUPS);

    const lists = screen.getAllByRole("tablist");
    expect(lists.map((list) => list.getAttribute("aria-label"))).toEqual([
      "Landscapes, group 1 of 2",
      "Landscapes, group 2 of 2",
    ]);
    expect(lists.map(namesIn)).toEqual([["Forest", "Peak"], ["Sea"]]);
    expect(screen.getByText("Nothing here")).toBeVisible();
    expect(screen.getByText("sea content")).toBeVisible();
  });

  it("asks to show a tab when it is selected", async () => {
    const { user } = await renderDock(ONE_GROUP);
    await user.click(screen.getByRole("tab", { name: "Sea" }));
    expect(actions.show).toHaveBeenCalledWith("sea");
  });

  it("moves tabs from their menu, offering only the moves that can happen", async () => {
    await renderDock(TWO_GROUPS);

    fireEvent.contextMenu(screen.getByRole("tab", { name: "Forest" }));
    expect(await screen.findByRole("menuitem", { name: "Move left" })).toHaveAttribute("aria-disabled", "true");
    expect(screen.getByRole("menuitem", { name: "Move up" })).toHaveAttribute("aria-disabled", "true");
    expect(screen.getByRole("menuitem", { name: "Split down" })).not.toHaveAttribute("aria-disabled");
    await userEvent.keyboard("{Escape}");

    await menuAction("Forest", "Move right");
    expect(actions.step).toHaveBeenCalledWith("forest", 1);
    await menuAction("Forest", "Move down");
    expect(actions.moveToNeighbour).toHaveBeenCalledWith("forest", 1);
    await menuAction("Forest", "Split down");
    expect(actions.move).toHaveBeenCalledWith("forest", { kind: "split", groupId: "g1", where: "below" });
    await menuAction("Sea", "Move up");
    expect(actions.moveToNeighbour).toHaveBeenCalledWith("sea", -1);
    await menuAction("Sea", "Reset");
    expect(actions.reset).toHaveBeenCalledTimes(1);

    fireEvent.contextMenu(screen.getByRole("tab", { name: "Sea" }));
    // Alone in its group: it cannot split off it.
    expect(await screen.findByRole("menuitem", { name: "Split down" })).toHaveAttribute("aria-disabled", "true");
  });

  it("resizes the groups from the keyboard on their border, and evens them on double-click", async () => {
    await renderDock(TWO_GROUPS);
    const border = screen.getByRole("separator", { name: "Resize group 1" });
    expect(border).toHaveAttribute("aria-valuenow", "50");
    expect(border).toHaveAttribute("aria-valuemin", "12");

    fireEvent.keyDown(border, { key: "ArrowDown" });
    expect(actions.resize).toHaveBeenCalledWith(0, 0.05);
    fireEvent.doubleClick(border);
    expect(actions.equalize).toHaveBeenCalledTimes(1);
  });

  it("drags a tab onto the bottom of its group to split it, telling the owner when the drag starts and ends", async () => {
    await renderDock(ONE_GROUP);
    const group = document.querySelector<HTMLElement>("[data-dock-group]");
    const strip = document.querySelector<HTMLElement>("[data-dock-tabs]");
    if (!group || !strip) throw new Error("no group");
    vi.spyOn(group, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 0, 300, 600));
    vi.spyOn(strip, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 0, 300, 36));

    fireEvent.pointerDown(screen.getByRole("tab", { name: "Peak" }), { button: 0, pointerId: 1, clientX: 260, clientY: 18 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 200, clientY: 560 });
    expect(onDragStart).toHaveBeenCalledTimes(1);
    expect(document.querySelector("[data-drop-mark=below]")).toBeInTheDocument();
    act(() => {
      fireEvent.pointerUp(window, { pointerId: 1, clientX: 200, clientY: 560 });
    });

    expect(actions.move).toHaveBeenCalledWith("peak", { kind: "split", groupId: "g1", where: "below" });
    expect(onDragEnd).toHaveBeenCalledTimes(1);
    expect(document.querySelector("[data-drop-mark]")).not.toBeInTheDocument();
  });

  it("shows icons only when compact, keeping each name as accessible label and tooltip", async () => {
    await renderDock(ONE_GROUP, "on");
    const tab = screen.getByRole("tab", { name: "Sea" });
    expect(tab).toHaveAttribute("title", "Sea");
    expect(within(tab).getByText("Sea")).toHaveClass("sr-only");
    expect(tab.querySelector("svg")).toBeInTheDocument();
  });
});
