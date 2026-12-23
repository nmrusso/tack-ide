import { describe, expect, it } from "vitest";
import { automaticSize, INTERFACE_SIZES, parseInterfaceSize, steppedSize } from "./interfaceSize";

describe("the automatic interface size (S16)", () => {
  it("goes by the monitor's height: 100 % below 1400, 125 % from 1400, 150 % from 2000", () => {
    const sizes = [768, 1080, 1399, 1400, 1440, 1999, 2000, 2160].map((height) => automaticSize({ height, scaleFactor: 1 }));
    expect(sizes).toEqual([100, 100, 100, 125, 125, 125, 150, 150]);
  });

  it("counts the system's own scaling once", () => {
    // A 4K laptop at 200 %, a 4K monitor at 150 %, a 5K one at 200 %.
    expect(automaticSize({ height: 2160, scaleFactor: 2 })).toBe(100);
    expect(automaticSize({ height: 2160, scaleFactor: 1.5 })).toBe(125);
    expect(automaticSize({ height: 2880, scaleFactor: 2 })).toBe(125);
  });

  it("is 100 % when the monitor is not known", () => {
    expect(automaticSize(null)).toBe(100);
    expect(automaticSize({ height: 2160, scaleFactor: 0 })).toBe(100);
  });
});

describe("a saved interface size (S1)", () => {
  it("is automatic when none was saved, and 100 % when it is not one of the sizes", () => {
    expect(parseInterfaceSize(undefined)).toBe("auto");
    expect(parseInterfaceSize("auto")).toBe("auto");
    expect(INTERFACE_SIZES.map(parseInterfaceSize)).toEqual(INTERFACE_SIZES);
    for (const damaged of [null, 0, 137, 1000, Number.NaN, "150", "huge", {}]) expect(parseInterfaceSize(damaged)).toBe(100);
  });
});

describe("a zoom step (S5)", () => {
  it("goes to the next size and stops at both ends", () => {
    expect(steppedSize(100, 1)).toBe(110);
    expect(steppedSize(125, -1)).toBe(110);
    expect(steppedSize(200, 1)).toBe(200);
    expect(steppedSize(80, -1)).toBe(80);
  });
});
