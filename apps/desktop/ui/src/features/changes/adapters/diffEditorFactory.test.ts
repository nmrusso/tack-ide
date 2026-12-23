import { afterEach, describe, expect, it, vi } from "vitest";
import { showColorScheme } from "@/shared/lib/colorScheme";
import { createDiffEditor, type DiffEditor } from "./diffEditorFactory";

const lines = (n: number, change: Record<number, string> = {}) =>
  Array.from({ length: n }, (_, i) => change[i] ?? `line ${i}`).join("\n");

let editor: DiffEditor | undefined;
let parent: HTMLElement;

afterEach(() => {
  editor?.destroy();
  editor = undefined;
  parent.remove();
});

function create(mode: "split" | "unified", original: string, modified: string) {
  parent = document.createElement("div");
  document.body.append(parent);
  editor = createDiffEditor({ parent, original, modified, mode, fileName: "notes.txt" });
  return editor;
}

describe("CodeMirror diff editor", () => {
  it.each(["split", "unified"] as const)("renders a %s diff with hunks to move between", (mode) => {
    const diff = create(mode, lines(40), lines(40, { 3: "changed", 30: "changed too" }));

    expect(parent.querySelector(".cm-editor")).not.toBeNull();
    expect(diff.nextHunk()).toBe(true);
    expect(diff.previousHunk()).toBe(true);
  });

  it("has no hunk to move to when both sides are equal", () => {
    const diff = create("split", lines(5), lines(5));

    expect(diff.nextHunk()).toBe(false);
    expect(diff.previousHunk()).toBe(false);
  });

  it.each(["split", "unified"] as const)("restyles an open %s diff with the page's theme, the same editors in place (S19)", async (mode) => {
    parent = document.createElement("div");
    document.body.append(parent);
    editor = createDiffEditor({ parent, original: "const a = 1;", modified: "const a = 2;", mode, fileName: "a.js" });
    await vi.waitFor(() => {
      // Its language has loaded: every side colors the keyword.
      const keywords = [...parent.querySelectorAll(".cm-line span[class]")].filter((span) => span.textContent === "const");
      expect(keywords.length).toBeGreaterThanOrEqual(mode === "split" ? 2 : 1);
    });
    const editors = [...parent.querySelectorAll(".cm-editor")];
    const dark = editors.map((element) => element.className);
    // The app's own code colors (`tok-*`, tokens.css) are the light theme's; dark keeps One Dark's.
    expect(parent.querySelector(".tok-keyword")).toBeNull();

    showColorScheme("light");
    expect([...parent.querySelectorAll(".cm-editor")]).toEqual(editors);
    editors.forEach((element, index) => {
      expect(element.className).not.toBe(dark[index]);
    });
    expect(parent.querySelector(".tok-keyword")).not.toBeNull();

    showColorScheme("dark");
    expect(editors.map((element) => element.className)).toEqual(dark);
    expect(parent.querySelector(".tok-keyword")).toBeNull();
  });

  it("removes its editors when destroyed", () => {
    const diff = create("split", "a", "b");
    diff.destroy();

    expect(parent.querySelector(".cm-editor")).toBeNull();
  });
});
