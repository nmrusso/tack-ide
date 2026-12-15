import { describe, expect, it } from "vitest";
import { getShortcut, sessionSlotShortcut } from "./registry";

describe("sessionSlotShortcut", () => {
  it("names the go-to shortcut of the first nine sessions", () => {
    expect(sessionSlotShortcut(0)).toBe("session.goTo1");
    expect(sessionSlotShortcut(8)).toBe("session.goTo9");
    const id = sessionSlotShortcut(3);
    expect(id === null ? null : getShortcut(id).labelValues).toEqual({ index: 4 });
  });

  it("has none past the ninth, before the first or between slots", () => {
    expect(sessionSlotShortcut(9)).toBeNull();
    expect(sessionSlotShortcut(-1)).toBeNull();
    expect(sessionSlotShortcut(1.5)).toBeNull();
  });
});
