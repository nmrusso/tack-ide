import { renderHook, waitFor } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import * as api from "../../adapters/filesApi";
import { emitFilesChanged, resetFilesApiFake } from "../../adapters/filesApi.fake";
import { useRecent, useSessionFiles } from "./useSessionFiles";

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) =>
  (await import("../../adapters/filesApi.fake")).mockFilesApi(importOriginal));

it("tracks recent documents across renames and deletions without the panel being mounted", async () => {
  resetFilesApiFake();
  const { unmount } = renderHook(() => { useSessionFiles("test-session", "/app", true); });
  await waitFor(() => { expect(api.watchRoot).toHaveBeenCalledWith("/app"); });
  const file = (name: string) => ({
    path: "/app/" + name, name, kind: "file" as const, symlink: false, hidden: false, ignored: false, size: 3,
  });
  const recent = () => useRecent.getState()["test-session"];
  vi.mocked(api.listDirectory).mockResolvedValue([file("a.csv")]);
  emitFilesChanged({ root: "/app", paths: ["/app/a.csv", "/app/src.ts"] });
  await waitFor(() => { expect(recent()).toEqual(["/app/a.csv"]); });
  vi.mocked(api.listDirectory).mockResolvedValue([file("b.csv")]);
  emitFilesChanged({ root: "/app", paths: ["/app/a.csv", "/app/b.csv"] });
  await waitFor(() => { expect(recent()).toEqual(["/app/b.csv"]); });
  vi.mocked(api.listDirectory).mockResolvedValue([]);
  emitFilesChanged({ root: "/app", paths: ["/app/b.csv"] });
  await waitFor(() => { expect(recent()).toEqual([]); });
  unmount();
  await waitFor(() => { expect(api.unwatchRoot).toHaveBeenCalledWith("/app"); });
});
