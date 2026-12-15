import type { EditorView } from "@codemirror/view";
import { act, screen, waitFor } from "@testing-library/react";
import { useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { installCodeMirrorDomStubs } from "@/shared/testing/codeMirrorDom";
import { renderApp } from "@/shared/testing/renderApp";
import { CodeView } from "./code-view";

beforeEach(() => {
  installCodeMirrorDomStubs();
});

describe("CodeView", () => {
  it("shows the document under its label, highlighted by the file's language", async () => {
    await renderApp(() => <CodeView doc={"const x = 1;\n"} docKey={1} fileName="main.ts" label="Editor main.ts" />);
    const content = screen.getByRole("textbox", { name: "Editor main.ts" });
    expect(content).toHaveTextContent("const x = 1;");
    await waitFor(() => {
      expect(content.querySelector(".tok-keyword")).toHaveTextContent("const");
    });
  });

  it("hands out its view, reports edits and releases the view when it ends", async () => {
    const onChange = vi.fn();
    const views: (EditorView | null)[] = [];
    const { view: rendered } = await renderApp(() => (
      <CodeView
        doc="a"
        docKey={1}
        fileName="notes.txt"
        label="Editor"
        onChange={onChange}
        onView={(view) => views.push(view)}
      />
    ));
    const live = views.at(-1);
    expect(live).toBeTruthy();

    act(() => {
      live?.dispatch({ changes: { from: 1, insert: "b" } });
    });
    expect(onChange).toHaveBeenLastCalledWith("ab");

    rendered.unmount();
    expect(views.at(-1)).toBeNull();
  });

  it("follows readOnly without losing the document", async () => {
    let setReadOnly: (value: boolean) => void = () => undefined;
    function Harness() {
      const [readOnly, set] = useState(false);
      setReadOnly = set;
      return <CodeView doc="text" docKey={1} fileName="a.txt" label="Editor" readOnly={readOnly} />;
    }
    await renderApp(Harness);
    const content = screen.getByRole("textbox", { name: "Editor" });
    expect(content).toHaveAttribute("contenteditable", "true");

    act(() => {
      setReadOnly(true);
    });
    expect(content).toHaveAttribute("contenteditable", "false");
    expect(content).toHaveTextContent("text");
  });
});
