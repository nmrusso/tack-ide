import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/files/adapters/filesApi";
import { useFileTreeStore } from "../stores/fileTreeStore";
import { findFilesByName } from "./findFiles";

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return { isFilesCommandError: actual.isFilesCommandError, findFiles: vi.fn() };
});

const ROOT = "/work/app";

beforeEach(() => {
  useFileTreeStore.setState({ showHidden: true, showIgnored: true });
  vi.mocked(api.findFiles).mockReset();
});

describe("find files by name", () => {
  it("searches under the root with the tree's hidden and ignored toggles", async () => {
    vi.mocked(api.findFiles).mockResolvedValue([]);
    useFileTreeStore.setState({ showHidden: false, showIgnored: true });

    await findFilesByName(ROOT, "main");

    expect(api.findFiles).toHaveBeenCalledWith(ROOT, "main", { showHidden: false, showIgnored: true });
  });

  it("never offers git's own files, and keeps the backend's order", async () => {
    vi.mocked(api.findFiles).mockResolvedValue([
      { name: "main.ts", path: `${ROOT}/src/main.ts`, relativePath: "src/main.ts" },
      { name: "HEAD", path: `${ROOT}/.git/HEAD`, relativePath: ".git/HEAD" },
      { name: ".git", path: `${ROOT}/sub/.git`, relativePath: "sub/.git" },
      { name: "main.rs", path: `${ROOT}/crates/x/main.rs`, relativePath: "crates/x/main.rs" },
    ]);

    const matches = await findFilesByName(ROOT, "main");

    expect(matches.map((match) => match.relativePath)).toEqual(["src/main.ts", "crates/x/main.rs"]);
  });

  it("rejects when the backend does", async () => {
    vi.mocked(api.findFiles).mockRejectedValue(new Error("ipc down"));

    await expect(findFilesByName(ROOT, "main")).rejects.toThrow("ipc down");
  });
});
