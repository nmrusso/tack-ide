import { describe, expect, it } from "vitest";
import { activeMention, completeMention, mentionsIn } from "./mentions";

describe("@ mentions", () => {
  it("finds the mention being typed at the caret", () => {
    expect(activeMention("explain @src/ma", 15)).toEqual({ start: 8, query: "src/ma" });
    expect(activeMention("@", 1)).toEqual({ start: 0, query: "" });
  });

  it("is no mention away from an @ word, or for an e-mail-like word", () => {
    expect(activeMention("explain this", 12)).toBeNull();
    expect(activeMention("@src/a.ts done", 14)).toBeNull();
    expect(activeMention("me@host", 7)).toBeNull();
  });

  it("completes the mention with the path and a space, caret after it", () => {
    const mention = { start: 8, query: "ma" };

    expect(completeMention("explain @ma and more", mention, 11, "src/main.ts")).toEqual({
      text: "explain @src/main.ts and more",
      caret: 21,
    });
    expect(completeMention("explain @ma", mention, 11, "src/main.ts")).toEqual({
      text: "explain @src/main.ts ",
      caret: 21,
    });
  });

  it("lists every mentioned path once, without trailing punctuation", () => {
    expect(mentionsIn("use @src/a.ts, like @lib/b.rs. Also @src/a.ts")).toEqual(["src/a.ts", "lib/b.rs"]);
    expect(mentionsIn("no mentions, me@host")).toEqual([]);
  });
});
