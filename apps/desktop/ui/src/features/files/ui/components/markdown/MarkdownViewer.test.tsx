import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/files/adapters/filesApi";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { openExternal } from "@/shared/adapters/opener";
import { resetShortcutOverrides, setShortcutOverrides } from "@/shared/shortcuts";
import { installCodeMirrorDomStubs } from "@/shared/testing/codeMirrorDom";
import { MarkdownViewer } from "./MarkdownViewer";

vi.mock("@/shared/adapters/opener", () => ({ openExternal: vi.fn(() => Promise.resolve(true)) }));
vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return { isFilesCommandError: actual.isFilesCommandError, readFile: vi.fn(), writeFile: vi.fn() };
});

const ROOT = "/work/app";
const DOC = `${ROOT}/docs/guide.md`;

const SOURCE = [
  "# Guide",
  "",
  "| Name | Value |",
  "| ---- | ----- |",
  "| a    | 1     |",
  "",
  "- [x] done",
  "- [ ] todo",
  "",
  "See [the readme](../README.md#install), [site](https://example.com) and ![logo](img/logo.png).",
  "",
  "<script>alert(1)</script>",
  "",
  "```ts",
  "const answer = 42;",
  "```",
].join("\n");

async function renderViewer() {
  const onEscape = vi.fn();
  render(<MarkdownViewer root={ROOT} path={DOC} onEscape={onEscape} />);
  const rendered = await screen.findByRole("document", { name: "guide.md" });
  return { onEscape, rendered };
}

beforeEach(() => {
  installCodeMirrorDomStubs();
  vi.mocked(api.readFile).mockImplementation((_root, path) =>
    Promise.resolve({ kind: "text", content: path === DOC ? SOURCE : "# Readme\n", version: { hash: "h1", modifiedMs: 1 } }),
  );
});

afterEach(() => {
  resetShortcutOverrides();
});

describe("markdown viewer", () => {
  it("renders GFM by default: headings, tables, task lists", async () => {
    const { rendered } = await renderViewer();

    expect(within(rendered).getByRole("heading", { name: "Guide", level: 1 })).toBeInTheDocument();
    expect(within(rendered).getByRole("table")).toHaveTextContent("Value");
    const boxes = within(rendered).getAllByRole("checkbox");
    expect(boxes.map((box) => (box as HTMLInputElement).checked)).toEqual([true, false]);
  });

  it("drops raw HTML", async () => {
    const { rendered } = await renderViewer();
    expect(rendered.querySelector("script")).toBeNull();
  });

  it("highlights code blocks with the editor's token classes", async () => {
    const { rendered } = await renderViewer();
    await waitFor(() => {
      expect(rendered.querySelector("pre .tok-keyword")).toHaveTextContent("const");
    });
  });

  it("opens relative links in the app and external ones in the browser, never in the app's window", async () => {
    const user = userEvent.setup();
    const { rendered } = await renderViewer();

    await user.click(within(rendered).getByRole("link", { name: "the readme" }));
    await waitFor(() => {
      expect(useEditorStore.getState().activePath).toBe(`${ROOT}/README.md`);
    });

    const external = within(rendered).getByRole("link", { name: "site" });
    expect(external).toHaveAttribute("title", expect.stringContaining("https://example.com"));
    expect(fireEvent.click(external)).toBe(false);
    expect(openExternal).toHaveBeenCalledWith("https://example.com");
  });

  it("resolves relative images against the document's folder (shown as a placeholder)", async () => {
    const { rendered } = await renderViewer();
    const image = within(rendered).getByRole("img", { name: "Image: logo" });
    expect(image).toHaveAttribute("data-src", `${ROOT}/docs/img/logo.png`);
  });

  it("toggles the source with Ctrl+Shift+V and back", async () => {
    const { rendered } = await renderViewer();

    fireEvent.keyDown(rendered, { key: "V", ctrlKey: true, shiftKey: true });
    const editor = await screen.findByRole("textbox", { name: "Editor" });
    expect(editor).toHaveTextContent("# Guide");
    expect(screen.getByRole("button", { name: "Show rendered" })).toHaveAttribute("aria-pressed", "true");

    fireEvent.keyDown(editor, { key: "V", ctrlKey: true, shiftKey: true });
    expect(await screen.findByRole("document", { name: "guide.md" })).toBeInTheDocument();
  });

  it("keeps the source toggle's tooltip on the current keys, and the label alone when unbound", async () => {
    await renderViewer();
    const toggle = screen.getByRole("button", { name: "Show source" });
    expect(toggle).toHaveAttribute("title", "Show source (Ctrl+Shift+V)");

    act(() => {
      setShortcutOverrides({ "markdown.toggleSource": ["Ctrl+Alt+M"] });
    });
    expect(toggle).toHaveAttribute("title", "Show source (Ctrl+Alt+M)");

    act(() => {
      setShortcutOverrides({ "markdown.toggleSource": [] });
    });
    expect(toggle).toHaveAttribute("title", "Show source");
  });

  it("toggles the source from the toolbar", async () => {
    const user = userEvent.setup();
    await renderViewer();

    await user.click(screen.getByRole("button", { name: "Show source" }));

    expect(await screen.findByRole("textbox", { name: "Editor" })).toBeInTheDocument();
  });

  it("shows unsaved edits rendered, and goes back to the terminal on Esc when clean", async () => {
    const { rendered, onEscape } = await renderViewer();

    act(() => {
      useEditorStore.getState().edit(DOC, "# Edited\n");
    });
    expect(within(rendered).getByRole("heading", { name: "Edited" })).toBeInTheDocument();
    fireEvent.keyDown(rendered, { key: "Escape" });
    expect(onEscape).not.toHaveBeenCalled();

    act(() => {
      useEditorStore.getState().edit(DOC, SOURCE);
    });
    fireEvent.keyDown(rendered, { key: "Escape" });
    expect(onEscape).toHaveBeenCalledTimes(1);
  });
});
