import { describe, expect, it } from "vitest";
import { fileUri, pathFromUri } from "./documentUri";

describe("document URIs", () => {
  it("turns an absolute path into a file URI and back", () => {
    expect(fileUri("/work/app/src/main.ts")).toBe("file:///work/app/src/main.ts");
    expect(fileUri("/work/my app/#1.ts")).toBe("file:///work/my%20app/%231.ts");
    expect(pathFromUri("file:///work/my%20app/%231.ts")).toBe("/work/my app/#1.ts");
  });

  it("has no path for other schemes or broken escapes", () => {
    expect(pathFromUri("untitled:Untitled-1")).toBeNull();
    expect(pathFromUri("file:///bad%E0")).toBeNull();
  });
});
