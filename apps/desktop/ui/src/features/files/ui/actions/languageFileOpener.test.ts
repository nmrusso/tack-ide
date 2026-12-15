import { EditorView } from "@codemirror/view";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { FileContentView } from "@/bindings";
import * as api from "@/features/files/adapters/filesApi";
import { useEditorStore } from "../stores/editorStore";
import { registerEditorView, resetEditorViews } from "../stores/editorViews";
import { openFileForLanguage } from "./languageFileOpener";

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return { isFilesCommandError: actual.isFilesCommandError, readFile: vi.fn() };
});

const ROOT = "/work/app";
const WORKTREE = "/work/app/.worktrees/feat";
const text: FileContentView = { kind: "text", content: "x", version: { hash: "h", modifiedMs: 1 } };
const fakeView = new EditorView();

const opened = () => useEditorStore.getState().files.map((f) => ({ root: f.root, path: f.path }));

beforeEach(() => {
  resetEditorViews();
  vi.mocked(api.readFile).mockResolvedValue(text);
});

describe("go to definition into a file with no editor yet", () => {
  it("opens it under the folder of the editor it came from and resolves to its editor once it shows", async () => {
    await useEditorStore.getState().open(WORKTREE, `${WORKTREE}/src/a.ts`);
    const target = `${WORKTREE}/src/b.ts`;

    const pending = openFileForLanguage(target, ROOT);
    await vi.waitFor(() => {
      expect(opened()).toContainEqual({ root: WORKTREE, path: target });
    });
    registerEditorView(target, fakeView);

    await expect(pending).resolves.toBe(fakeView);
    expect(useEditorStore.getState().activePath).toBe(target);
  });

  it("opens it under the fallback folder (the active session's) when the editor's does not hold it", async () => {
    await useEditorStore.getState().open(WORKTREE, `${WORKTREE}/src/a.ts`);
    const target = `${ROOT}/lib/c.ts`;

    void openFileForLanguage(target, ROOT);

    await vi.waitFor(() => {
      expect(opened()).toContainEqual({ root: ROOT, path: target });
    });
  });

  it("resolves to nothing, opening nothing, for a file outside both", async () => {
    await expect(openFileForLanguage("/elsewhere/lib.d.ts", ROOT)).resolves.toBeNull();
    await expect(openFileForLanguage("/elsewhere/lib.d.ts", null)).resolves.toBeNull();

    expect(opened()).toEqual([]);
    expect(api.readFile).not.toHaveBeenCalled();
  });
});
