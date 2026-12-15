import { describe, expect, it, vi } from "vitest";
import { announceSessionClosed, onSessionClosed } from "./sessionClosed";

describe("session-closed hook", () => {
  it("calls every listener with the closed session, until it unsubscribes", () => {
    const first = vi.fn();
    const second = vi.fn();
    const stopFirst = onSessionClosed(first);
    const stopSecond = onSessionClosed(second);

    announceSessionClosed("s-1");
    stopFirst();
    announceSessionClosed("s-2");
    stopSecond();

    expect(first.mock.calls).toEqual([["s-1"]]);
    expect(second.mock.calls).toEqual([["s-1"], ["s-2"]]);
  });

  it("a failing listener does not keep the others from forgetting", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const after = vi.fn();
    const stopBroken = onSessionClosed(() => {
      throw new Error("broken");
    });
    const stopAfter = onSessionClosed(after);

    announceSessionClosed("s-1");
    stopBroken();
    stopAfter();

    expect(after).toHaveBeenCalledWith("s-1");
    expect(warn).toHaveBeenCalled();
  });
});
