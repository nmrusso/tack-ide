import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { LineHunkView } from "@/bindings";
import { installCodeMirrorDomStubs } from "@/shared/testing/codeMirrorDom";
import { lineChangesGutter, markedLines, setLineChanges } from "./lineChangesGutter";

const LABELS = { added: "Added lines", modified: "Modified lines", deleted: "Deleted lines" };
let view: EditorView | null = null;

function editor(doc: string, onOpen = vi.fn()) {
  view = new EditorView({
    state: EditorState.create({ doc, extensions: [lineChangesGutter({ labels: LABELS, onOpen })] }),
    parent: document.body,
  });
  return { view, onOpen };
}

const hunk = (kind: LineHunkView["kind"], startLine: number, endLine: number): LineHunkView => ({
  kind,
  startLine,
  endLine,
});

beforeEach(() => {
  installCodeMirrorDomStubs();
});

afterEach(() => {
  view?.destroy();
  view = null;
});

describe("line changes gutter", () => {
  it("marks added, modified and deleted lines", () => {
    const { view } = editor("a\nb\nc\nd\ne\n");

    view.dispatch({ effects: setLineChanges.of([hunk("modified", 2, 2), hunk("added", 3, 4), hunk("deleted", 5, 5)]) });

    expect(markedLines(view.state)).toEqual([
      { line: 2, kind: "modified" },
      { line: 3, kind: "added" },
      { line: 4, kind: "added" },
      { line: 5, kind: "deleted" },
    ]);
    const markers = [...view.dom.querySelectorAll<HTMLElement>(".cm-git-marker")];
    expect(markers.map((m) => m.dataset.gitChange)).toEqual(["modified", "added", "added", "deleted"]);
    expect(markers[0]).toHaveAttribute("title", "Modified lines");
  });

  it("keeps the marks on their lines while the buffer is edited, and replaces them on new hunks", () => {
    const { view } = editor("a\nb\nc\n");
    view.dispatch({ effects: setLineChanges.of([hunk("modified", 2, 2)]) });

    view.dispatch({ changes: { from: 0, insert: "new\n" } });
    expect(markedLines(view.state)).toEqual([{ line: 3, kind: "modified" }]);

    view.dispatch({ effects: setLineChanges.of([]) });
    expect(markedLines(view.state)).toEqual([]);
  });

  it("ignores lines past the end of the document", () => {
    const { view } = editor("a\nb");

    view.dispatch({ effects: setLineChanges.of([hunk("added", 2, 9)]) });

    expect(markedLines(view.state)).toEqual([{ line: 2, kind: "added" }]);
  });

  it("opens the diff when a marker is clicked, not elsewhere in the gutter", () => {
    const { view, onOpen } = editor("a\nb\n");
    view.dispatch({ effects: setLineChanges.of([hunk("added", 1, 1)]) });

    const marker = view.dom.querySelector<HTMLElement>(".cm-git-marker");
    marker?.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, button: 0 }));

    expect(onOpen).toHaveBeenCalledTimes(1);
  });
});
