import { EditorView } from "@codemirror/view";
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useMemo } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { FileContentView, WorktreeFileStatusView } from "@/bindings";
import { DiffView, useChangesStore, useLineChangesGutter } from "@/features/changes";
import { markedLines } from "@/features/changes/testing";
import * as api from "@/features/files/adapters/filesApi";
import { setEditorSlots, type EditedFile, type EditorContribution, type EditorSlots } from "@/features/files";
import { emitProjectTrustChanged, resetProjectsApiFake } from "@/features/projects/testing";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { installCodeMirrorDomStubs } from "@/shared/testing/codeMirrorDom";
import { CodeEditor } from "./CodeEditor";

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return { isFilesCommandError: actual.isFilesCommandError, readFile: vi.fn(), writeFile: vi.fn() };
});

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof changesApi>();
  return {
    isChangesCommandError: actual.isChangesCommandError,
    worktreeFileStatus: vi.fn(),
    fileLineChanges: vi.fn(),
    listChanges: vi.fn(),
    readFileAtRevision: vi.fn(),
    onChangesUpdated: vi.fn(() => Promise.resolve(() => undefined)),
  };
});

vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
const projectsApi = await vi.importMock<typeof import("@/features/projects/adapters/projectsApi")>("@/features/projects/adapters/projectsApi");

const ROOT = "/work/app";
const MAIN = `${ROOT}/src/main.ts`;
const CLEAN: WorktreeFileStatusView = { root: ROOT, entries: [], truncated: false };
const MAIN_MODIFIED: WorktreeFileStatusView = {
  root: ROOT,
  entries: [{ path: "src/main.ts", status: "modified", staged: false }],
  truncated: false,
};
const text = (content: string, hash: string): FileContentView => ({
  kind: "text",
  content,
  version: { hash, modifiedMs: 1 },
});

function editorView(): EditorView {
  const content = document.querySelector<HTMLElement>(".cm-content");
  const view = content ? EditorView.findFromDOM(content) : null;
  if (!view) throw new Error("no editor");
  return view;
}

async function renderEditor(props: Partial<Parameters<typeof CodeEditor>[0]> = {}) {
  const onEscape = vi.fn();
  render(<CodeEditor root={ROOT} path={MAIN} onEscape={onEscape} {...props} />);
  await screen.findByRole("textbox", { name: "Editor" });
  return { onEscape };
}

/** Types into CodeMirror the way an edit lands: a transaction on its view. */
function typeAtEnd(insert: string) {
  act(() => {
    const view = editorView();
    view.dispatch({ changes: { from: view.state.doc.length, insert } });
  });
}

const saveKey = () => {
  fireEvent.keyDown(screen.getByRole("textbox", { name: "Editor" }), { key: "s", ctrlKey: true });
};

/** What the workbench plugs in that these tests exercise: the changes' gutter, their diff for a conflict. */
const CHANGES_ONLY: EditorSlots = {
  contribute: useLineChangesGutter,
  Compare: (props) => <DiffView {...props} mode="split" />,
};
let restoreSlots: () => void = () => undefined;

afterEach(() => {
  restoreSlots();
});

beforeEach(() => {
  installCodeMirrorDomStubs();
  resetProjectsApiFake();
  restoreSlots = setEditorSlots(CHANGES_ONLY);
  vi.mocked(changesApi.worktreeFileStatus).mockReset().mockResolvedValue(CLEAN);
  vi.mocked(changesApi.fileLineChanges).mockReset().mockResolvedValue([]);
  vi.mocked(api.readFile).mockResolvedValue(text("const a = 1;\n", "h1"));
});

