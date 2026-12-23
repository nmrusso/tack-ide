import { beforeEach, describe, expect, it, vi } from "vitest";
import type { DirectoryEntryView } from "@/bindings";
import * as api from "@/features/files/adapters/filesApi";
import { visibleRows } from "../../domain/fileTree";
import { useFileTreeStore } from "./fileTreeStore";
import { resetStores } from "@/shared/testing/resetStores";

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isFilesCommandError: actual.isFilesCommandError,
    listDirectory: vi.fn(),
    createFile: vi.fn(),
    createDirectory: vi.fn(),
    renameEntry: vi.fn(),
    moveEntry: vi.fn(),
    duplicateEntry: vi.fn(),
    deleteEntry: vi.fn(),
    revealInSystem: vi.fn(),
    copyText: vi.fn(),
  };
});

const ROOT = "/work/app";

const dir = (path: string, extra: Partial<DirectoryEntryView> = {}): DirectoryEntryView => ({
  name: path.slice(path.lastIndexOf("/") + 1),
  path,
  kind: "directory",
  symlink: false,
  hidden: false,
  ignored: false,
  size: 0,
  ...extra,
});
const file = (path: string, extra: Partial<DirectoryEntryView> = {}): DirectoryEntryView => ({
  ...dir(path),
  kind: "file",
  size: 10,
  ...extra,
});

/** A fake disk: listing returns what is set here for each folder. */
let disk: Record<string, DirectoryEntryView[]>;
const store = () => useFileTreeStore.getState();

beforeEach(async () => {
  localStorage.clear();
  disk = {
    [ROOT]: [dir(`${ROOT}/src`), file(`${ROOT}/README.md`)],
    [`${ROOT}/src`]: [file(`${ROOT}/src/main.ts`)],
  };
  vi.mocked(api.listDirectory).mockImplementation((_root, path) => {
    const entries = disk[path];
    return entries
      ? Promise.resolve(entries)
      : Promise.reject(new Error(`not mocked: ${path}`));
  });
  await store().setRoot(ROOT);
});

describe("file tree store: what is listed (TECHNICAL.md Files, Rules)", () => {
  it("never lists .git (a folder, or the file of a linked worktree)", async () => {
    disk[ROOT] = [dir(`${ROOT}/.git`, { hidden: true }), file(`${ROOT}/.env`, { hidden: true, ignored: true }), file(`${ROOT}/README.md`)];
    disk[`${ROOT}/wt`] = [file(`${ROOT}/wt/.git`, { hidden: true }), file(`${ROOT}/wt/a.ts`)];
    await store().setRoot(`${ROOT}/wt`);
    await store().setRoot(ROOT, "other");

    expect(visibleRows(store()).map((row) => row.entry.name)).toEqual([".env", "README.md"]);
    await store().setRoot(`${ROOT}/wt`, "wt");
    expect(visibleRows(store()).map((row) => row.entry.name)).toEqual(["a.ts"]);
  });

  it("remembers both toggles per project, across runs", async () => {
    await store().setRoot(ROOT, "s1", "p-alpha");
    await store().setShowIgnored(false);
    await store().setRoot("/work/beta", "s2", "p-beta");
    expect([store().showHidden, store().showIgnored]).toEqual([true, true]);
    await store().setShowHidden(false);

    await store().setRoot(ROOT, "s1", "p-alpha");
    expect([store().showHidden, store().showIgnored]).toEqual([true, false]);
    expect(api.listDirectory).toHaveBeenLastCalledWith(ROOT, ROOT, { showHidden: true, showIgnored: false });

    resetStores();
    await store().setRoot("/work/beta", "s2", "p-beta");
    expect([store().showHidden, store().showIgnored]).toEqual([false, true]);
  });
});

