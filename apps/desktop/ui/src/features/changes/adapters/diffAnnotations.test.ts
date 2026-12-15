import { EditorView } from "@codemirror/view";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { installCodeMirrorDomStubs } from "@/shared/testing/codeMirrorDom";
import type { DiffAnnotations } from "../domain/types";
import { createDiffEditor, type DiffEditor } from "./diffEditorFactory";

const ORIGINAL = ["one", "two", "three", "four", "five"].join("\n");
const MODIFIED = ["one", "TWO", "three", "four", "five", "six"].join("\n");

let editor: DiffEditor | undefined;
let parent: HTMLElement;

beforeAll(() => {
  installCodeMirrorDomStubs();
});

afterEach(() => {
  editor?.destroy();
  editor = undefined;
  parent.remove();
});

function annotations(overrides: Partial<DiffAnnotations> = {}): DiffAnnotations {
  return { pickable: ["old", "new"], pickLabel: "Comment", onPick: vi.fn(), onBlockHost: vi.fn(), ...overrides };
}

function create(mode: "split" | "unified", config: DiffAnnotations) {
  parent = document.createElement("div");
  document.body.append(parent);
  editor = createDiffEditor({ parent, original: ORIGINAL, modified: MODIFIED, mode, fileName: "a.txt", annotations: config });
  return editor;
}

/** The editor view at `index` (split: 0 = old, 1 = new). */
function viewAt(index: number): EditorView {
  const dom = parent.querySelectorAll<HTMLElement>(".cm-editor")[index];
  const view = dom ? EditorView.findFromDOM(dom) : null;
  if (!view) throw new Error(`no editor ${index}`);
  return view;
}

/** The "+" of `line` (1-based) in the editor at `index` (split: 0 = old, 1 = new). */
function pickCell(index: number, line: number): HTMLElement {
  const editors = parent.querySelectorAll(".cm-editor");
  const cell = editors[index]?.querySelector<HTMLElement>(`.cm-pick-gutter .cm-pick-add[data-line="${line}"]`);
  if (!cell) throw new Error(`no "+" for line ${line}`);
  return cell;
}

function press(target: HTMLElement, init: MouseEventInit = {}) {
  target.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, button: 0, ...init }));
  window.dispatchEvent(new MouseEvent("mouseup", { bubbles: true, button: 0, ...init }));
}

describe("diff annotations", () => {
  it("picks a line of either side from its gutter, with its text", () => {
    const config = annotations();
    create("split", config);

    press(pickCell(1, 2));
    press(pickCell(0, 3));

    expect(config.onPick).toHaveBeenNthCalledWith(1, { side: "new", startLine: 2, endLine: 2, snippet: "TWO" });
    expect(config.onPick).toHaveBeenNthCalledWith(2, { side: "old", startLine: 3, endLine: 3, snippet: "three" });
  });

  it("offers no gutter on a side that takes no comments", () => {
    create("split", annotations({ pickable: ["new"] }));

    const [oldSide, newSide] = parent.querySelectorAll(".cm-editor");
    expect(oldSide?.querySelector(".cm-pick-gutter")).toBeNull();
    expect(newSide?.querySelector(".cm-pick-gutter")).not.toBeNull();
  });

  it("picks the selected lines when the gutter is clicked inside the selection", () => {
    const config = annotations();
    const diff = create("unified", config);
    const view = viewAt(0);
    view.dispatch({ selection: { anchor: view.state.doc.line(2).from, head: view.state.doc.line(4).to } });

    press(pickCell(0, 3));

    expect(config.onPick).toHaveBeenCalledWith({ side: "new", startLine: 2, endLine: 4, snippet: "TWO\nthree\nfour" });
    expect(diff.pickAtCursor()).toEqual({ side: "new", startLine: 2, endLine: 4, snippet: "TWO\nthree\nfour" });
  });

  it("picks the cursor's line from the keyboard", () => {
    const diff = create("split", annotations());
    diff.focus();

    expect(diff.pickAtCursor()).toEqual({ side: "new", startLine: 1, endLine: 1, snippet: "one" });
  });

  it("shows blocks under their line and hands their DOM out, and takes them back when gone", () => {
    const config = annotations();
    const diff = create("split", config);

    diff.setBlocks([
      { key: "new:2", side: "new", line: 2, from: 1 },
      { key: "old:3", side: "old", line: 3, from: 3 },
    ]);

    const hosts = new Map(vi.mocked(config.onBlockHost).mock.calls.filter(([, el]) => el !== null));
    expect([...hosts.keys()].sort()).toEqual(["new:2", "old:3"]);
    expect(hosts.get("new:2")?.closest(".cm-editor")).toBe(parent.querySelectorAll(".cm-editor")[1]);
    // The commented lines are marked.
    expect(parent.querySelectorAll(".cm-editor")[1]?.querySelectorAll(".cm-commented-line")).toHaveLength(2);

    diff.setBlocks([{ key: "new:2", side: "new", line: 2, from: 2 }]);
    expect(config.onBlockHost).toHaveBeenCalledWith("old:3", null);
    expect(config.onBlockHost).not.toHaveBeenCalledWith("new:2", null);
  });

  it("ignores old-side blocks in the unified layout (the old lines are not lines there)", () => {
    const config = annotations();
    const diff = create("unified", config);

    diff.setBlocks([{ key: "old:1", side: "old", line: 1, from: 1 }]);

    expect(config.onBlockHost).not.toHaveBeenCalled();
  });

  it("moves to a line and focuses it", () => {
    const diff = create("split", annotations());

    diff.revealLine("old", 4);

    const view = viewAt(0);
    expect(view.state.doc.lineAt(view.state.selection.main.head).number).toBe(4);
    expect(view.hasFocus).toBe(true);
  });
});
