import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { Bot, GitCompareArrows, ListChecks, Sparkles } from "lucide-react";
import { StrictMode, useEffect } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { preferenceKey } from "@/shared/adapters/localPreferences";
import { useAppearanceStore } from "../stores/appearanceStore";
import { useOverlaysStore } from "@/shared/state/overlays";
import { RightPanel, type RightPanelTab } from "./RightPanel";
import { useRightPanelStore } from "../stores/rightPanelStore";
import { resetStores } from "@/shared/testing/resetStores";

/** Live instances of each tab's content (mounted minus unmounted). */
let live: Record<string, number> = {};

function Probe({ name }: { name: string }) {
  useEffect(() => {
    live[name] = (live[name] ?? 0) + 1;
    return () => {
      live[name] = (live[name] ?? 0) - 1;
    };
  }, [name]);
  return <p>{`${name} content`}</p>;
}

/** The tabs the composition root registers, each with a probe for content. */
const TABS: readonly RightPanelTab[] = [
  { id: "changes", labelKey: "layout.rightPanel.changes", icon: GitCompareArrows, content: <Probe name="changes" /> },
  { id: "subagents", labelKey: "layout.rightPanel.subagents", icon: Bot, content: <Probe name="subagents" /> },
  { id: "artifacts", labelKey: "layout.rightPanel.artifacts", icon: ListChecks, content: <Probe name="artifacts" /> },
  { id: "skills", labelKey: "layout.rightPanel.skills", icon: Sparkles, content: <Probe name="skills" /> },
];

function renderPanel(layoutKey: string | null = "/work/alpha") {
  const view = render(
    <StrictMode>
      <RightPanel layoutKey={layoutKey} tabs={TABS} />
    </StrictMode>,
  );
  return {
    ...view,
    rerenderWith: (key: string | null) => {
      view.rerender(
        <StrictMode>
          <RightPanel layoutKey={key} tabs={TABS} />
        </StrictMode>,
      );
    },
  };
}

const tablists = () => screen.getAllByRole("tablist");
function tablist(index: number): HTMLElement {
  const list = tablists()[index];
  if (!list) throw new Error(`no tab strip ${index}`);
  return list;
}
const namesIn = (list: HTMLElement) => within(list).getAllByRole("tab").map((tab) => tab.textContent);

async function menuAction(tab: string, item: string) {
  fireEvent.contextMenu(screen.getByRole("tab", { name: tab }));
  await userEvent.click(await screen.findByRole("menuitem", { name: item }));
}

function box(left: number, top: number, width: number, height: number): DOMRect {
  return new DOMRect(left, top, width, height);
}

beforeEach(() => {
  localStorage.clear();
  live = {};
});