describe("file tree store: only changes", () => {
  it("remembers the filter per project, across runs, and lists folders as before", async () => {
    await store().setRoot(ROOT, "s1", "p-alpha");
    store().setOnlyChanges(true);
    await store().setRoot("/work/beta", "s2", "p-beta");
    expect(store().onlyChanges).toBe(false);

    resetStores();
    await store().setRoot(ROOT, "s1", "p-alpha");
    expect(store().onlyChanges).toBe(true);
    expect(api.listDirectory).toHaveBeenLastCalledWith(ROOT, ROOT, { showHidden: true, showIgnored: true });
  });

  it("collapses and expands apart from the full tree, loading nothing", async () => {
    await store().expand(`${ROOT}/src`);
    store().setOnlyChanges(true);
    vi.mocked(api.listDirectory).mockClear();

    await store().toggleExpanded(`${ROOT}/src`);
    await store().toggleExpanded(`${ROOT}/docs`);
    expect(store().changesCollapsed).toEqual([`${ROOT}/src`, `${ROOT}/docs`]);
    await store().expand(`${ROOT}/docs`);
    expect(store().changesCollapsed).toEqual([`${ROOT}/src`]);

    expect(store().expanded).toEqual([`${ROOT}/src`]);
    expect(api.listDirectory).not.toHaveBeenCalled();
  });

  it("starts expanded each time it is turned on, and keeps what a context collapsed", async () => {
    await store().setRoot(ROOT, "s1");
    store().setOnlyChanges(true);
    store().collapse(`${ROOT}/src`);

    await store().setRoot(ROOT, "s2");
    expect(store().changesCollapsed).toEqual([]);
    await store().setRoot(ROOT, "s1");
    expect(store().changesCollapsed).toEqual([`${ROOT}/src`]);

    store().setOnlyChanges(false);
    store().setOnlyChanges(true);
    expect(store().changesCollapsed).toEqual([]);
  });

  it("keeps a collapsed folder collapsed under its new name", async () => {
    store().setOnlyChanges(true);
    store().collapse(`${ROOT}/src`);
    vi.mocked(api.renameEntry).mockResolvedValue({ name: "lib", path: `${ROOT}/lib`, kind: "directory" });

    await store().rename(`${ROOT}/src`, "lib");

    expect(store().changesCollapsed).toEqual([`${ROOT}/lib`]);
  });
});

