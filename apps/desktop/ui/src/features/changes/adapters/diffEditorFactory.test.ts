import { afterEach, describe, expect, it } from "vitest";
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

  it("removes its editors when destroyed", () => {
    const diff = create("split", "a", "b");
    diff.destroy();

    expect(parent.querySelector(".cm-editor")).toBeNull();
  });
});
