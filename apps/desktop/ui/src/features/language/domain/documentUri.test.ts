import { describe, expect, it } from "vitest";
import { setPathStyle } from "@/shared/lib/paths";
import { fileUri, pathFromUri, withEditorFileUris } from "./documentUri";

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

describe("document URIs on Windows", () => {
  it("writes a drive as VS Code does and reads it back however the server spells it", () => {
    setPathStyle("windows");
    expect(fileUri("C:\\work\\my app\\main.ts")).toBe("file:///c%3A/work/my%20app/main.ts");
    expect(pathFromUri("file:///c%3A/work/my%20app/main.ts")).toBe("C:\\work\\my app\\main.ts");
    expect(pathFromUri("file:///C:/work/main.ts")).toBe("C:\\work\\main.ts");
    expect(pathFromUri("file:///c:/work/main.ts")).toBe("C:\\work\\main.ts");
  });

  it("writes a share as the URI's host", () => {
    setPathStyle("windows");
    expect(fileUri("\\\\server\\share\\a b.ts")).toBe("file://server/share/a%20b.ts");
    expect(pathFromUri("file://server/share/a%20b.ts")).toBe("\\\\server\\share\\a b.ts");
  });

  it("rewrites the server's URIs as the editor opened them, keys included", () => {
    setPathStyle("windows");
    const message = JSON.stringify({
      method: "textDocument/publishDiagnostics",
      params: { uri: "file:///C:/work/main.ts", diagnostics: [], changes: { "file:///C:/work/a.ts": [] } },
    });
    expect(JSON.parse(withEditorFileUris(message))).toEqual({
      method: "textDocument/publishDiagnostics",
      params: { uri: "file:///c%3A/work/main.ts", diagnostics: [], changes: { "file:///c%3A/work/a.ts": [] } },
    });
  });

  it("leaves messages alone elsewhere", () => {
    const message = '{"uri":"file:///work/main.ts"}';
    expect(withEditorFileUris(message)).toBe(message);
  });
});
