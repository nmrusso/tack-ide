/**
 * S82.1: the window template renders its slots (sidebar, center, side panel, status bar), sizes the
 * columns from the widths it is given and reports splitter use, all through props.
 */
import { fireEvent, screen, within } from "@testing-library/react";
import { useState } from "react";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { AppShell, type AppShellPanel } from "./app-shell";

let onResize: Mock<(width: number) => void>;
let onReset: Mock<() => void>;
let onCollapse: Mock<() => void>;
let onDrag: Mock<(width: number) => void>;
let onExpand: Mock<() => void>;

beforeEach(() => {
  onResize = vi.fn();
  onReset = vi.fn();
  onCollapse = vi.fn();
  onDrag = vi.fn();
  onExpand = vi.fn();
});

function panel(side: "left" | "right", overrides: Partial<AppShellPanel> = {}): AppShellPanel {
  return {
    id: `panel-${side}`,
    content: <button type="button">{`inside ${side}`}</button>,
    width: side === "left" ? 200 : 300,
    collapsed: false,
    splitter: {
      label: `Resize ${side}`,
      min: 120,
      max: 600,
      edgeWidth: 6,
      onResize,
      onDragStart: vi.fn(),
      onDrag,
      onReset,
      onCollapse,
      onExpand,
    },
    ...overrides,
  };
}

const columns = () => document.querySelector<HTMLElement>("[data-app-shell]")?.style.gridTemplateColumns;
const column = (side: "left" | "right") => {
  const element = document.querySelector<HTMLElement>(`[data-panel="${side}"]`);
  if (!element) throw new Error(`no ${side} column`);
  return element;
};

describe("AppShell template", () => {
  it("renders the four slots and sizes the side columns from their widths", async () => {
    await renderApp(() => (
      <AppShell left={panel("left")} right={panel("right")} main={<div>center</div>} statusBar={<footer>status</footer>} />
    ));

    expect(screen.getByText("center")).toBeInTheDocument();
    expect(screen.getByText("status")).toBeInTheDocument();
    expect(within(column("left")).getByRole("button", { name: "inside left" })).toBeVisible();
    expect(within(column("right")).getByRole("button", { name: "inside right" })).toBeVisible();
    expect(columns()).toBe("200px minmax(0px, 1fr) 300px");
    expect(document.getElementById("panel-left")).toContainElement(screen.getByRole("button", { name: "inside left" }));
  });

  it("puts a splitter on each inner border that reports resizes, resets and collapses", async () => {
    await renderApp(() => (
      <AppShell left={panel("left")} right={panel("right")} main={null} statusBar={null} />
    ));
    const left = screen.getByRole("separator", { name: "Resize left" });
    expect(left).toHaveAttribute("aria-valuenow", "200");
    expect(left).toHaveAttribute("aria-controls", "panel-left");

    fireEvent.keyDown(left, { key: "ArrowRight" });
    expect(onResize).toHaveBeenCalledWith(216);
    // The right panel grows as its border moves left.
    fireEvent.keyDown(screen.getByRole("separator", { name: "Resize right" }), { key: "ArrowLeft" });
    expect(onResize).toHaveBeenLastCalledWith(316);
    fireEvent.doubleClick(left);
    expect(onReset).toHaveBeenCalledTimes(1);
    fireEvent.keyDown(left, { key: "Enter" });
    expect(onCollapse).toHaveBeenCalledTimes(1);
  });

  it("keeps a collapsed panel mounted but hidden, its splitter a strip at the window's edge that shows it", async () => {
    const { user } = await renderApp(() => (
      <AppShell left={panel("left", { collapsed: true, width: 0 })} right={panel("right")} main={null} statusBar={null} />
    ));

    expect(columns()).toBe("0px minmax(0px, 1fr) 300px");
    expect(screen.getByRole("button", { name: "inside left", hidden: true })).not.toBeVisible();
    const strip = within(column("left")).getByRole("separator", { name: "Resize left" });
    expect(strip).toHaveStyle({ width: "6px" });
    expect(strip).toHaveAttribute("aria-valuenow", "0");
    expect(strip).toHaveAttribute("aria-valuemin", "0");

    strip.focus();
    await user.keyboard("{Enter}");
    expect(onExpand).toHaveBeenCalledTimes(1);
    // The arrow that grows it shows it too; the other one has nothing to shrink.
    await user.keyboard("{ArrowRight}{ArrowLeft}{Home}");
    expect(onExpand).toHaveBeenCalledTimes(2);
    fireEvent.pointerDown(strip, { button: 0, pointerId: 1, clientX: 2 });
    fireEvent.pointerUp(strip, { pointerId: 1, clientX: 2 });
    expect(onExpand).toHaveBeenCalledTimes(3);
    expect(onCollapse).not.toHaveBeenCalled();
    expect(onResize).not.toHaveBeenCalled();
  });

  it("reports the width a drag asks for as it is, past the minimum too", async () => {
    await renderApp(() => (
      <AppShell left={panel("left")} right={panel("right")} main={null} statusBar={null} />
    ));
    const right = screen.getByRole("separator", { name: "Resize right" });

    fireEvent.pointerDown(right, { button: 0, pointerId: 1, clientX: 700 });
    fireEvent.pointerMove(right, { pointerId: 1, clientX: 960 });

    expect(onDrag).toHaveBeenLastCalledWith(40);
    expect(onResize).not.toHaveBeenCalled();
  });

  it("lets both panels step aside (no splitter, no strip, no width) while the center takes the window", async () => {
    await renderApp(() => (
      <AppShell left={panel("left")} right={panel("right", { collapsed: true })} main={<div>center</div>} statusBar={null} aside />
    ));

    expect(columns()).toBe("0px minmax(0px, 1fr) 0px");
    expect(screen.getByRole("button", { name: "inside left", hidden: true })).not.toBeVisible();
    expect(screen.queryByRole("separator")).not.toBeInTheDocument();
  });

  it("gives the keyboard back when the panel holding it collapses", async () => {
    const onFocusLost = vi.fn();
    function Host() {
      const [collapsed, setCollapsed] = useState(false);
      return (
        <AppShell
          left={panel("left", {
            collapsed,
            content: (
              <button
                type="button"
                onClick={() => {
                  setCollapsed(true);
                }}
              >
                hide me
              </button>
            ),
          })}
          right={panel("right")}
          main={null}
          statusBar={null}
          onFocusLost={onFocusLost}
        />
      );
    }
    const { user } = await renderApp(Host);

    await user.click(screen.getByRole("button", { name: "hide me" }));
    expect(onFocusLost).toHaveBeenCalledTimes(1);
  });
});
