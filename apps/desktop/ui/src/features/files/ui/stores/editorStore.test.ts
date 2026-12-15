import { act, renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { FileContentView } from "@/bindings";
import * as api from "@/features/files/adapters/filesApi";
// Loaded with this file, not inside a test: the whole feature (CodeMirror, every file icon) takes longer
// than a test may on a busy machine.
import * as entry from "@/features/files";
import { isDirty, textOf } from "../../domain/openFile";
import { openFile, useActiveFilePath, useEditorStore, useOpenFiles } from "./editorStore";

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isFilesCommandError: actual.isFilesCommandError,
    readFile: vi.fn(),
    writeFile: vi.fn(),
  };
});

const ROOT = "/work/app";
const MAIN = `${ROOT}/src/main.ts`;

const text = (content: string, hash: string): FileContentView => ({
  kind: "text",
  content,
  version: { hash, modifiedMs: 1 },
});

const store = () => useEditorStore.getState();
const main = () => {
  const file = store().files.find((f) => f.path === MAIN);
  if (!file) throw new Error("main.ts is not open");
  return file;
};

beforeEach(async () => {
  vi.mocked(api.readFile).mockResolvedValue(text("let a = 1;\n", "h1"));
  await openFile(ROOT, MAIN);
});

describe("editor store", () => {
  it("opens a file once, as the active one, with its text and version", async () => {
    await openFile(ROOT, MAIN);

    expect(api.readFile).toHaveBeenCalledTimes(1);
    expect(api.readFile).toHaveBeenCalledWith(ROOT, MAIN);
    expect(store().activePath).toBe(MAIN);
    expect(textOf(main())).toBe("let a = 1;\n");
    expect(isDirty(main())).toBe(false);
  });

  it("asks the file's view for the focus when opened with focus, until it takes it", async () => {
    expect(store().pendingFocus).toBeNull();
    await openFile(ROOT, MAIN, { focus: true });
    expect(store().pendingFocus).toBe(MAIN);
    store().focusTaken(MAIN);
    expect(store().pendingFocus).toBeNull();
  });

  it("keeps binary and too-large files as notices", async () => {
    vi.mocked(api.readFile).mockResolvedValueOnce({ kind: "binary", size: 2048 });
    await openFile(ROOT, `${ROOT}/logo.png`);
    vi.mocked(api.readFile).mockResolvedValueOnce({ kind: "tooLarge", size: 9e6, limit: 5242880 });
    await openFile(ROOT, `${ROOT}/dump.sql`);

    expect(store().files.map((f) => f.content.kind)).toEqual(["text", "binary", "tooLarge"]);
  });

  it("is dirty after an edit, and clean again once saved over the version it read", async () => {
    store().edit(MAIN, "let a = 2;\n");
    expect(isDirty(main())).toBe(true);
    vi.mocked(api.writeFile).mockResolvedValue({ hash: "h2", modifiedMs: 2 });

    const saved = await store().save(MAIN);

    expect(saved).toBe(true);
    expect(api.writeFile).toHaveBeenCalledWith(ROOT, MAIN, "let a = 2;\n", "h1", false);
    expect(isDirty(main())).toBe(false);
    expect(main().content).toMatchObject({ version: { hash: "h2" } });
  });

  it("does not write a clean file", async () => {
    await store().save(MAIN);
    expect(api.writeFile).not.toHaveBeenCalled();
  });

  it("refuses to save over a file the disk changed and keeps both versions for the banner", async () => {
    store().edit(MAIN, "mine\n");
    vi.mocked(api.writeFile).mockRejectedValue({ kind: "fileChangedSinceRead", message: "changed" });
    vi.mocked(api.readFile).mockResolvedValue(text("agent\n", "h9"));

    const saved = await store().save(MAIN);

    expect(saved).toBe(false);
    expect(textOf(main())).toBe("mine\n");
    expect(main().content).toMatchObject({ conflict: { disk: "agent\n", version: { hash: "h9" } } });
  });

  it("overwrites the disk only when the user says so, over the version it saw", async () => {
    store().edit(MAIN, "mine\n");
    vi.mocked(api.writeFile).mockRejectedValueOnce({ kind: "fileChangedSinceRead", message: "changed" });
    vi.mocked(api.readFile).mockResolvedValue(text("agent\n", "h9"));
    await store().save(MAIN);
    vi.mocked(api.writeFile).mockResolvedValue({ hash: "h10", modifiedMs: 3 });

    await store().overwrite(MAIN);

    expect(api.writeFile).toHaveBeenLastCalledWith(ROOT, MAIN, "mine\n", "h9", true);
    expect(isDirty(main())).toBe(false);
    expect(main().content).toMatchObject({ conflict: null, version: { hash: "h10" } });
  });

  it("reloads from disk, dropping the local edits", async () => {
    store().edit(MAIN, "mine\n");
    vi.mocked(api.readFile).mockResolvedValue(text("agent\n", "h9"));
    const revision = main().revision;

    await store().reload(MAIN);

    expect(textOf(main())).toBe("agent\n");
    expect(isDirty(main())).toBe(false);
    expect(main().revision).toBe(revision + 1);
  });

  it("reloads silently on an external change when there are no local edits", async () => {
    vi.mocked(api.readFile).mockResolvedValue(text("agent\n", "h9"));

    await store().externalChange(ROOT, [MAIN]);

    expect(textOf(main())).toBe("agent\n");
    expect(main().content).toMatchObject({ conflict: null });
  });

  it("shows the conflict on an external change when there are local edits", async () => {
    store().edit(MAIN, "mine\n");
    vi.mocked(api.readFile).mockResolvedValue(text("agent\n", "h9"));

    await store().externalChange(ROOT, [MAIN]);

    expect(textOf(main())).toBe("mine\n");
    expect(main().content).toMatchObject({ conflict: { disk: "agent\n" } });
  });

  it("ignores a change that left the content as it was (a touch) and changes to other files", async () => {
    store().edit(MAIN, "mine\n");
    vi.mocked(api.readFile).mockClear();
    vi.mocked(api.readFile).mockResolvedValue(text("let a = 1;\n", "h1"));

    await store().externalChange(ROOT, [`${ROOT}/src/other.ts`]);
    expect(api.readFile).not.toHaveBeenCalled();

    await store().externalChange(ROOT, [MAIN]);
    expect(main().content).toMatchObject({ conflict: null });
  });

  it("checks every open file when the change is the whole root", async () => {
    vi.mocked(api.readFile).mockClear();
    vi.mocked(api.readFile).mockResolvedValue(text("agent\n", "h9"));

    await store().externalChange(ROOT, [ROOT]);

    expect(api.readFile).toHaveBeenCalledWith(ROOT, MAIN);
  });

  it("marks a file deleted on disk", async () => {
    vi.mocked(api.readFile).mockRejectedValue({ kind: "notFound", message: "gone" });

    await store().externalChange(ROOT, [MAIN]);

    expect(main().content).toMatchObject({ deleted: true });
  });

  it("follows a rename or move of the file or one of its folders", () => {
    store().pathMoved(`${ROOT}/src`, `${ROOT}/lib`);

    expect(store().files.map((f) => [f.path, f.name])).toEqual([[`${ROOT}/lib/main.ts`, "main.ts"]]);
    expect(store().activePath).toBe(`${ROOT}/lib/main.ts`);
  });

  it("closes a file and activates a neighbour", async () => {
    await openFile(ROOT, `${ROOT}/README.md`);
    store().close(`${ROOT}/README.md`);

    expect(store().files.map((f) => f.path)).toEqual([MAIN]);
    expect(store().activePath).toBe(MAIN);
  });

  it("toggles the Markdown source and the diff per file", () => {
    store().toggleMarkdownSource(MAIN);
    store().toggleDiff(MAIN);

    expect(main()).toMatchObject({ markdownSource: true, showDiff: true });
  });
});

