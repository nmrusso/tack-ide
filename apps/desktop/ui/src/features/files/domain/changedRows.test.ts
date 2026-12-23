import { afterEach, describe, expect, it } from "vitest";
import { setPathStyle } from "@/shared/lib/paths";
import { changedRows } from "./changedRows";
import { NO_DECORATIONS, type FileDecoration, type GitDecoration, type GitDecorations } from "./treeDecorations";

const ROOT = "/work/app";
const MODIFIED: FileDecoration = { decoration: "modified", status: "modified", staged: false };

function changed(files: readonly string[], folders: readonly string[] = []): GitDecorations {
  return {
    ...NO_DECORATIONS,
    state: "read",
    files: new Map(files.map((path) => [path, MODIFIED])),
    folders: new Map(folders.map((path): [string, GitDecoration] => [path, "modified"])),
  };
}

const shown = (root: string, decorations: GitDecorations, collapsed: readonly string[] = []) =>
  changedRows(root, decorations, collapsed).map((row) => [row.entry.path, row.entry.kind, row.depth, row.expanded]);

afterEach(() => {
  setPathStyle("posix");
});

describe("rows of the changed files (S6)", () => {
  it("lists each changed file under the folders that lead to it, expanded, folders first and by name", () => {
    const decorations = changed([`${ROOT}/b.md`, `${ROOT}/A.md`, `${ROOT}/src/ui/x.ts`, `${ROOT}/src/a.ts`, `${ROOT}/Docs/x.md`]);

    expect(shown(ROOT, decorations)).toEqual([
      [`${ROOT}/Docs`, "directory", 0, true],
      [`${ROOT}/Docs/x.md`, "file", 1, false],
      [`${ROOT}/src`, "directory", 0, true],
      [`${ROOT}/src/ui`, "directory", 1, true],
      [`${ROOT}/src/ui/x.ts`, "file", 2, false],
      [`${ROOT}/src/a.ts`, "file", 1, false],
      [`${ROOT}/A.md`, "file", 0, false],
      [`${ROOT}/b.md`, "file", 0, false],
    ]);
  });

  it("keeps a collapsed folder closed, with nothing under it", () => {
    const decorations = changed([`${ROOT}/src/ui/x.ts`, `${ROOT}/src/a.ts`]);

    expect(shown(ROOT, decorations, [`${ROOT}/src`])).toEqual([[`${ROOT}/src`, "directory", 0, false]]);
  });

  it("lists only what is inside a root below the worktree's own", () => {
    const decorations = changed([`${ROOT}/README.md`, `${ROOT}/src/a.ts`, `${ROOT}/src-old/b.ts`]);

    expect(shown(`${ROOT}/src`, decorations)).toEqual([[`${ROOT}/src/a.ts`, "file", 0, false]]);
  });

  it("shows an untracked nested repository, which the status names as a folder, as a folder", () => {
    expect(shown(ROOT, changed([`${ROOT}/nested`], [`${ROOT}/nested`]))).toEqual([
      [`${ROOT}/nested`, "directory", 0, true],
    ]);
  });

  it("names dot-files as hidden and nothing as ignored", () => {
    const [row] = changedRows(ROOT, changed([`${ROOT}/.env`]), []);

    expect(row?.entry).toMatchObject({ name: ".env", hidden: true, ignored: false, symlink: false });
  });

  it("builds Windows paths with the system's separator", () => {
    setPathStyle("windows");

    expect(shown("C:\\work\\app", changed(["C:\\work\\app\\src\\a.ts"]))).toEqual([
      ["C:\\work\\app\\src", "directory", 0, true],
      ["C:\\work\\app\\src\\a.ts", "file", 1, false],
    ]);
  });
});
