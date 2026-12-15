import { describe, expect, it } from "vitest";
import { baseName, isInside, joinPath, parentOf, relativeTo, renamedPath } from "./paths";

describe("baseName", () => {
  it.each([
    ["/home/me/app/src/main.ts", "main.ts"],
    ["/home/me/app", "app"],
    ["/home/me/app/", "app"],
    ["/home/me/app//", "app"],
    ["main.ts", "main.ts"],
    ["/", ""],
  ])("%s → %s", (path, name) => {
    expect(baseName(path)).toBe(name);
  });
});

describe("parentOf", () => {
  it.each([
    ["/home/me/app/main.ts", "/home/me/app"],
    ["/home/me/app/", "/home/me"],
    ["/main.ts", "/"],
    ["/", "/"],
  ])("%s → %s", (path, parent) => {
    expect(parentOf(path)).toBe(parent);
  });
});

describe("joinPath", () => {
  it("resolves a relative path against the base and folds `.` and `..`", () => {
    expect(joinPath("/app/docs", "../src/./main.ts")).toBe("/app/src/main.ts");
  });

  it("keeps an absolute path", () => {
    expect(joinPath("/app/docs", "/etc/hosts")).toBe("/etc/hosts");
  });
});

describe("isInside", () => {
  it.each([
    ["/app", "/app", true],
    ["/app", "/app/src/main.ts", true],
    ["/app/", "/app/src/main.ts", true],
    ["/app/", "/app", true],
    ["/app", "/app/", true],
    ["/app", "/app-old/main.ts", false],
    ["/app/", "/app-old", false],
    ["/app/src", "/app", false],
    ["/", "/anything", true],
  ])("isInside(%s, %s) is %s", (root, path, inside) => {
    expect(isInside(root, path)).toBe(inside);
  });
});

describe("relativeTo", () => {
  it.each([
    ["/app", "/app/src/main.ts", "src/main.ts"],
    ["/app/", "/app/src/main.ts", "src/main.ts"],
    ["/app", "/app", "."],
    ["/app/", "/app", "."],
    ["/app", "/app-old/main.ts", "/app-old/main.ts"],
    ["/", "/etc/hosts", "etc/hosts"],
  ])("relativeTo(%s, %s) is %s", (root, path, relative) => {
    expect(relativeTo(root, path)).toBe(relative);
  });
});

describe("renamedPath", () => {
  it("follows a rename of the path or one of its folders", () => {
    expect(renamedPath("/app/a.ts", "/app/a.ts", "/app/b.ts")).toBe("/app/b.ts");
    expect(renamedPath("/app/src/a.ts", "/app/src", "/app/lib")).toBe("/app/lib/a.ts");
    expect(renamedPath("/app/srcx/a.ts", "/app/src", "/app/lib")).toBeNull();
  });
});