describe("editor store: the session moved (remap)", () => {
  const WORKTREE = `${ROOT}/.claude/worktrees/feat`;

  it("reopens clean files at the same relative path under the new folder, read from there", async () => {
    vi.mocked(api.readFile).mockResolvedValueOnce(text("let feat = 1;\n", "h2"));

    const kept = await store().remapRoot(ROOT, WORKTREE);

    expect(kept).toEqual([]);
    expect(store().files.map((f) => [f.root, f.path, f.name])).toEqual([[WORKTREE, `${WORKTREE}/src/main.ts`, "main.ts"]]);
    expect(store().activePath).toBe(`${WORKTREE}/src/main.ts`);
    expect(api.readFile).toHaveBeenLastCalledWith(WORKTREE, `${WORKTREE}/src/main.ts`);
    expect(textOf(store().files[0] ?? main())).toBe("let feat = 1;\n");
  });

  it("leaves a file with unsaved changes where it is and returns it", async () => {
    store().edit(MAIN, "changed\n");

    const kept = await store().remapRoot(ROOT, WORKTREE);

    expect(kept.map((f) => f.path)).toEqual([MAIN]);
    expect(main().root).toBe(ROOT);
    expect(textOf(main())).toBe("changed\n");
  });

  it("leaves files opened from another folder alone", async () => {
    await openFile("/elsewhere", "/elsewhere/a.ts");

    await store().remapRoot(ROOT, WORKTREE);

    expect(store().files.map((f) => f.path)).toEqual([`${WORKTREE}/src/main.ts`, "/elsewhere/a.ts"]);
  });
});

describe("editor store: what other features read", () => {
  it("follows the open files and the shown one through selectors", async () => {
    const other = `${ROOT}/src/other.ts`;
    await openFile(ROOT, other);
    const { result } = renderHook(() => ({ files: useOpenFiles(), active: useActiveFilePath() }));
    expect(result.current.files.map((f) => f.path)).toEqual(expect.arrayContaining([MAIN, other]));
    expect(result.current.active).toBe(other);

    await act(() => openFile(ROOT, MAIN));
    expect(result.current.active).toBe(MAIN);
  });

  it("exposes the selectors, not the raw store, through the public entry", () => {
    expect("useEditorStore" in entry).toBe(false);
    expect(entry.useOpenFiles).toBe(useOpenFiles);
    expect(entry.useActiveFilePath).toBe(useActiveFilePath);
  });
});
