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

beforeEach(() => {
  onResize = vi.fn();
  onReset = vi.fn();
  onCollapse = vi.fn();
});

function panel(side: "left" | "right", overrides: Partial<AppShellPanel> = {}): AppShellPanel {
  return {
    id: `panel-${side}`,
    content: <button type="button">{`inside ${side}`}</button>,
    width: side === "left" ? 200 : 300,
    collapsed: false,
    rail: <button type="button">{`show ${side}`}</button>,
    splitter: { label: `Resize ${side}`, min: 120, max: 600, onResize, onReset, onCollapse },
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

  it("keeps a collapsed panel mounted but hidden and shows its rail instead of its splitter", async () => {
    await renderApp(() => (
      <AppShell left={panel("left", { collapsed: true })} right={panel("right")} main={null} statusBar={null} />
    ));

    expect(screen.getByRole("button", { name: "inside left", hidden: true })).not.toBeVisible();
    expect(within(column("left")).getByRole("button", { name: "show left" })).toBeVisible();
    expect(screen.queryByRole("separator", { name: "Resize left" })).not.toBeInTheDocument();
  });

  it("lets both panels step aside (no rail, no splitter, no width) while the center takes the window", async () => {
    await renderApp(() => (
      <AppShell left={panel("left")} right={panel("right", { collapsed: true })} main={<div>center</div>} statusBar={null} aside />
    ));

    expect(columns()).toBe("0px minmax(0px, 1fr) 0px");
    expect(screen.getByRole("button", { name: "inside left", hidden: true })).not.toBeVisible();
    expect(screen.queryByRole("button", { name: "show right" })).not.toBeInTheDocument();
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
