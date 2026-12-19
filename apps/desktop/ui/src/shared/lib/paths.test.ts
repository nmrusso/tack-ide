import { beforeEach, describe, expect, it } from "vitest";
import {
  baseName,
  isAbsolutePath,
  isInside,
  isSamePath,
  joinPath,
  parentOf,
  pathKey,
  relativeTo,
  renamedPath,
  setPathStyle,
  trimmedPath,
} from "./paths";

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

describe("on Windows", () => {
  beforeEach(() => {
    setPathStyle("windows");
  });

  it("knows a drive's and a share's paths as absolute, and no other", () => {
    expect(isAbsolutePath("C:\\work\\app")).toBe(true);
    expect(isAbsolutePath("c:/work/app")).toBe(true);
    expect(isAbsolutePath("\\\\server\\share\\app")).toBe(true);
    expect(isAbsolutePath("\\work\\app")).toBe(false);
    expect(isAbsolutePath("C:work")).toBe(false);
    expect(isAbsolutePath("work\\app")).toBe(false);
  });

  it.each([
    ["C:\\work\\app\\src\\main.ts", "main.ts"],
    ["C:\\work\\app\\", "app"],
    ["C:/work/app/src/main.ts", "main.ts"],
    ["C:\\", ""],
  ])("baseName(%s) is %s", (path, name) => {
    expect(baseName(path)).toBe(name);
  });

  it.each([
    ["C:\\work\\app\\main.ts", "C:\\work\\app"],
    ["C:\\work\\", "C:\\"],
    ["C:\\work", "C:\\"],
    ["C:\\", "C:\\"],
    ["c:/work/app", "c:\\work"],
  ])("parentOf(%s) is %s", (path, parent) => {
    expect(parentOf(path)).toBe(parent);
  });

  it("joins with backslashes, a relative path from the backend `/`-separated", () => {
    expect(joinPath("C:\\work\\app", "src/ui/main.ts")).toBe("C:\\work\\app\\src\\ui\\main.ts");
    expect(joinPath("C:\\work\\app\\docs", "../src/./main.ts")).toBe("C:\\work\\app\\src\\main.ts");
    expect(joinPath("c:/work/app", "..\\..\\..\\x")).toBe("C:\\x");
    expect(joinPath("C:\\work\\app", "D:\\other\\x.ts")).toBe("D:\\other\\x.ts");
    expect(joinPath("\\\\server\\share\\app", "src/a.ts")).toBe("\\\\server\\share\\app\\src\\a.ts");
  });

  it.each([
    ["C:\\work\\app", "C:\\work\\app\\src\\main.ts", true],
    ["c:\\Work\\App", "C:\\work\\app\\src", true],
    ["C:/work/app/", "C:\\work\\app", true],
    ["C:\\work\\app", "C:\\work\\app-old\\x", false],
    ["C:\\work\\app", "D:\\work\\app", false],
    ["C:\\", "c:\\anything", true],
  ])("isInside(%s, %s) is %s", (root, path, inside) => {
    expect(isInside(root, path)).toBe(inside);
  });

  it("gives a relative path `/`-separated, whatever the case of the root", () => {
    expect(relativeTo("C:\\work\\app", "C:\\work\\app\\src\\main.ts")).toBe("src/main.ts");
    expect(relativeTo("c:\\WORK\\app\\", "C:\\work\\app\\src\\main.ts")).toBe("src/main.ts");
    expect(relativeTo("C:\\work\\app", "c:\\work\\APP")).toBe(".");
    expect(relativeTo("C:\\", "C:\\work\\a.ts")).toBe("work/a.ts");
    expect(relativeTo("C:\\work\\app", "C:\\work\\other.ts")).toBe("C:\\work\\other.ts");
  });

  it("names one file by every spelling of its path", () => {
    expect(isSamePath("C:\\Work\\App\\", "c:/work/app")).toBe(true);
    expect(isSamePath("C:\\work\\app", "C:\\work\\app2")).toBe(false);
    expect(pathKey("C:\\Work\\App\\")).toBe(pathKey("c:/work/app"));
    expect(trimmedPath("C:/work/app/")).toBe("C:\\work\\app");
    expect(trimmedPath("C:\\")).toBe("C:\\");
  });

  it("follows a rename whatever the case of the folder", () => {
    expect(renamedPath("C:\\app\\src\\a.ts", "c:\\APP\\src", "C:\\app\\lib")).toBe("C:\\app\\lib\\a.ts");
    expect(renamedPath("C:\\app\\a.ts", "c:/app/a.ts", "C:\\app\\b.ts")).toBe("C:\\app\\b.ts");
    expect(renamedPath("C:\\app\\srcx\\a.ts", "C:\\app\\src", "C:\\app\\lib")).toBeNull();
  });
});

describe("on Linux and macOS", () => {
  it("a backslash is part of a name and the case matters", () => {
    expect(baseName("/work/a\\b.ts")).toBe("a\\b.ts");
    expect(isSamePath("/Work/App", "/work/app")).toBe(false);
    expect(isInside("/work/app", "/work/App/x")).toBe(false);
  });
});
