import { describe, expect, it } from "vitest";
import { groupByFolder, splitPath } from "./filePaths";

describe("changed file paths", () => {
  it("split into the name and its folder", () => {
    expect(splitPath("src/a/b.ts")).toEqual({ folder: "src/a", name: "b.ts" });
    expect(splitPath("README.md")).toEqual({ folder: "", name: "README.md" });
  });

  it("group by folder, the root first, keeping each folder's order", () => {
    const groups = groupByFolder(["src/b.ts", "a.md", "docs/x.md", "src/a.ts"], (p) => p);
    expect(groups).toEqual([
      { folder: "", items: ["a.md"] },
      { folder: "docs", items: ["docs/x.md"] },
      { folder: "src", items: ["src/b.ts", "src/a.ts"] },
    ]);
  });
});