describe("file tree store", () => {
  it("lists the root lazily, dot-files and ignored entries shown by default", () => {
    expect(api.listDirectory).toHaveBeenCalledWith(ROOT, ROOT, { showHidden: true, showIgnored: true });
    expect(api.listDirectory).toHaveBeenCalledTimes(1);
    expect(visibleRows(store()).map((row) => row.entry.name)).toEqual(["src", "README.md"]);
  });

  it("loads a folder the first time it is expanded and nests its rows", async () => {
    await store().toggleExpanded(`${ROOT}/src`);

    expect(api.listDirectory).toHaveBeenLastCalledWith(ROOT, `${ROOT}/src`, expect.anything());
    expect(visibleRows(store()).map((row) => [row.entry.name, row.depth])).toEqual([
      ["src", 0],
      ["main.ts", 1],
      ["README.md", 0],
    ]);

    await store().toggleExpanded(`${ROOT}/src`);
    expect(visibleRows(store()).map((row) => row.entry.name)).toEqual(["src", "README.md"]);
  });

  it("reloads every loaded folder when hidden or ignored entries are toggled", async () => {
    await store().toggleExpanded(`${ROOT}/src`);
    vi.mocked(api.listDirectory).mockClear();

    await store().setShowHidden(false);

    expect(api.listDirectory).toHaveBeenCalledWith(ROOT, ROOT, { showHidden: false, showIgnored: true });
    expect(api.listDirectory).toHaveBeenCalledWith(ROOT, `${ROOT}/src`, { showHidden: false, showIgnored: true });

    await store().setShowIgnored(false);
    expect(api.listDirectory).toHaveBeenLastCalledWith(ROOT, expect.any(String), {
      showHidden: false,
      showIgnored: false,
    });
  });

  it("refreshes only the loaded folders a change touches", async () => {
    await store().toggleExpanded(`${ROOT}/src`);
    vi.mocked(api.listDirectory).mockClear();
    disk[`${ROOT}/src`] = [file(`${ROOT}/src/main.ts`), file(`${ROOT}/src/new.ts`)];

    await store().refreshPaths([`${ROOT}/src/new.ts`, `${ROOT}/other/deep/x.ts`]);

    expect(api.listDirectory).toHaveBeenCalledTimes(1);
    expect(api.listDirectory).toHaveBeenCalledWith(ROOT, `${ROOT}/src`, expect.anything());
    expect(visibleRows(store()).map((row) => row.entry.name)).toContain("new.ts");
  });

  it("refreshes everything when the change is the root itself", async () => {
    await store().toggleExpanded(`${ROOT}/src`);
    vi.mocked(api.listDirectory).mockClear();

    await store().refreshPaths([ROOT]);

    expect(api.listDirectory).toHaveBeenCalledTimes(2);
  });

  it("forgets a loaded folder that vanished", async () => {
    await store().toggleExpanded(`${ROOT}/src`);
    disk[ROOT] = [file(`${ROOT}/README.md`)];
    vi.mocked(api.listDirectory).mockImplementation((_root, path) =>
      path === ROOT
        ? Promise.resolve(disk[ROOT] ?? [])
        : Promise.reject(Object.assign(new Error("gone"), { kind: "notFound" })),
    );

    await store().refreshPaths([`${ROOT}/src`]);

    expect(store().expanded).not.toContain(`${ROOT}/src`);
    expect(store().children[`${ROOT}/src`]).toBeUndefined();
    expect(store().error).toBeNull();
  });

  it("creates a file in a folder, refreshes it and selects the new entry", async () => {
    vi.mocked(api.createFile).mockResolvedValue({ name: "a.ts", path: `${ROOT}/src/a.ts`, kind: "file" });
    disk[`${ROOT}/src`] = [file(`${ROOT}/src/a.ts`), file(`${ROOT}/src/main.ts`)];

    const created = await store().create(`${ROOT}/src`, "a.ts", "file");

    expect(api.createFile).toHaveBeenCalledWith(ROOT, `${ROOT}/src`, "a.ts");
    expect(created?.path).toBe(`${ROOT}/src/a.ts`);
    expect(store().expanded).toContain(`${ROOT}/src`);
    expect(store().selected).toBe(`${ROOT}/src/a.ts`);
    expect(visibleRows(store()).map((row) => row.entry.name)).toContain("a.ts");
  });

  it("creates a folder", async () => {
    vi.mocked(api.createDirectory).mockResolvedValue({ name: "lib", path: `${ROOT}/lib`, kind: "directory" });

    await store().create(ROOT, "lib", "directory");

    expect(api.createDirectory).toHaveBeenCalledWith(ROOT, ROOT, "lib");
  });

  it("reports why an operation failed, in the backend's kind", async () => {
    vi.mocked(api.renameEntry).mockRejectedValue({ kind: "alreadyExists", message: "taken" });

    const renamed = await store().rename(`${ROOT}/README.md`, "src");

    expect(renamed).toBeNull();
    expect(store().error).toEqual({ kind: "alreadyExists", path: `${ROOT}/README.md` });
    store().dismissError();
    expect(store().error).toBeNull();
  });

  it("renames a folder, carrying its expanded and loaded state to the new path", async () => {
    await store().toggleExpanded(`${ROOT}/src`);
    vi.mocked(api.renameEntry).mockResolvedValue({ name: "lib", path: `${ROOT}/lib`, kind: "directory" });
    disk[ROOT] = [dir(`${ROOT}/lib`), file(`${ROOT}/README.md`)];
    disk[`${ROOT}/lib`] = [file(`${ROOT}/lib/main.ts`)];

    await store().rename(`${ROOT}/src`, "lib");

    expect(store().expanded).toEqual([`${ROOT}/lib`]);
    expect(store().selected).toBe(`${ROOT}/lib`);
    expect(visibleRows(store()).map((row) => row.entry.path)).toEqual([
      `${ROOT}/lib`,
      `${ROOT}/lib/main.ts`,
      `${ROOT}/README.md`,
    ]);
  });

  it("moves an entry into a folder and refreshes both folders", async () => {
    await store().toggleExpanded(`${ROOT}/src`);
    vi.mocked(api.listDirectory).mockClear();
    vi.mocked(api.moveEntry).mockResolvedValue({ name: "README.md", path: `${ROOT}/src/README.md`, kind: "file" });

    const moved = await store().move(`${ROOT}/README.md`, `${ROOT}/src`);

    expect(api.moveEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/README.md`, `${ROOT}/src`);
    expect(moved?.path).toBe(`${ROOT}/src/README.md`);
    expect(api.listDirectory).toHaveBeenCalledWith(ROOT, ROOT, expect.anything());
    expect(api.listDirectory).toHaveBeenCalledWith(ROOT, `${ROOT}/src`, expect.anything());
  });

  it("does not ask to move an entry into the folder it is already in", async () => {
    const moved = await store().move(`${ROOT}/README.md`, ROOT);

    expect(moved).toBeNull();
    expect(api.moveEntry).not.toHaveBeenCalled();
  });

  it("duplicates next to the original and selects the copy", async () => {
    vi.mocked(api.duplicateEntry).mockResolvedValue({
      name: "README copy.md",
      path: `${ROOT}/README copy.md`,
      kind: "file",
    });

    await store().duplicate(`${ROOT}/README.md`);

    expect(api.duplicateEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/README.md`);
    expect(store().selected).toBe(`${ROOT}/README copy.md`);
  });

  it("moves to the trash and forgets the entry and its loaded children", async () => {
    await store().toggleExpanded(`${ROOT}/src`);
    vi.mocked(api.deleteEntry).mockResolvedValue(undefined);
    disk[ROOT] = [file(`${ROOT}/README.md`)];
    store().select(`${ROOT}/src`);

    const deleted = await store().remove(`${ROOT}/src`);

    expect(deleted).toBe(true);
    expect(api.deleteEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/src`);
    expect(store().expanded).toEqual([]);
    expect(store().selected).toBeNull();
    expect(visibleRows(store()).map((row) => row.entry.name)).toEqual(["README.md"]);
  });

  it("copies the absolute or the root-relative path", async () => {
    vi.mocked(api.copyText).mockResolvedValue(undefined);

    await store().copyPath(`${ROOT}/src/main.ts`, false);
    await store().copyPath(`${ROOT}/src/main.ts`, true);

    expect(api.copyText).toHaveBeenNthCalledWith(1, `${ROOT}/src/main.ts`);
    expect(api.copyText).toHaveBeenNthCalledWith(2, "src/main.ts");
  });

  it("reveals an entry in the file manager", async () => {
    vi.mocked(api.revealInSystem).mockRejectedValue({ kind: "revealFailed", message: "no dbus" });

    await store().reveal(`${ROOT}/src`);

    expect(api.revealInSystem).toHaveBeenCalledWith(ROOT, `${ROOT}/src`);
    expect(store().error?.kind).toBe("revealFailed");
  });

  describe("a context set again before its folders answered", () => {
    /** Listings wait until told to answer, each with what the disk has then. */
    function slowDisk(): () => void {
      const waiting: (() => void)[] = [];
      vi.mocked(api.listDirectory).mockImplementation(
        (_root, path) =>
          new Promise((resolve) => {
            waiting.push(() => {
              resolve(disk[path] ?? []);
            });
          }),
      );
      return () => {
        for (const answer of waiting.splice(0)) answer();
      };
    }

    it("lists the root when it is set twice", async () => {
      const answer = slowDisk();
      const first = store().setRoot(ROOT, "s-new");
      const second = store().setRoot(ROOT, "s-new");
      answer();
      await Promise.all([first, second]);

      expect(visibleRows(store()).map((row) => row.entry.name)).toEqual(["src", "README.md"]);
      expect(store().loading).toEqual([]);
    });

    it("lists the root after a quick switch away and back", async () => {
      const answer = slowDisk();
      const switches = [store().setRoot(ROOT, "s-new"), store().setRoot("/work/other", "s-other"), store().setRoot(ROOT, "s-new")];
      answer();
      await Promise.all(switches);

      expect(visibleRows(store()).map((row) => row.entry.name)).toEqual(["src", "README.md"]);
      expect(store().loading).toEqual([]);
    });

    it("lists a folder that was being expanded", async () => {
      const answer = slowDisk();
      const expanding = store().expand(`${ROOT}/src`);
      const switches = [store().setRoot("/work/other", "s-other"), store().setRoot(ROOT)];
      answer();
      await Promise.all([expanding, ...switches]);

      expect(visibleRows(store()).map((row) => row.entry.name)).toEqual(["src", "main.ts", "README.md"]);
    });
  });

  it("starts over when the root changes and drops answers for the old root", async () => {
    let answerOld: (entries: DirectoryEntryView[]) => void = () => undefined;
    vi.mocked(api.listDirectory).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          answerOld = resolve;
        }),
    );
    const slow = store().toggleExpanded(`${ROOT}/src`);
    disk["/work/other"] = [file("/work/other/x.ts")];

    await store().setRoot("/work/other");
    answerOld([file(`${ROOT}/src/late.ts`)]);
    await slow;

    expect(store().root).toBe("/work/other");
    expect(store().expanded).toEqual([]);
    expect(store().children[`${ROOT}/src`]).toBeUndefined();
    expect(visibleRows(store()).map((row) => row.entry.name)).toEqual(["x.ts"]);
  });
});
