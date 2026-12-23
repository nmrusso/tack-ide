import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { i18n } from "@/shared/i18n";
import { attachShortcutDispatcher, resetShortcutHandlers, resetShortcutOverrides, setShortcutOverrides } from "@/shared/shortcuts";
import { AppShell } from "./AppShell";
import { DEFAULT_PANEL_LAYOUT } from "../../domain/panelLayout";
import { setMaximizedPane } from "../stores/paneMaximize";
import { PANEL_LAYOUT_STORAGE_KEY, usePanelLayoutStore } from "../stores/panelLayoutStore";
import { PanelToggleButton } from "./PanelToggleButton";

const WINDOW_WIDTH = 1700;

function setWindowWidth(width: number) {
  Object.defineProperty(window, "innerWidth", { configurable: true, value: width });
  window.dispatchEvent(new Event("resize"));
}

function renderShell(onFocusLost = vi.fn()) {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <AppShell
        sidebar={
          <aside aria-label="Projects and sessions">
            <button type="button">inside sidebar</button>
          </aside>
        }
        main={<div>center</div>}
        rightPanel={
          <aside aria-label="Side panel">
            <button type="button">inside panel</button>
          </aside>
        }
        statusBar={
          <footer aria-label="Status bar">
            <PanelToggleButton side="left" />
            <PanelToggleButton side="right" />
          </footer>
        }
        onFocusLost={onFocusLost}
      />
    </StrictMode>,
  );
  return { user, onFocusLost };
}

const columns = () => document.querySelector<HTMLElement>("[data-app-shell]")?.style.gridTemplateColumns;
/** A panel's show/hide button in the status bar. */
const toggle = (name: string) => within(screen.getByRole("contentinfo", { name: "Status bar" })).getByRole("button", { name });
/** The handle a hidden panel leaves at the window's edge. */
const edge = (name: "Show the sidebar" | "Show the side panel") => screen.getByRole("separator", { name });
const press = (handle: HTMLElement, clientX: number) => fireEvent.pointerDown(handle, { button: 0, pointerId: 1, clientX });
const move = (handle: HTMLElement, clientX: number) => fireEvent.pointerMove(handle, { pointerId: 1, clientX });
const release = (handle: HTMLElement, clientX: number) => fireEvent.pointerUp(handle, { pointerId: 1, clientX });
const leftHandle = () => screen.getByRole("separator", { name: "Resize the sidebar" });
const rightHandle = () => screen.getByRole("separator", { name: "Resize the side panel" });
const stored = () => JSON.parse(localStorage.getItem(PANEL_LAYOUT_STORAGE_KEY) ?? "null") as { value: unknown } | null;

let detach: () => void = () => undefined;

beforeEach(() => {
  localStorage.clear();
  usePanelLayoutStore.setState(DEFAULT_PANEL_LAYOUT);
  setMaximizedPane(null);
  setWindowWidth(WINDOW_WIDTH);
  detach = attachShortcutDispatcher();
});

afterEach(() => {
  detach();
  resetShortcutHandlers();
  resetShortcutOverrides();
});

