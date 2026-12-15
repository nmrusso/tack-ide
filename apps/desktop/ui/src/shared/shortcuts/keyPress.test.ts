import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keydown } from "@/shared/testing/settle";
import { attachShortcutDispatcher } from "./dispatcher";
import { isFreshPress, isHeldFromElsewhere } from "./keyPress";

let detach: () => void;
let first: HTMLElement;
let second: HTMLElement;

beforeEach(() => {
  detach = attachShortcutDispatcher();
  first = document.body.appendChild(document.createElement("button"));
  second = document.body.appendChild(document.createElement("button"));
});

afterEach(() => {
  detach();
  document.body.replaceChildren();
});

const down = (target: HTMLElement, init: KeyboardEventInit = {}) => {
  const event = keydown("a", { code: "KeyA", ...init });
  target.dispatchEvent(event);
  return event;
};
const up = (target: HTMLElement, init: KeyboardEventInit = {}) =>
  target.dispatchEvent(new KeyboardEvent("keyup", { key: "a", code: "KeyA", bubbles: true, ...init }));

describe("key presses", () => {
  it("is fresh once until the key is released, whatever its modifiers or the repeat flag say", () => {
    expect(isFreshPress(down(first, { key: "A", ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(isFreshPress(down(first))).toBe(false);
    expect(isFreshPress(down(first, { code: "KeyD", key: "d" }))).toBe(true);
    up(first);
    expect(isFreshPress(down(first))).toBe(true);
    up(first);
    expect(isFreshPress(down(first, { repeat: true }))).toBe(false);
  });

  it("forgets the keys held when the window loses the keyboard (their release goes elsewhere)", () => {
    down(first);
    window.dispatchEvent(new FocusEvent("blur"));
    expect(isFreshPress(down(first))).toBe(true);
  });

  it("stays right with two dispatchers listening", () => {
    const detachSecond = attachShortcutDispatcher();
    expect(isFreshPress(down(first))).toBe(true);
    detachSecond();
  });

  it("tells a key held since another place had the keyboard from one held here", () => {
    expect(isHeldFromElsewhere(down(first))).toBe(false);
    expect(isHeldFromElsewhere(down(first, { repeat: true }))).toBe(false);
    expect(isHeldFromElsewhere(down(second, { repeat: true }))).toBe(true);
    up(second);
    expect(isHeldFromElsewhere(down(second))).toBe(false);
    expect(isHeldFromElsewhere(down(second, { repeat: true }))).toBe(false);
  });
});
