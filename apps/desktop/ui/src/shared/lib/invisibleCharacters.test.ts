import { describe, expect, it } from "vitest";
import { toVisible, visibleParts } from "./invisibleCharacters";

describe("invisible characters", () => {
  it("splits a text at what does not show: bidirectional, zero-width, tags and control characters", () => {
    expect(visibleParts("rm \u202Etxt.\u200B\u{E0041}")).toEqual([
      { text: "rm ", hidden: false },
      { text: "U+202E", hidden: true },
      { text: "txt.", hidden: false },
      { text: "U+200B", hidden: true },
      { text: "U+E0041", hidden: true },
    ]);
    expect(toVisible("a\u2066b\uFEFFc\u001B[2Kd\re\u0085")).toBe("aU+2066bU+FEFFcU+001B[2KdU+000DeU+0085");
  });

  it("leaves what shows as it is, line breaks, tabs, accents and emoji included", () => {
    const text = "a\n\tb é 漢 ✔\uFE0F 🦀 עברית";
    expect(visibleParts(text)).toEqual([{ text, hidden: false }]);
    expect(toVisible(text)).toBe(text);
    expect(toVisible("")).toBe("");
  });
});