describe("code editor", () => {
  it("opens the file and highlights it by its language", async () => {
    await renderEditor();

    expect(editorView().state.doc.toString()).toBe("const a = 1;\n");
    await waitFor(() => {
      expect(document.querySelector(".cm-content .tok-keyword")).toHaveTextContent("const");
    });
  });

  it("saves with Ctrl+S over the version it read", async () => {
    await renderEditor();
    vi.mocked(api.writeFile).mockResolvedValue({ hash: "h2", modifiedMs: 2 });
    typeAtEnd("a;\n");

    saveKey();

    await waitFor(() => {
      expect(api.writeFile).toHaveBeenCalledWith(ROOT, MAIN, "const a = 1;\na;\n", "h1", false);
    });
  });

  it("does not write when nothing changed", async () => {
    await renderEditor();
    saveKey();
    expect(api.writeFile).not.toHaveBeenCalled();
  });

  it("shows the conflict banner when the disk changed; Reload takes the disk version", async () => {
    const user = userEvent.setup();
    await renderEditor();
    vi.mocked(api.writeFile).mockRejectedValue({ kind: "fileChangedSinceRead", message: "changed" });
    vi.mocked(api.readFile).mockResolvedValue(text("const agent = 2;\n", "h9"));
    typeAtEnd("mine;\n");

    saveKey();
    const banner = await screen.findByRole("alert");
    expect(banner).toHaveTextContent("The agent modified this file");
    expect(editorView().state.doc.toString()).toBe("const a = 1;\nmine;\n");

    await user.click(within(banner).getByRole("button", { name: "Reload" }));

    await waitFor(() => {
      expect(editorView().state.doc.toString()).toBe("const agent = 2;\n");
    });
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("overwrites from the banner, and shows the diff on demand", async () => {
    const user = userEvent.setup();
    await renderEditor();
    vi.mocked(api.writeFile).mockRejectedValueOnce({ kind: "fileChangedSinceRead", message: "changed" });
    vi.mocked(api.readFile).mockResolvedValue(text("const agent = 2;\n", "h9"));
    typeAtEnd("mine;\n");
    saveKey();
    const banner = await screen.findByRole("alert");

    await user.click(within(banner).getByRole("button", { name: "View diff" }));
    expect(document.querySelector(".cm-mergeView")).toBeInTheDocument();
    expect(screen.getByText("On disk")).toBeInTheDocument();

    vi.mocked(api.writeFile).mockResolvedValue({ hash: "h10", modifiedMs: 3 });
    await user.click(within(banner).getByRole("button", { name: "Overwrite" }));

    expect(api.writeFile).toHaveBeenLastCalledWith(ROOT, MAIN, "const a = 1;\nmine;\n", "h9", true);
    await waitFor(() => {
      expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    });
    expect(document.querySelector(".cm-mergeView")).not.toBeInTheDocument();
  });

  it("reloads silently when the disk changes and there are no local edits", async () => {
    await renderEditor();
    vi.mocked(api.readFile).mockResolvedValue(text("const agent = 2;\n", "h9"));

    await act(async () => {
      await useEditorStore.getState().externalChange(ROOT, [MAIN]);
    });

    expect(editorView().state.doc.toString()).toBe("const agent = 2;\n");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("keeps the local edits and raises the banner when the disk changes under them", async () => {
    await renderEditor();
    typeAtEnd("mine;\n");
    vi.mocked(api.readFile).mockResolvedValue(text("const agent = 2;\n", "h9"));

    await act(async () => {
      await useEditorStore.getState().externalChange(ROOT, [MAIN]);
    });

    expect(editorView().state.doc.toString()).toBe("const a = 1;\nmine;\n");
    expect(screen.getByRole("alert")).toHaveTextContent("The agent modified this file");
  });

  it("shows a notice instead of a binary or too-large file", async () => {
    vi.mocked(api.readFile).mockResolvedValueOnce({ kind: "binary", size: 2048 });
    const { unmount } = render(<CodeEditor root={ROOT} path={`${ROOT}/logo.png`} />);
    expect(await screen.findByText(/This is a binary file \(2 kB\)/)).toBeInTheDocument();
    unmount();

    vi.mocked(api.readFile).mockResolvedValueOnce({ kind: "tooLarge", size: 6 * 1024 * 1024, limit: 5 * 1024 * 1024 });
    render(<CodeEditor root={ROOT} path={`${ROOT}/dump.sql`} />);
    expect(await screen.findByText(/too large to open \(6 MB; the limit is 5 MB\)/)).toBeInTheDocument();
  });

  it("goes back to the terminal on Esc only when nothing is unsaved", async () => {
    const { onEscape } = await renderEditor();
    const editor = screen.getByRole("textbox", { name: "Editor" });

    typeAtEnd("x");
    fireEvent.keyDown(editor, { key: "Escape" });
    expect(onEscape).not.toHaveBeenCalled();

    act(() => {
      useEditorStore.getState().edit(MAIN, "const a = 1;\n");
    });
    fireEvent.keyDown(editor, { key: "Escape" });
    expect(onEscape).toHaveBeenCalledTimes(1);
  });

  it("takes the focus when the file is opened for typing", async () => {
    await act(async () => {
      await useEditorStore.getState().open(ROOT, MAIN, { focus: true });
    });
    await renderEditor();

    await waitFor(() => {
      expect(screen.getByRole("textbox", { name: "Editor" })).toHaveFocus();
    });
    expect(useEditorStore.getState().pendingFocus).toBeNull();
  });

  it("plugs extra extensions (the LSP slot) into the editor", async () => {
    const extra = [EditorView.contentAttributes.of({ "data-lsp": "on" })];
    await renderEditor({ extraExtensions: extra });

    expect(screen.getByRole("textbox", { name: "Editor" })).toHaveAttribute("data-lsp", "on");
  });

  it("plugs in what the workbench adds after the extra extensions, its panel under the editor", async () => {
    restoreSlots();
    const seen: EditedFile[] = [];
    function usePlugged(file: EditedFile): EditorContribution {
      seen.push(file);
      const extensions = useMemo(() => [EditorView.contentAttributes.of({ "data-plugged": "on" })], []);
      return { extensions, panel: <p>{`plugged into ${file.path}`}</p> };
    }
    restoreSlots = setEditorSlots({ contribute: usePlugged });
    const extra = [EditorView.contentAttributes.of({ "data-lsp": "on" })];
    await renderEditor({ extraExtensions: extra });

    const editor = screen.getByRole("textbox", { name: "Editor" });
    expect(editor).toHaveAttribute("data-lsp", "on");
    expect(editor).toHaveAttribute("data-plugged", "on");
    expect(screen.getByText(`plugged into ${MAIN}`)).toBeInTheDocument();
    expect(seen.at(-1)).toMatchObject({ root: ROOT, path: MAIN, version: "h1" });
    expect(seen.at(-1)?.view).toBe(editorView());
  });

  it("offers no diff of a conflict when nothing can show one", async () => {
    restoreSlots();
    restoreSlots = setEditorSlots({});
    await renderEditor();
    vi.mocked(api.writeFile).mockRejectedValueOnce({ kind: "fileChangedSinceRead", message: "changed" });
    vi.mocked(api.readFile).mockResolvedValue(text("const agent = 2;\n", "h9"));
    typeAtEnd("mine;\n");
    saveKey();

    const banner = await screen.findByRole("alert");
    expect(within(banner).queryByRole("button", { name: "View diff" })).not.toBeInTheDocument();
    expect(within(banner).getByRole("button", { name: "Overwrite" })).toBeInTheDocument();
  });

  it("marks the lines that differ from HEAD in the gutter, and reads them again on save", async () => {
    vi.mocked(changesApi.worktreeFileStatus).mockResolvedValue(MAIN_MODIFIED);
    vi.mocked(changesApi.fileLineChanges).mockResolvedValue([{ kind: "modified", startLine: 1, endLine: 1 }]);
    vi.mocked(api.writeFile).mockResolvedValue({ hash: "h2", modifiedMs: 2 });
    await renderEditor();

    await waitFor(() => {
      expect(markedLines(editorView().state)).toEqual([{ line: 1, kind: "modified" }]);
    });
    expect(changesApi.fileLineChanges).toHaveBeenCalledWith(ROOT, "src/main.ts");

    vi.mocked(changesApi.fileLineChanges).mockResolvedValue([
      { kind: "modified", startLine: 1, endLine: 1 },
      { kind: "added", startLine: 2, endLine: 2 },
    ]);
    typeAtEnd("a;\n");
    saveKey();

    await waitFor(() => {
      expect(markedLines(editorView().state)).toEqual([
        { line: 1, kind: "modified" },
        { line: 2, kind: "added" },
      ]);
    });
  });

  it("reads the gutter again when the trust of the file's project changes", async () => {
    vi.mocked(changesApi.worktreeFileStatus).mockResolvedValue(MAIN_MODIFIED);
    vi.mocked(changesApi.fileLineChanges).mockRejectedValue({ kind: "needsTrust", message: "untrusted" });
    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted: true, projectId: "p-app" });
    await renderEditor();
    await waitFor(() => {
      expect(changesApi.fileLineChanges).toHaveBeenCalled();
    });
    expect(markedLines(editorView().state)).toEqual([]);

    vi.mocked(changesApi.fileLineChanges).mockResolvedValue([{ kind: "modified", startLine: 1, endLine: 1 }]);
    const view = editorView();
    emitProjectTrustChanged({ projectId: "p-app", trusted: true });

    await waitFor(() => {
      expect(markedLines(editorView().state)).toEqual([{ line: 1, kind: "modified" }]);
    });
    expect(editorView()).toBe(view);
  });

  it("does not ask for the lines of a file git sees as clean", async () => {
    await renderEditor();

    await waitFor(() => {
      expect(changesApi.worktreeFileStatus).toHaveBeenCalledWith(ROOT);
    });
    expect(changesApi.fileLineChanges).not.toHaveBeenCalled();
    expect(markedLines(editorView().state)).toEqual([]);
  });

  it("opens the file's diff when a gutter marker is clicked", async () => {
    vi.mocked(changesApi.worktreeFileStatus).mockResolvedValue(MAIN_MODIFIED);
    vi.mocked(changesApi.fileLineChanges).mockResolvedValue([{ kind: "added", startLine: 1, endLine: 1 }]);
    vi.mocked(changesApi.listChanges).mockResolvedValue({
      root: ROOT,
      branch: "main",
      head: "h0",
      base: "main",
      mergeBase: "h0",
      uncommitted: [{ path: "src/main.ts", previousPath: null, status: "modified", additions: 1, deletions: 0 }],
      onBranch: [],
    });
    vi.mocked(changesApi.readFileAtRevision).mockResolvedValue({ kind: "text", text: "x" });
    await renderEditor();
    const marker = await waitFor(() => {
      const found = document.querySelector<HTMLElement>(".cm-git-marker");
      if (!found) throw new Error("no marker yet");
      return found;
    });

    fireEvent.mouseDown(marker);

    await waitFor(() => {
      expect(useChangesStore.getState().diff?.source.file.path).toBe("src/main.ts");
    });
    expect(changesApi.listChanges).toHaveBeenCalledWith(ROOT);
  });
});
