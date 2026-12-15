import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/changes/adapters/changesApi";
import { readLineChanges } from "./lineChanges";

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) =>
  (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal),
);

beforeEach(() => {
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
});

describe("reading a file's line changes for the gutter", () => {
  it("answers the backend's hunks for the file under its worktree", async () => {
    vi.mocked(api.fileLineChanges).mockResolvedValue([{ kind: "added", startLine: 2, endLine: 3 }]);

    await expect(readLineChanges("/work/alpha", "src/main.ts")).resolves.toEqual([
      { kind: "added", startLine: 2, endLine: 3 },
    ]);
    expect(api.fileLineChanges).toHaveBeenCalledWith("/work/alpha", "src/main.ts");
  });

  it("marks nothing when the backend refuses, quietly", async () => {
    vi.mocked(api.fileLineChanges).mockRejectedValue({ kind: "notAGitRepository", message: "not a git repository" });

    await expect(readLineChanges("/work/alpha", "src/main.ts")).resolves.toEqual([]);
    expect(console.warn).not.toHaveBeenCalled();
  });

  it("marks nothing on an unexpected failure, and logs it", async () => {
    const failure = new Error("boom");
    vi.mocked(api.fileLineChanges).mockRejectedValue(failure);

    await expect(readLineChanges("/work/alpha", "src/main.ts")).resolves.toEqual([]);
    expect(console.warn).toHaveBeenCalledWith("cannot read the line changes", failure);
  });
});
