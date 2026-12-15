import { fireEvent, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { usePointerDrag, type PointerDragOptions } from "./usePointerDrag";

function setup(options: Partial<PointerDragOptions<string>> = {}) {
  const calls: string[] = [];
  const handlers: PointerDragOptions<string> = {
    onStart: vi.fn((item: string, event: PointerEvent) => {
      calls.push(`start ${item} ${event.clientX}`);
    }),
    onMove: vi.fn((item: string, event: PointerEvent) => {
      calls.push(`move ${item} ${event.clientX}`);
    }),
    onEnd: vi.fn((item: string, dropped: boolean) => {
      calls.push(`end ${item} ${dropped ? "dropped" : "cancelled"}`);
    }),
    onDrop: vi.fn((item: string, event: PointerEvent) => {
      calls.push(`drop ${item} ${event.clientX}`);
    }),
    ...options,
  };
  function Draggable() {
    const drag = usePointerDrag(handlers);
    return (
      <button
        type="button"
        onPointerDown={(event) => {
          drag.start(event, "item");
        }}
      >
        Item
      </button>
    );
  }
  return { calls, handlers, rendered: renderApp(Draggable) };
}

const item = () => screen.getByRole("button", { name: "Item" });

describe("usePointerDrag", () => {
  it("a press becomes a drag past the threshold; release drops it after the drag ended", async () => {
    const { calls, rendered } = setup();
    await rendered;

    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 13, clientY: 10 });
    expect(calls).toEqual([]);
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 20, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 30, clientY: 10 });
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 30, clientY: 10 });

    expect(calls).toEqual(["start item 20", "move item 20", "move item 30", "end item dropped", "drop item 30"]);
  });

  it("a press that does not travel is a click: no drag, nothing dropped", async () => {
    const { calls, rendered } = setup();
    await rendered;

    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 12, clientY: 11 });
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 12, clientY: 11 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 80, clientY: 80 });

    expect(calls).toEqual([]);
  });

  it("pointercancel ends the drag without dropping, and nothing follows the pointer afterwards", async () => {
    const { calls, rendered } = setup();
    await rendered;

    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 40, clientY: 10 });
    fireEvent.pointerCancel(window, { pointerId: 1 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 60, clientY: 10 });
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 60, clientY: 10 });

    expect(calls).toEqual(["start item 40", "move item 40", "end item cancelled"]);
  });

  it("Escape cancels a drag when asked to, and the key goes no further", async () => {
    const { calls, rendered } = setup({ cancelOnEscape: true });
    await rendered;
    const keys = vi.fn();
    document.body.addEventListener("keydown", keys);

    fireEvent.keyDown(document.body, { key: "Escape" });
    expect(keys).toHaveBeenCalledTimes(1);
    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 40, clientY: 10 });
    fireEvent.keyDown(document.body, { key: "Escape" });
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 40, clientY: 10 });
    document.body.removeEventListener("keydown", keys);

    expect(keys).toHaveBeenCalledTimes(1);
    expect(calls).toEqual(["start item 40", "move item 40", "end item cancelled"]);
  });

  it("Escape is left alone without the option", async () => {
    const { calls, rendered } = setup();
    await rendered;

    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 40, clientY: 10 });
    fireEvent.keyDown(window, { key: "Escape" });
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 40, clientY: 10 });

    expect(calls).toEqual(["start item 40", "move item 40", "end item dropped", "drop item 40"]);
  });

  it("follows only the pointer that pressed, and only the primary button starts", async () => {
    const { calls, rendered } = setup();
    await rendered;

    fireEvent.pointerDown(item(), { button: 2, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 40, clientY: 10 });
    expect(calls).toEqual([]);

    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 2, clientX: 40, clientY: 10 });
    fireEvent.pointerUp(window, { pointerId: 2, clientX: 40, clientY: 10 });
    expect(calls).toEqual([]);
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 10, clientY: 10 });
  });

  it("a new press ends the drag still going on", async () => {
    const { calls, rendered } = setup();
    await rendered;

    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 40, clientY: 10 });
    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });

    expect(calls).toEqual(["start item 40", "move item 40", "end item cancelled"]);
  });

  it("unmounting mid-drag ends it and stops listening", async () => {
    const { calls, rendered } = setup();
    const { view } = await rendered;

    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 40, clientY: 10 });
    view.unmount();
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 60, clientY: 10 });
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 60, clientY: 10 });

    expect(calls).toEqual(["start item 40", "move item 40", "end item cancelled"]);
  });

  it("uses the handlers of the latest render", async () => {
    const first = vi.fn();
    const { rendered, handlers } = setup({ onDrop: first });
    await rendered;
    const latest = vi.fn();
    handlers.onDrop = latest;

    // Same object mutated: the hook reads the handlers when the event comes, not when the press began.
    fireEvent.pointerDown(item(), { button: 0, pointerId: 1, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 40, clientY: 10 });
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 40, clientY: 10 });

    expect(first).not.toHaveBeenCalled();
    expect(latest).toHaveBeenCalledTimes(1);
  });
});
