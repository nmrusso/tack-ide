import { describe, expect, it } from "vitest";
import { lineDiff } from "./lineDiff";

describe("lineDiff", () => {
  it("keeps the common lines and marks what was removed and added, in order", () => {
    expect(lineDiff("a\nb\nc", "a\nB\nc\nd")).toEqual([
      { kind: "context", text: "a" },
      { kind: "removed", text: "b" },
      { kind: "added", text: "B" },
      { kind: "context", text: "c" },
      { kind: "added", text: "d" },
    ]);
  });

  it("shows a pure insertion or deletion", () => {
    expect(lineDiff("", "x")).toEqual([{ kind: "added", text: "x" }]);
    expect(lineDiff("x", "")).toEqual([{ kind: "removed", text: "x" }]);
  });

  it("falls back to everything removed then added when the snippets are too big to align", () => {
    const old = Array.from({ length: 3000 }, (_, i) => `old ${i}`).join("\n");
    const lines = lineDiff(old, "new");
    expect(lines).toHaveLength(3001);
    expect(lines.at(-1)).toEqual({ kind: "added", text: "new" });
  });
});
