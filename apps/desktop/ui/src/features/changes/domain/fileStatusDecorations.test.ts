import { describe, expect, it } from "vitest";
import type { FileStatusView, WorktreeFileStatusView } from "@/bindings";
import { NO_DECORATIONS } from "@/features/files";
import { decorationsOf } from "./fileStatusDecorations";

const ROOT = "/work/app";

function view(entries: [string, FileStatusView, boolean?][], truncated = false): WorktreeFileStatusView {
  return {
    root: ROOT,
    entries: entries.map(([path, status, staged]) => ({ path, status, staged: staged ?? false })),
    truncated,
  };
}

describe("file status decorations", () => {
  it("colors new and untracked files as added, renamed as modified, conflicts apart", () => {
    const decorations = decorationsOf(
      view([
        ["a.ts", "added", true],
        ["b.ts", "untracked"],
        ["c.ts", "modified"],
        ["d.ts", "renamed", true],
        ["e.ts", "conflicted"],
      ]),
    );

    expect(decorations.files.get(`${ROOT}/a.ts`)).toEqual({ decoration: "added", status: "added", staged: true });
    expect(decorations.files.get(`${ROOT}/b.ts`)?.decoration).toBe("added");
    expect(decorations.files.get(`${ROOT}/c.ts`)?.decoration).toBe("modified");
    expect(decorations.files.get(`${ROOT}/d.ts`)?.decoration).toBe("modified");
    expect(decorations.files.get(`${ROOT}/e.ts`)?.decoration).toBe("conflicted");
  });

  it("leaves deleted files out of the tree but marks their folders", () => {
    const decorations = decorationsOf(view([["src/gone.ts", "deleted"]]));

    expect(decorations.files.has(`${ROOT}/src/gone.ts`)).toBe(false);
    expect(decorations.folders.get(`${ROOT}/src`)).toBe("modified");
  });

  it("marks every folder above a change with the strongest change inside", () => {
    const decorations = decorationsOf(
      view([
        ["src/ui/new.ts", "untracked"],
        ["src/lib/edit.ts", "modified"],
        ["src/lib/deep/merge.ts", "conflicted"],
      ]),
    );

    expect(decorations.folders.get(`${ROOT}/src/ui`)).toBe("added");
    expect(decorations.folders.get(`${ROOT}/src/lib`)).toBe("conflicted");
    expect(decorations.folders.get(`${ROOT}/src/lib/deep`)).toBe("conflicted");
    expect(decorations.folders.get(`${ROOT}/src`)).toBe("conflicted");
    expect(decorations.folders.has(ROOT)).toBe(false);
  });

  it("keeps the untracked copy of a path whose deletion is staged", () => {
    const decorations = decorationsOf(view([["a.ts", "deleted", true], ["a.ts", "untracked"]]));

    expect(decorations.files.get(`${ROOT}/a.ts`)?.decoration).toBe("added");
  });

  it("says it was read, and whether the list was cut", () => {
    expect(decorationsOf(view([]))).toMatchObject({ state: "read", truncated: false });
    expect(decorationsOf(view([["a.ts", "added"]], true))).toMatchObject({ state: "read", truncated: true });
  });

  it("knows nothing without a status", () => {
    expect(NO_DECORATIONS.state).toBe("unavailable");
    expect(NO_DECORATIONS.files.size).toBe(0);
    expect(NO_DECORATIONS.folders.size).toBe(0);
  });
});