describe("AppShell side panels", () => {
  it("starts with the default widths and an accessible splitter on each inner border", () => {
    renderShell();

    expect(columns()).toBe("256px minmax(0px, 1fr) 392px");
    const left = leftHandle();
    expect(left).toHaveAttribute("aria-orientation", "vertical");
    expect(left).toHaveAttribute("aria-valuenow", "256");
    expect(left).toHaveAttribute("aria-valuemin", "180");
    expect(left).toHaveAttribute("aria-valuemax", "850");
    expect(left).toHaveAttribute("tabindex", "0");
    expect(left).toHaveAttribute("aria-controls", "app-panel-left");
    expect(rightHandle()).toHaveAttribute("aria-valuenow", "392");
  });

  it("drags the left border to widen the sidebar and remembers the width", () => {
    renderShell();

    fireEvent.pointerDown(leftHandle(), { button: 0, pointerId: 1, clientX: 256 });
    fireEvent.pointerMove(leftHandle(), { pointerId: 1, clientX: 356 });
    fireEvent.pointerUp(leftHandle(), { pointerId: 1, clientX: 356 });

    expect(columns()).toBe("356px minmax(0px, 1fr) 392px");
    expect(stored()?.value).toMatchObject({ left: { width: 356, collapsed: false } });
  });

  it("drags the right border to the left to widen the side panel", () => {
    renderShell();

    fireEvent.pointerDown(rightHandle(), { button: 0, pointerId: 1, clientX: 1356 });
    fireEvent.pointerMove(rightHandle(), { pointerId: 1, clientX: 1276 });
    fireEvent.pointerUp(rightHandle(), { pointerId: 1, clientX: 1276 });

    expect(columns()).toBe("256px minmax(0px, 1fr) 472px");
  });

  it("keeps a dragged width between the minimum and half the window", () => {
    renderShell();

    fireEvent.pointerDown(leftHandle(), { button: 0, pointerId: 1, clientX: 256 });
    fireEvent.pointerMove(leftHandle(), { pointerId: 1, clientX: 100 });
    expect(columns()).toBe("180px minmax(0px, 1fr) 392px");
    fireEvent.pointerMove(leftHandle(), { pointerId: 1, clientX: 1500 });
    fireEvent.pointerUp(leftHandle(), { pointerId: 1, clientX: 1500 });

    expect(columns()).toBe("850px minmax(0px, 1fr) 392px");
  });

  it("does not move when the pointer moves without a drag", () => {
    renderShell();

    fireEvent.pointerMove(leftHandle(), { pointerId: 1, clientX: 600 });

    expect(columns()).toBe("256px minmax(0px, 1fr) 392px");
  });

  it("double-clicking a border puts the default width back", () => {
    usePanelLayoutStore.setState({ right: { width: 500, collapsed: false } });
    renderShell();

    fireEvent.doubleClick(rightHandle());

    expect(columns()).toBe("256px minmax(0px, 1fr) 392px");
  });

  it("moves a focused border with the arrow keys, Home and End", async () => {
    const { user } = renderShell();

    leftHandle().focus();
    await user.keyboard("{ArrowRight}");
    expect(leftHandle()).toHaveAttribute("aria-valuenow", "272");
    await user.keyboard("{ArrowLeft}{ArrowLeft}");
    expect(leftHandle()).toHaveAttribute("aria-valuenow", "240");
    await user.keyboard("{End}");
    expect(leftHandle()).toHaveAttribute("aria-valuenow", "850");
    await user.keyboard("{Home}");
    expect(leftHandle()).toHaveAttribute("aria-valuenow", "180");

    // The right panel's border moves left to grow it.
    rightHandle().focus();
    await user.keyboard("{ArrowLeft}");
    expect(rightHandle()).toHaveAttribute("aria-valuenow", "408");
  });

  it("dragged well below its minimum a panel disappears, and returns in the same gesture (S10)", () => {
    renderShell();
    const splitter = leftHandle();

    press(splitter, 256);
    move(splitter, 95);
    expect(columns()).toBe("180px minmax(0px, 1fr) 392px");
    move(splitter, 60);
    expect(columns()).toBe("0px minmax(0px, 1fr) 392px");
    expect(screen.queryByRole("complementary", { name: "Projects and sessions" })).not.toBeInTheDocument();
    // The same element goes on with the drag: it holds the pointer.
    expect(edge("Show the sidebar")).toBe(splitter);

    move(splitter, 230);
    expect(columns()).toBe("230px minmax(0px, 1fr) 392px");
    expect(screen.getByRole("complementary", { name: "Projects and sessions" })).toBeVisible();

    move(splitter, 10);
    release(splitter, 10);
    expect(columns()).toBe("0px minmax(0px, 1fr) 392px");
    // Its last width is the one from before the drag, not one it passed through.
    expect(stored()?.value).toMatchObject({ left: { width: 256, collapsed: true } });
  });

  it("the right panel disappears towards its own edge (S10)", () => {
    renderShell();
    const splitter = rightHandle();

    press(splitter, 1308);
    move(splitter, 1650);
    release(splitter, 1650);

    expect(columns()).toBe("256px minmax(0px, 1fr) 0px");
    expect(edge("Show the side panel")).toBe(splitter);
  });

  it("a click on the edge handle brings the panel back at its last width (S11)", () => {
    usePanelLayoutStore.setState({ right: { width: 440, collapsed: true } });
    const { onFocusLost } = renderShell();
    const handle = edge("Show the side panel");
    expect(handle).toHaveAttribute("title", "Show the side panel (Ctrl+Shift+H)");
    handle.focus();

    press(handle, 1698);
    release(handle, 1698);

    expect(columns()).toBe("256px minmax(0px, 1fr) 440px");
    expect(onFocusLost).toHaveBeenCalledTimes(1);
  });

  it("a drag from the edge handle shows the panel past the threshold and follows the pointer (S11)", () => {
    usePanelLayoutStore.setState({ left: { width: 300, collapsed: true } });
    renderShell();
    const handle = edge("Show the sidebar");

    press(handle, 2);
    move(handle, 60);
    expect(columns()).toBe("0px minmax(0px, 1fr) 392px");
    move(handle, 120);
    expect(columns()).toBe("180px minmax(0px, 1fr) 392px");
    move(handle, 352);
    release(handle, 352);
    expect(columns()).toBe("350px minmax(0px, 1fr) 392px");
    expect(stored()?.value).toMatchObject({ left: { width: 350, collapsed: false } });
  });

  it("a drag from the edge that stops short leaves the panel hidden, with its last width (S11)", () => {
    usePanelLayoutStore.setState({ left: { width: 300, collapsed: true } });
    renderShell();
    const handle = edge("Show the sidebar");

    press(handle, 2);
    move(handle, 200);
    move(handle, 40);
    release(handle, 40);

    expect(columns()).toBe("0px minmax(0px, 1fr) 392px");
    expect(stored()?.value).toMatchObject({ left: { width: 300, collapsed: true } });
  });

  it("Enter on the edge handle brings the panel back (S12)", async () => {
    usePanelLayoutStore.setState({ left: { width: 300, collapsed: true } });
    const { user, onFocusLost } = renderShell();

    edge("Show the sidebar").focus();
    await user.keyboard("{Enter}");

    expect(columns()).toBe("300px minmax(0px, 1fr) 392px");
    expect(onFocusLost).toHaveBeenCalledTimes(1);
  });

  it("an arrow on the edge handle shows the panel and goes on resizing it: the keyboard stays there", async () => {
    usePanelLayoutStore.setState({ right: { width: 300, collapsed: true } });
    const { user, onFocusLost } = renderShell();
    const handle = edge("Show the side panel");
    handle.focus();

    // Held down: the first shows the panel at its last width, the rest widen it.
    await user.keyboard("{ArrowLeft}{ArrowLeft}{ArrowLeft}");

    expect(columns()).toBe("256px minmax(0px, 1fr) 332px");
    expect(handle).toHaveFocus();
    expect(onFocusLost).not.toHaveBeenCalled();

    // Hiding it from there gives the keyboard back, as ever.
    await user.keyboard("{Enter}");
    expect(columns()).toBe("256px minmax(0px, 1fr) 0px");
    expect(onFocusLost).toHaveBeenCalledTimes(1);
  });

  it("leaves no handle at the edge while a pane is maximized", () => {
    usePanelLayoutStore.setState({ left: { width: 300, collapsed: true } });
    renderShell();

    act(() => {
      setMaximizedPane("editor");
    });
    expect(screen.queryByRole("separator")).not.toBeInTheDocument();

    act(() => {
      setMaximizedPane(null);
    });
    expect(edge("Show the sidebar")).toBeInTheDocument();
  });

  it("hides the sidebar completely with its button, and the button shows it again (S12)", async () => {
    const { user } = renderShell();

    const hide = toggle("Hide the sidebar");
    expect(hide).toHaveAttribute("title", "Hide the sidebar (Ctrl+Shift+B)");
    expect(hide).toHaveAttribute("aria-expanded", "true");
    await user.click(hide);

    expect(columns()).toBe("0px minmax(0px, 1fr) 392px");
    expect(screen.queryByRole("complementary", { name: "Projects and sessions" })).not.toBeInTheDocument();
    expect(screen.queryByRole("separator", { name: "Resize the sidebar" })).not.toBeInTheDocument();
    expect(stored()?.value).toMatchObject({ left: { width: 256, collapsed: true } });

    expect(toggle("Show the sidebar")).toHaveAttribute("aria-expanded", "false");
    await user.click(toggle("Show the sidebar"));

    expect(columns()).toBe("256px minmax(0px, 1fr) 392px");
    expect(screen.getByRole("complementary", { name: "Projects and sessions" })).toBeVisible();
  });

  it("keeps the hidden panel mounted so it keeps its state", async () => {
    const { user } = renderShell();
    const panel = screen.getByRole("complementary", { name: "Side panel" });

    await user.click(toggle("Hide the side panel"));
    await user.click(toggle("Show the side panel"));

    expect(screen.getByRole("complementary", { name: "Side panel" })).toBe(panel);
  });

  it("toggles each panel with its shortcut, from anywhere", async () => {
    const { user } = renderShell();

    await user.keyboard("{Control>}{Shift>}B{/Shift}{/Control}");
    expect(columns()).toBe("0px minmax(0px, 1fr) 392px");
    await user.keyboard("{Control>}{Shift>}H{/Shift}{/Control}");
    expect(columns()).toBe("0px minmax(0px, 1fr) 0px");
    await user.keyboard("{Control>}{Shift>}B{/Shift}{/Control}");
    expect(columns()).toBe("256px minmax(0px, 1fr) 0px");
  });

  it("follows a rebound shortcut", async () => {
    setShortcutOverrides({ "panel.toggleRight": ["Ctrl+Shift+Y"] });
    const { user } = renderShell();

    await user.keyboard("{Control>}{Shift>}Y{/Shift}{/Control}");

    expect(columns()).toBe("256px minmax(0px, 1fr) 0px");
    expect(toggle("Show the side panel")).toHaveAttribute(
      "title",
      "Show the side panel (Ctrl+Shift+Y)",
    );
  });

  it("Enter on a focused border collapses its panel", async () => {
    const { user } = renderShell();

    rightHandle().focus();
    await user.keyboard("{Enter}");

    expect(columns()).toBe("256px minmax(0px, 1fr) 0px");
  });

  it("gives the keyboard back when hiding the panel that had it, or showing it from the edge handle that had it", async () => {
    const { user, onFocusLost } = renderShell();

    screen.getByRole("button", { name: "inside sidebar" }).focus();
    await user.keyboard("{Control>}{Shift>}B{/Shift}{/Control}");
    expect(onFocusLost).toHaveBeenCalledTimes(1);

    edge("Show the sidebar").focus();
    await user.keyboard("{Enter}");
    expect(onFocusLost).toHaveBeenCalledTimes(2);

    // The status bar's button stays: the keyboard stays on it.
    await user.click(toggle("Hide the sidebar"));
    await user.click(toggle("Show the sidebar"));
    expect(onFocusLost).toHaveBeenCalledTimes(2);
  });

  it("leaves the keyboard alone when hiding a panel that did not have it", async () => {
    const { user, onFocusLost } = renderShell();
    const center = screen.getByText("center");
    center.tabIndex = -1;
    center.focus();

    await user.keyboard("{Control>}{Shift>}H{/Shift}{/Control}");

    expect(onFocusLost).not.toHaveBeenCalled();
    expect(center).toHaveFocus();
  });

  it("restores the saved widths and collapsed state", () => {
    localStorage.setItem(
      PANEL_LAYOUT_STORAGE_KEY,
      JSON.stringify({
        version: 1,
        layout: { left: { width: 300, collapsed: false }, right: { width: 280, collapsed: true }, sidebarSplit: 0.5 },
      }),
    );
    usePanelLayoutStore.getState().restore();

    renderShell();

    expect(columns()).toBe("300px minmax(0px, 1fr) 0px");
    expect(edge("Show the side panel")).toBeInTheDocument();
  });

  it("narrows the panels when the window gets smaller, and gives the width back when it grows", () => {
    usePanelLayoutStore.setState({ left: { width: 600, collapsed: false }, right: { width: 320, collapsed: true } });
    renderShell();
    expect(columns()).toBe("600px minmax(0px, 1fr) 0px");

    act(() => {
      setWindowWidth(1000);
    });
    expect(columns()).toBe("500px minmax(0px, 1fr) 0px");

    act(() => {
      setWindowWidth(WINDOW_WIDTH);
    });
    expect(columns()).toBe("600px minmax(0px, 1fr) 0px");
  });

  it("translates its labels", async () => {
    renderShell();

    await act(() => i18n.changeLanguage("es"));

    expect(screen.getByRole("separator", { name: "Cambiar el tamaño de la barra lateral" })).toBeInTheDocument();
    expect(screen.getByRole("separator", { name: "Cambiar el tamaño del panel lateral" })).toBeInTheDocument();
    expect(toggle("Ocultar la barra lateral")).toHaveAttribute("title", "Ocultar la barra lateral (Ctrl+Shift+B)");
    act(() => {
      usePanelLayoutStore.getState().toggle("left");
    });
    expect(screen.getByRole("separator", { name: "Mostrar la barra lateral" })).toHaveAttribute(
      "title",
      "Mostrar la barra lateral (Ctrl+Shift+B)",
    );
  });
});
