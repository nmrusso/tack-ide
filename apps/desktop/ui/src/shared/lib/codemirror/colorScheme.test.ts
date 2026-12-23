import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { showColorScheme } from "../colorScheme";
import { followColorScheme } from "./colorScheme";

let view: EditorView | undefined;

afterEach(() => {
  view?.destroy();
  view = undefined;
});

const isDark = (editor: EditorView) => editor.state.facet(EditorView.darkTheme);
const settled = () => new Promise<void>((done) => { queueMicrotask(done); });

describe("an editor and the page's color scheme (S19)", () => {
  it("changes with it while open, keeping its text and its place", () => {
    const extensions = followColorScheme((scheme) => EditorView.editorAttributes.of({ "data-colors": scheme }));
    view = new EditorView({ state: EditorState.create({ doc: "one\ntwo", extensions }), parent: document.body });
    const { dom } = view;
    view.dispatch({ changes: { from: 0, insert: "edited " }, selection: { anchor: 5 } });
    expect([isDark(view), dom.dataset.colors]).toEqual([true, "dark"]);

    showColorScheme("light");
    expect([isDark(view), dom.dataset.colors]).toEqual([false, "light"]);
    expect(view.dom).toBe(dom);
    expect(view.state.doc.toString()).toBe("edited one\ntwo");
    expect(view.state.selection.main.anchor).toBe(5);

    showColorScheme("dark");
    expect([isDark(view), dom.dataset.colors]).toEqual([true, "dark"]);
  });

  it("starts in the scheme shown when it opens, though its extensions were made in another", async () => {
    const extensions = followColorScheme();
    showColorScheme("light");
    view = new EditorView({ state: EditorState.create({ extensions }), parent: document.body });
    await settled();
    expect(isDark(view)).toBe(false);
  });

  it("follows nothing once closed", () => {
    const closed = new EditorView({ state: EditorState.create({ extensions: followColorScheme() }) });
    closed.destroy();
    showColorScheme("light");
    expect(isDark(closed)).toBe(true);
  });
});
