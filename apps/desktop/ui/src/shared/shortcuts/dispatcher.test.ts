import { renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  attachShortcutDispatcher,
  dispatchShortcut,
  hasShortcutHandler,
  registerShortcutHandler,
  runShortcut,
  resetShortcutHandlers,
  resetShortcutOverrides,
  setShortcutOverrides,
  useShortcutDispatcher,
  useShortcutHandler,
} from "./index";

const keydown = (key: string, mods: KeyboardEventInit = {}) =>
  new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...mods });

const ctrlShiftO = () => keydown("O", { ctrlKey: true, shiftKey: true });

let detach: (() => void) | undefined;

beforeEach(() => {
  resetShortcutHandlers();
});

afterEach(() => {
  resetShortcutOverrides();
  detach?.();
  detach = undefined;
});

describe("shortcut dispatcher", () => {
  it("runs the handler registered for the shortcut a keydown matches and claims the event", () => {
    const handler = vi.fn();
    registerShortcutHandler("project.open", handler);
    detach = attachShortcutDispatcher();

    const event = ctrlShiftO();
    window.dispatchEvent(event);

    expect(handler).toHaveBeenCalledTimes(1);
    expect(handler).toHaveBeenCalledWith(event);
    expect(event.defaultPrevented).toBe(true);
  });

  it("leaves alone keys with no handler, non-global shortcuts and terminal keys", () => {
    const handler = vi.fn();
    registerShortcutHandler("project.open", handler);

    for (const event of [
      keydown("T", { ctrlKey: true, shiftKey: true }), // global, but nobody handles it yet
      keydown("s", { ctrlKey: true }), // editor scope
      keydown("Escape"), // panel scope
      keydown("c", { ctrlKey: true }),
      keydown("o", { ctrlKey: true }),
    ]) {
      expect(dispatchShortcut(event)).toBe(false);
      expect(event.defaultPrevented).toBe(false);
    }
    expect(handler).not.toHaveBeenCalled();
  });

  it("only reacts to keydown", () => {
    const handler = vi.fn();
    registerShortcutHandler("project.open", handler);

    const keyup = new KeyboardEvent("keyup", { key: "O", ctrlKey: true, shiftKey: true });
    expect(dispatchShortcut(keyup)).toBe(false);
    expect(handler).not.toHaveBeenCalled();
  });

  it("handles an event once even when the terminal dispatches it and it then bubbles to the window", () => {
    const handler = vi.fn();
    registerShortcutHandler("project.open", handler);
    detach = attachShortcutDispatcher();

    const event = ctrlShiftO();
    expect(dispatchShortcut(event)).toBe(true);
    document.body.dispatchEvent(event);

    expect(handler).toHaveBeenCalledTimes(1);
  });

  it("gives the shortcut to the latest registration and back to the previous one when it leaves", () => {
    const first = vi.fn();
    const second = vi.fn();
    registerShortcutHandler("project.open", first);
    const unregister = registerShortcutHandler("project.open", second);

    dispatchShortcut(ctrlShiftO());
    unregister();
    dispatchShortcut(ctrlShiftO());

    expect(second).toHaveBeenCalledTimes(1);
    expect(first).toHaveBeenCalledTimes(1);
  });

  it("matches each shortcut by its own keys (Alt+3 is not Alt+4)", () => {
    const goTo3 = vi.fn();
    registerShortcutHandler("session.goTo3", goTo3);

    expect(dispatchShortcut(keydown("3", { altKey: true }))).toBe(true);
    expect(dispatchShortcut(keydown("4", { altKey: true }))).toBe(false);
    expect(goTo3).toHaveBeenCalledTimes(1);
  });

  it("dispatches by the user's binding once overridden, not by the default", () => {
    const handler = vi.fn();
    registerShortcutHandler("project.open", handler);
    setShortcutOverrides({ "project.open": ["Ctrl+Shift+Y"] });

    expect(dispatchShortcut(ctrlShiftO())).toBe(false);
    expect(dispatchShortcut(keydown("Y", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(handler).toHaveBeenCalledTimes(1);
  });

  it("stops listening once detached", () => {
    const handler = vi.fn();
    registerShortcutHandler("project.open", handler);
    const stop = attachShortcutDispatcher();
    stop();

    window.dispatchEvent(ctrlShiftO());

    expect(handler).not.toHaveBeenCalled();
  });
});

describe("shortcut hooks", () => {
  it("attaches the dispatcher for as long as the app is mounted", () => {
    const handler = vi.fn();
    registerShortcutHandler("project.open", handler);
    const { unmount } = renderHook(() => {
      useShortcutDispatcher();
    });

    window.dispatchEvent(ctrlShiftO());
    unmount();
    window.dispatchEvent(ctrlShiftO());

    expect(handler).toHaveBeenCalledTimes(1);
  });

  it("registers a handler while mounted, always calling its latest version", () => {
    const first = vi.fn();
    const latest = vi.fn();
    const { rerender, unmount } = renderHook(
      ({ handler }: { handler: () => void }) => {
        useShortcutHandler("project.open", handler);
      },
      { initialProps: { handler: first } },
    );
    rerender({ handler: latest });

    expect(dispatchShortcut(ctrlShiftO())).toBe(true);
    unmount();
    expect(dispatchShortcut(ctrlShiftO())).toBe(false);

    expect(first).not.toHaveBeenCalled();
    expect(latest).toHaveBeenCalledTimes(1);
  });

  it("does not register while disabled", () => {
    const handler = vi.fn();
    renderHook(() => {
      useShortcutHandler("project.open", handler, { enabled: false });
    });

    expect(dispatchShortcut(ctrlShiftO())).toBe(false);
  });
});

describe("shortcut dispatcher: events already handled, and text editing", () => {
  const ctrlShiftArrow = (key: string) => keydown(key, { ctrlKey: true, shiftKey: true });

  it("leaves alone an event something already handled", () => {
    const handler = vi.fn();
    registerShortcutHandler("project.open", handler);
    detach = attachShortcutDispatcher();
    const event = ctrlShiftO();
    event.preventDefault();

    window.dispatchEvent(event);

    expect(handler).not.toHaveBeenCalled();
  });

  it("gives Ctrl+Shift+Arrow to inputs, rename fields and editors instead of moving between panes", () => {
    const handler = vi.fn();
    registerShortcutHandler("pane.focusRight", handler);
    detach = attachShortcutDispatcher();
    const input = document.createElement("input");
    const editor = document.createElement("div");
    editor.setAttribute("contenteditable", "true");
    const line = document.createElement("span");
    editor.append(line);
    document.body.append(input, editor);

    for (const target of [input, editor, line]) {
      const event = ctrlShiftArrow("ArrowRight");
      target.dispatchEvent(event);
      expect(event.defaultPrevented).toBe(false);
    }

    expect(handler).not.toHaveBeenCalled();
    input.remove();
    editor.remove();
  });

  it("still moves between panes from the terminal and from anything else", () => {
    const handler = vi.fn();
    registerShortcutHandler("pane.focusRight", handler);
    detach = attachShortcutDispatcher();
    const terminal = document.createElement("div");
    terminal.className = "xterm";
    const textarea = document.createElement("textarea");
    terminal.append(textarea);
    document.body.append(terminal);

    textarea.dispatchEvent(ctrlShiftArrow("ArrowRight"));
    document.body.dispatchEvent(ctrlShiftArrow("ArrowRight"));

    expect(handler).toHaveBeenCalledTimes(2);
    terminal.remove();
  });

  it("closes one session per press: keys still down close no other, other shortcuts do repeat", () => {
    const close = vi.fn();
    const next = vi.fn();
    registerShortcutHandler("session.close", close);
    registerShortcutHandler("session.next", next);
    detach = attachShortcutDispatcher();
    const closeKeys = { code: "KeyW", ctrlKey: true, shiftKey: true };

    document.body.dispatchEvent(keydown("W", closeKeys));
    const held = keydown("W", { ...closeKeys, repeat: true });
    document.body.dispatchEvent(held);
    document.body.dispatchEvent(keydown("W", closeKeys));
    expect(close).toHaveBeenCalledTimes(1);
    expect(held.defaultPrevented).toBe(true);

    document.body.dispatchEvent(new KeyboardEvent("keyup", { key: "w", code: "KeyW", bubbles: true }));
    document.body.dispatchEvent(keydown("W", closeKeys));
    expect(close).toHaveBeenCalledTimes(2);

    document.body.dispatchEvent(keydown("Tab", { ctrlKey: true }));
    document.body.dispatchEvent(keydown("Tab", { ctrlKey: true, repeat: true }));
    expect(next).toHaveBeenCalledTimes(2);
  });

  it("other global shortcuts work from text fields too", () => {
    const handler = vi.fn();
    registerShortcutHandler("project.open", handler);
    detach = attachShortcutDispatcher();
    const input = document.createElement("input");
    document.body.append(input);

    input.dispatchEvent(ctrlShiftO());

    expect(handler).toHaveBeenCalledTimes(1);
    input.remove();
  });

  it("runs an action without its keys (the palette): the latest handler, and says whether anyone handled it", () => {
    const first = vi.fn();
    const latest = vi.fn();
    registerShortcutHandler("plans.index", first);
    const release = registerShortcutHandler("plans.index", latest);

    expect(hasShortcutHandler("plans.index")).toBe(true);
    expect(runShortcut("plans.index")).toBe(true);
    expect(latest).toHaveBeenCalledTimes(1);
    expect(first).not.toHaveBeenCalled();

    release();
    expect(hasShortcutHandler("session.new")).toBe(false);
    expect(runShortcut("session.new")).toBe(false);
  });
});
