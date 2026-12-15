import { describe, expect, it } from "vitest";
import { iconName } from "./iconName";

describe("icon by name", () => {
  it("prefers the exact file name, case-insensitive", () => {
    expect(iconName("package.json", "file")).toBe("nodejs");
    expect(iconName("Cargo.toml", "file")).toBe("rust");
    expect(iconName("README.md", "file")).toBe("readme");
    expect(iconName("Dockerfile", "file")).toBe("docker");
    expect(iconName(".gitignore", "file")).toBe("git");
  });

  it("then the longest known extension", () => {
    expect(iconName("button.test.tsx", "file")).toBe("test-jsx");
    expect(iconName("vite-env.d.ts", "file")).toBe("typescript-def");
    expect(iconName("main.ts", "file")).toBe("typescript");
    expect(iconName("lib.rs", "file")).toBe("rust");
    expect(iconName("schema.SQL", "file")).toBe("database");
  });

  it("falls back to the generic file", () => {
    expect(iconName("notes.unknownext", "file")).toBe("file");
    expect(iconName("NOEXT", "file")).toBe("file");
  });

  it("uses folder icons by name, open when expanded", () => {
    expect(iconName("src", "directory")).toBe("folder-src");
    expect(iconName("src", "directory", true)).toBe("folder-src-open");
    expect(iconName("node_modules", "directory")).toBe("folder-node");
    expect(iconName("whatever", "directory")).toBe("folder");
    expect(iconName("whatever", "directory", true)).toBe("folder-open");
  });
});
