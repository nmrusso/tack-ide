import { EditorSelection, EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { assistTargetOf } from "./assistTarget";

const DOC = ["one", "two", "three", "four", "five"].join("\n");

function stateWith(anchor: number, head = anchor): EditorState {
  return EditorState.create({ doc: DOC, selection: EditorSelection.single(anchor, head) });
}

describe("assist target", () => {
  it("takes the whole lines of a selection, 1-based and inclusive, with the code around them", () => {
    // "tw|o\nth|ree": lines 2–3, widened to whole lines.
    const state = stateWith(6, 10);

    const target = assistTargetOf(state, 1);

    expect(target.target).toEqual({ kind: "selection", startLine: 2, endLine: 3, text: "two\nthree" });
    expect(target.range).toEqual({ from: 4, to: 13 });
    expect(target.contextBefore).toBe("one\n");
    expect(target.contextAfter).toBe("\nfour");
  });

  it("leaves out the line a selection ends at the very start of", () => {
    // From the start of line 2 to the start of line 4.
    const state = stateWith(4, 14);

    expect(assistTargetOf(state).target).toEqual({ kind: "selection", startLine: 2, endLine: 3, text: "two\nthree" });
  });

  it("works with a backwards selection", () => {
    expect(assistTargetOf(stateWith(10, 6)).target).toMatchObject({ startLine: 2, endLine: 3 });
  });

  it("is the cursor's line and column with nothing selected, splitting the code there", () => {
    // "thr|ee"
    const state = stateWith(11);

    const target = assistTargetOf(state, 1);

    expect(target.target).toEqual({ kind: "cursor", line: 3, column: 4 });
    expect(target.range).toEqual({ from: 11, to: 11 });
    expect(target.contextBefore).toBe("two\nthr");
    expect(target.contextAfter).toBe("ee\nfour");
  });

  it("keeps the context to the given number of lines, and the whole file when it is short", () => {
    const state = stateWith(0);

    expect(assistTargetOf(state).contextAfter).toBe(DOC);
    expect(assistTargetOf(state).contextBefore).toBe("");
  });
});
