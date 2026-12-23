import { fireEvent, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { ResizeHandle, type ResizeDrag, type ResizeHandleProps } from "./resize-handle";

type Overrides = Partial<Omit<ResizeHandleProps, "value" | "onChange">>;

/** A handle whose owner keeps the value, as the panels do. */
function mount(initial: number, overrides: Overrides = {}) {
  const changes = vi.fn<(value: number) => void>();
  function Owner() {
    const [value, setValue] = useState(initial);
    return (
      <ResizeHandle
        label="Resize"
        orientation="vertical"
        min={100}
        max={400}
        step={16}
        {...overrides}
        value={value}
        onChange={(next) => {
          changes(next);
          setValue(next);
        }}
      />
    );
  }
  return { changes, rendered: renderApp(Owner) };
}

const handle = () => screen.getByRole("separator", { name: "Resize" });

describe("ResizeHandle", () => {
  it("is a focusable window splitter whose value, min and max are announced", async () => {
    await mount(200, { orientation: "horizontal", controls: "panel" }).rendered;

    expect(handle()).toHaveAttribute("aria-orientation", "horizontal");
    expect(handle()).toHaveAttribute("aria-valuenow", "200");
    expect(handle()).toHaveAttribute("aria-valuemin", "100");
    expect(handle()).toHaveAttribute("aria-valuemax", "400");
    expect(handle()).toHaveAttribute("aria-controls", "panel");
    expect(handle()).toHaveAttribute("tabindex", "0");
  });

  it("rounds the announced values (fractional shares)", async () => {
    await mount(40.000000001, { min: 9.6, max: 90.4 }).rendered;

    expect(handle()).toHaveAttribute("aria-valuenow", "40");
    expect(handle()).toHaveAttribute("aria-valuemin", "10");
    expect(handle()).toHaveAttribute("aria-valuemax", "90");
  });

  it("steps with the arrows of its axis, bigger with Shift, within min and max", async () => {
    const { user } = await mount(200, { bigStep: 64 }).rendered;
    handle().focus();

    await user.keyboard("{ArrowRight}");
    expect(handle()).toHaveAttribute("aria-valuenow", "216");
    await user.keyboard("{ArrowLeft}{ArrowLeft}");
    expect(handle()).toHaveAttribute("aria-valuenow", "184");
    await user.keyboard("{Shift>}{ArrowRight}{/Shift}");
    expect(handle()).toHaveAttribute("aria-valuenow", "248");
    // The other axis is not this splitter's.
    await user.keyboard("{ArrowDown}");
    expect(handle()).toHaveAttribute("aria-valuenow", "248");
    await user.keyboard("{Shift>}{ArrowRight}{ArrowRight}{ArrowRight}{/Shift}");
    expect(handle()).toHaveAttribute("aria-valuenow", "400");
    await user.keyboard("{Home}");
    expect(handle()).toHaveAttribute("aria-valuenow", "100");
    await user.keyboard("{End}");
    expect(handle()).toHaveAttribute("aria-valuenow", "400");
  });

  it("a horizontal splitter steps with up and down; reversed, the arrows grow the other way", async () => {
    const { user } = await mount(200, { orientation: "horizontal", reverse: true }).rendered;
    handle().focus();

    await user.keyboard("{ArrowUp}");
    expect(handle()).toHaveAttribute("aria-valuenow", "216");
    await user.keyboard("{ArrowDown}{ArrowDown}");
    expect(handle()).toHaveAttribute("aria-valuenow", "184");
    await user.keyboard("{ArrowLeft}");
    expect(handle()).toHaveAttribute("aria-valuenow", "184");
  });

  it("without a big step, Shift steps as much as an arrow", async () => {
    const { user } = await mount(200).rendered;
    handle().focus();

    await user.keyboard("{Shift>}{ArrowRight}{/Shift}");

    expect(handle()).toHaveAttribute("aria-valuenow", "216");
  });

  it("Enter collapses when the owner can collapse", async () => {
    const onCollapse = vi.fn();
    const { user } = await mount(200, { onCollapse }).rendered;
    handle().focus();

    await user.keyboard("{Enter}");

    expect(onCollapse).toHaveBeenCalledTimes(1);
  });

  it("double-click resets", async () => {
    const onReset = vi.fn();
    await mount(200, { onReset }).rendered;

    fireEvent.doubleClick(handle());

    expect(onReset).toHaveBeenCalledTimes(1);
  });

  it("follows a drag from the value it had when pressed, clamped, marked as dragging meanwhile", async () => {
    const { changes, rendered } = mount(200);
    await rendered;

    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientX: 500 });
    expect(handle()).toHaveAttribute("data-dragging");
    expect(document.body.style.cursor).toBe("col-resize");
    fireEvent.pointerMove(handle(), { pointerId: 1, clientX: 550 });
    expect(handle()).toHaveAttribute("aria-valuenow", "250");
    fireEvent.pointerMove(handle(), { pointerId: 1, clientX: 900 });
    expect(handle()).toHaveAttribute("aria-valuenow", "400");
    fireEvent.pointerUp(handle(), { pointerId: 1, clientX: 900 });

    expect(changes).toHaveBeenLastCalledWith(400);
    expect(handle()).not.toHaveAttribute("data-dragging");
    expect(document.body.style.cursor).toBe("");
  });

  it("reversed, a drag towards the end makes the value smaller", async () => {
    await mount(200, { reverse: true }).rendered;

    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientX: 500 });
    fireEvent.pointerMove(handle(), { pointerId: 1, clientX: 530 });

    expect(handle()).toHaveAttribute("aria-valuenow", "170");
  });

  it("hands the drag to the owner when it wants it: start value, offset, delta and position", async () => {
    const onDragResize = vi.fn<(drag: ResizeDrag) => void>();
    const { changes, rendered } = mount(200, { orientation: "horizontal", onDragResize });
    await rendered;

    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientY: 300 });
    fireEvent.pointerMove(handle(), { pointerId: 1, clientY: 320 });
    fireEvent.pointerMove(handle(), { pointerId: 1, clientY: 310 });

    expect(onDragResize.mock.calls).toEqual([
      [{ startValue: 200, offset: 20, delta: 20, position: 320 }],
      [{ startValue: 200, offset: 10, delta: -10, position: 310 }],
    ]);
    expect(changes).not.toHaveBeenCalled();
  });

  it("tells the start of a press, and a press released where it began from a drag", async () => {
    const onDragStart = vi.fn();
    const onPress = vi.fn();
    await mount(200, { onDragStart, onPress }).rendered;

    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientX: 500 });
    expect(onDragStart).toHaveBeenCalledTimes(1);
    fireEvent.pointerMove(handle(), { pointerId: 1, clientX: 502 });
    fireEvent.pointerUp(handle(), { pointerId: 1, clientX: 502 });
    expect(onPress).toHaveBeenCalledTimes(1);

    // Dragged away and back: a drag, not a press.
    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientX: 500 });
    fireEvent.pointerMove(handle(), { pointerId: 1, clientX: 530 });
    fireEvent.pointerMove(handle(), { pointerId: 1, clientX: 500 });
    fireEvent.pointerUp(handle(), { pointerId: 1, clientX: 500 });
    // Cancelled: neither.
    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientX: 500 });
    fireEvent.pointerCancel(handle(), { pointerId: 1, clientX: 500 });
    expect(onPress).toHaveBeenCalledTimes(1);
  });

  it("ignores other buttons and other pointers", async () => {
    const { changes, rendered } = mount(200);
    await rendered;

    fireEvent.pointerDown(handle(), { button: 2, pointerId: 1, clientX: 500 });
    fireEvent.pointerMove(handle(), { pointerId: 1, clientX: 550 });
    expect(handle()).not.toHaveAttribute("data-dragging");

    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientX: 500 });
    fireEvent.pointerMove(handle(), { pointerId: 2, clientX: 550 });
    fireEvent.pointerUp(handle(), { pointerId: 2, clientX: 550 });

    expect(changes).not.toHaveBeenCalled();
    expect(handle()).toHaveAttribute("data-dragging");
  });

  it("a cancelled drag (pointercancel) stops dragging and stops following the pointer", async () => {
    const { changes, rendered } = mount(200);
    await rendered;

    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientX: 500 });
    fireEvent.pointerCancel(handle(), { pointerId: 1 });
    fireEvent.pointerMove(handle(), { pointerId: 1, clientX: 550 });

    expect(handle()).not.toHaveAttribute("data-dragging");
    expect(document.body.style.cursor).toBe("");
    expect(changes).not.toHaveBeenCalled();
  });

  it("losing the pointer capture ends the drag", async () => {
    const { changes, rendered } = mount(200);
    await rendered;

    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientX: 500 });
    fireEvent.lostPointerCapture(handle(), { pointerId: 1 });
    fireEvent.pointerMove(handle(), { pointerId: 1, clientX: 550 });

    expect(handle()).not.toHaveAttribute("data-dragging");
    expect(changes).not.toHaveBeenCalled();
  });

  it("unmounting mid-drag gives the window its cursor back", async () => {
    const { view } = await mount(200).rendered;

    fireEvent.pointerDown(handle(), { button: 0, pointerId: 1, clientX: 500 });
    expect(document.body.style.cursor).toBe("col-resize");
    view.unmount();

    expect(document.body.style.cursor).toBe("");
    expect(document.body.style.userSelect).toBe("");
  });

  it("an unknown maximum (not measured yet) is left out instead of announced as infinite", async () => {
    await mount(200, { max: Number.POSITIVE_INFINITY }).rendered;

    expect(handle()).not.toHaveAttribute("aria-valuemax");
  });
});
