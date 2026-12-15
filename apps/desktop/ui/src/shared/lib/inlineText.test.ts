import { describe, expect, it } from "vitest";
import { plainInlineText } from "./inlineText";

describe("plainInlineText", () => {
  it("drops the marks and keeps the text", () => {
    expect(plainInlineText("Ship **fast**, *now* with `pnpm` ~~later~~ [docs](https://x.dev) ![logo](a.png)")).toBe(
      "Ship fast, now with pnpm later docs logo",
    );
  });
});