describe("right panel dock", () => {
  it("starts as one group with the four tabs, showing Changes", () => {
    renderPanel();
    expect(tablists()).toHaveLength(1);
    expect(namesIn(tablist(0))).toEqual(["Changes", "Subagents", "Artifacts", "Skills"]);
    expect(screen.getByText("changes content")).toBeInTheDocument();
    expect(screen.queryByRole("separator")).not.toBeInTheDocument();
  });

  it("shows only the tabs the composition registers", () => {
    render(
      <StrictMode>
        <RightPanel layoutKey="/work/alpha" tabs={TABS.slice(1, 3)} />
      </StrictMode>,
    );
    expect(namesIn(tablist(0))).toEqual(["Subagents", "Artifacts"]);
    expect(screen.getByText("subagents content")).toBeInTheDocument();
  });

  it("splits a tab into a group below from its menu, both groups shown at once, and moves it back", async () => {
    renderPanel();
    await menuAction("Artifacts", "Split into a new group below");

    expect(tablists()).toHaveLength(2);
    const [top, bottom] = [tablist(0), tablist(1)];
    expect(top).toHaveAccessibleName("Side panel tabs, group 1 of 2");
    expect(namesIn(top)).toEqual(["Changes", "Subagents", "Skills"]);
    expect(namesIn(bottom)).toEqual(["Artifacts"]);
    // Every group shows its own tab, each content mounted once.
    expect(screen.getByText("changes content")).toBeVisible();
    expect(screen.getByText("artifacts content")).toBeVisible();
    expect(live).toMatchObject({ changes: 1, artifacts: 1 });
    expect(screen.getByRole("separator", { name: "Resize side panel group 1" })).toBeInTheDocument();

    await menuAction("Skills", "Move to the group below");
    expect(namesIn(tablist(1))).toEqual(["Artifacts", "Skills"]);
    expect(screen.getByText("skills content")).toBeInTheDocument();
    expect(live).toMatchObject({ changes: 1, skills: 1, artifacts: 0 });

    await menuAction("Skills", "Move to the group above");
    await menuAction("Artifacts", "Move to the group above");
    expect(tablists()).toHaveLength(1);
    expect(namesIn(tablist(0))).toEqual(["Changes", "Subagents", "Skills", "Artifacts"]);

    await menuAction("Artifacts", "Move left");
    expect(namesIn(tablist(0))).toEqual(["Changes", "Subagents", "Artifacts", "Skills"]);
  });

  it("keeps each project's layout and restores it when the project shows again", async () => {
    const view = renderPanel("/work/alpha");
    await menuAction("Subagents", "Split into a new group below");
    expect(tablists()).toHaveLength(2);

    await userEvent.click(screen.getByRole("tab", { name: "Skills" }));
    view.rerenderWith("/work/beta");
    expect(tablists()).toHaveLength(1);
    // The tab in front stays in front across projects.
    expect(screen.getByRole("tab", { name: "Skills" })).toHaveAttribute("aria-selected", "true");

    view.rerenderWith("/work/alpha");
    expect(tablists()).toHaveLength(2);
    expect(namesIn(tablist(1))).toEqual(["Subagents"]);
    expect(localStorage.getItem(preferenceKey("rightPanelDock./work/alpha"))).toContain("subagents");

    // A new run (startup) reads it back, with the tabs that were in front.
    view.unmount();
    resetStores();
    renderPanel("/work/alpha");
    expect(tablists()).toHaveLength(2);
    expect(screen.getByRole("tab", { name: "Subagents" })).toHaveAttribute("aria-selected", "true");

    await menuAction("Changes", "Reset the side panel layout");
    expect(tablists()).toHaveLength(1);
  });

  it("brings a tab asked for to the front of its group", () => {
    renderPanel();
    act(() => {
      useRightPanelStore.getState().show("subagents");
    });
    expect(screen.getByRole("tab", { name: "Subagents" })).toHaveAttribute("aria-selected", "true");
    expect(screen.getByText("subagents content")).toBeInTheDocument();
  });

  it("drags a tab onto the bottom of a group to split it, hiding native previews while dragging", () => {
    renderPanel();
    const group = document.querySelector<HTMLElement>("[data-dock-group]");
    const strip = document.querySelector<HTMLElement>("[data-dock-tabs]");
    if (!group || !strip) throw new Error("no group");
    vi.spyOn(group, "getBoundingClientRect").mockReturnValue(box(0, 0, 300, 600));
    vi.spyOn(strip, "getBoundingClientRect").mockReturnValue(box(0, 0, 300, 36));
    const skills = screen.getByRole("tab", { name: "Skills" });

    fireEvent.pointerDown(skills, { button: 0, pointerId: 1, clientX: 260, clientY: 18 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 200, clientY: 300 });
    expect(Object.keys(useOverlaysStore.getState().open)).toContain("right-panel-drag");
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 200, clientY: 560 });
    expect(document.querySelector("[data-drop-mark=below]")).toBeInTheDocument();
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 200, clientY: 560 });

    expect(tablists()).toHaveLength(2);
    expect(namesIn(tablist(1))).toEqual(["Skills"]);
    expect(useOverlaysStore.getState().open).not.toHaveProperty("right-panel-drag");
    // The group it left shows again what it showed before the press.
    expect(screen.getByRole("tab", { name: "Changes" })).toHaveAttribute("aria-selected", "true");
  });

  it("resizes the groups from the keyboard on their border", async () => {
    renderPanel();
    await menuAction("Artifacts", "Split into a new group below");
    const border = screen.getByRole("separator", { name: "Resize side panel group 1" });
    expect(border).toHaveAttribute("aria-valuenow", "50");
    fireEvent.keyDown(border, { key: "ArrowDown" });
    expect(border).toHaveAttribute("aria-valuenow", "55");
    fireEvent.keyDown(border, { key: "ArrowUp", shiftKey: true });
    expect(border).toHaveAttribute("aria-valuenow", "40");
    fireEvent.doubleClick(border);
    expect(border).toHaveAttribute("aria-valuenow", "50");
  });

  it("shows icons only in compact mode, keeping each name as accessible label and tooltip", () => {
    act(() => {
      useAppearanceStore.getState().setCompactPanelTabs("on");
    });
    renderPanel();
    const tab = screen.getByRole("tab", { name: "Artifacts" });
    expect(tab).toHaveAttribute("title", "Artifacts");
    expect(within(tab).getByText("Artifacts")).toHaveClass("sr-only");
    expect(tab.querySelector("svg")).toBeInTheDocument();
    act(() => {
      useAppearanceStore.getState().setCompactPanelTabs("off");
    });
    // With their names, the tabs show no icon (the four names fit the default width).
    expect(screen.getByRole("tab", { name: "Artifacts" }).querySelector("svg")).toBeNull();
  });

  it("marks the tab in front of every group with an indicator, also in compact mode", async () => {
    renderPanel();
    await menuAction("Artifacts", "Split into a new group below");
    const indicated = () => [...document.querySelectorAll("[data-tab-indicator]")].map((mark) => mark.closest("[role=tab]")?.getAttribute("title"));
    expect(indicated()).toEqual(["Changes", "Artifacts"]);

    await userEvent.click(screen.getByRole("tab", { name: "Skills" }));
    expect(indicated()).toEqual(["Skills", "Artifacts"]);
    expect(screen.getByRole("tab", { name: "Skills" })).toHaveAttribute("aria-selected", "true");

    act(() => {
      useAppearanceStore.getState().setCompactPanelTabs("on");
    });
    expect(indicated()).toEqual(["Skills", "Artifacts"]);
  });

  it("shares the whole height among the groups, whatever their stored sizes add up to", () => {
    renderPanel();
    // Sizes left by a removed group (they no longer add up to 1): nothing may stay blank below.
    act(() => {
      useRightPanelStore.setState({
        layout: {
          groups: [
            { id: "g1", tabs: ["changes", "subagents"], active: "changes", size: 0.5 },
            { id: "g2", tabs: ["artifacts", "skills"], active: "artifacts", size: 0.25 },
          ],
        },
      });
    });
    const groups = [...document.querySelectorAll<HTMLElement>("[data-dock-group]")];
    const grows = groups.map((group) => Number(group.style.flexGrow));
    expect(grows.reduce((sum, grow) => sum + grow, 0)).toBeGreaterThanOrEqual(1);
    expect((grows[0] ?? 0) / (grows[1] ?? 1)).toBeCloseTo(2);
    for (const group of groups) {
      // Each group fills its share (no basis of its own, may shrink below its content) and scrolls
      // inside: the flex chain group → tabs → shown tab keeps min-height 0 all the way down.
      expect(group.style.flexBasis).toBe("0px");
      expect(group).toHaveClass("flex", "min-h-0", "flex-col", "overflow-hidden");
      const tabs = group.querySelector("[data-slot=tabs]");
      expect(tabs).toHaveClass("flex", "min-h-0", "flex-1", "flex-col");
      const shown = group.querySelector("[role=tabpanel]");
      expect(shown).toHaveClass("min-h-0", "flex-1", "overflow-y-auto");
    }
  });

  it("turns compact on Auto only when the names do not fit the group", () => {
    const width = vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(200);
    const natural = vi.spyOn(HTMLElement.prototype, "scrollWidth", "get").mockReturnValue(320);
    renderPanel();
    expect(within(screen.getByRole("tab", { name: "Changes" })).getByText("Changes")).toHaveClass("sr-only");
    width.mockRestore();
    natural.mockRestore();

    act(() => {
      useAppearanceStore.getState().setCompactPanelTabs("off");
    });
    expect(within(screen.getByRole("tab", { name: "Changes" })).getByText("Changes")).not.toHaveClass("sr-only");
  });
});

describe("starting over", () => {
  const front = () => screen.getByRole("tab", { selected: true }).textContent;
  const savesArtifactsInFront = () => {
    const first = renderPanel("/work/alpha");
    act(() => {
      useRightPanelStore.getState().show("artifacts");
    });
    expect(front()).toContain("Artifacts");
    first.unmount();
  };

  it("shows the default dock, also the next time the project shows", () => {
    savesArtifactsInFront();
    const again = renderPanel("/work/alpha");
    act(() => {
      useRightPanelStore.getState().startOver();
    });
    expect(front()).toContain("Changes");
    again.unmount();
    resetStores();
    renderPanel("/work/alpha");
    expect(front()).toContain("Changes");
  });

  it("before the project is known, forgets what that project saved", () => {
    savesArtifactsInFront();
    resetStores();
    useRightPanelStore.getState().startOver();
    const started = renderPanel("/work/alpha");
    expect(front()).toContain("Changes");
    started.unmount();
    resetStores();
    renderPanel("/work/alpha");
    expect(front()).toContain("Changes");
  });
});
