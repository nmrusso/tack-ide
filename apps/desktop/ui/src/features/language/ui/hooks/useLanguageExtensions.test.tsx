import type { Extension } from "@codemirror/state";
import { act, renderHook, waitFor } from "@testing-library/react";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { useProjectsStore } from "@/features/projects";
import { alpha, resetProjectsApiFake } from "@/features/projects/testing";
import { settle } from "@/shared/testing/settle";
import { languageExtensions } from "../actions/languageExtensions";
import { useLanguageExtensions } from "./useLanguageExtensions";

vi.mock("../actions/languageExtensions", () => ({ languageExtensions: vi.fn() }));
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
const projectsApi = await vi.importMock<typeof import("@/features/projects/adapters/projectsApi")>("@/features/projects/adapters/projectsApi");

beforeEach(() => {
  resetProjectsApiFake();
  vi.mocked(languageExtensions).mockReset();
});

/** The backend's answer about the folder changes, and the app hears of it. */
async function trustBecomes(trusted: boolean) {
  vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted, projectId: alpha.id });
  act(() => {
    useProjectsStore.getState().applyTrust(alpha.id, trusted);
  });
  await settle();
}

describe("useLanguageExtensions", () => {
  it("asks for the language extensions of the file in its root, once under StrictMode, and returns them", async () => {
    const extensions: Extension[] = [[]];
    vi.mocked(languageExtensions).mockResolvedValue(extensions);

    const { result } = renderHook(() => useLanguageExtensions("/work/alpha", "/work/alpha/src/app.ts"), {
      wrapper: StrictMode,
    });

    expect(result.current).toEqual([]);
    await waitFor(() => {
      expect(result.current).toBe(extensions);
    });
    expect(languageExtensions).toHaveBeenCalledTimes(1);
    expect(languageExtensions).toHaveBeenCalledWith({ root: "/work/alpha", path: "/work/alpha/src/app.ts" });
  });

  it("asks again when the folder's trust changes, and not for another change of the projects", async () => {
    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted: false, projectId: alpha.id });
    vi.mocked(languageExtensions).mockResolvedValue([]);
    const { result } = renderHook(() => useLanguageExtensions("/work/alpha", "/work/alpha/src/app.ts"));
    await settle();
    expect(languageExtensions).toHaveBeenCalledTimes(1);

    const extensions: Extension[] = [[]];
    vi.mocked(languageExtensions).mockResolvedValue(extensions);
    await trustBecomes(true);
    expect(result.current).toBe(extensions);
    expect(languageExtensions).toHaveBeenCalledTimes(2);

    // Another project's change: the folder is read again, its server is not asked for.
    await trustBecomes(true);
    expect(projectsApi.getFolderTrust).toHaveBeenCalledTimes(3);
    expect(languageExtensions).toHaveBeenCalledTimes(2);

    vi.mocked(languageExtensions).mockResolvedValue([]);
    await trustBecomes(false);
    expect(result.current).toEqual([]);
  });

  it("does not keep an answer given before the trust changed", async () => {
    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted: false, projectId: alpha.id });
    let answerLate: (extensions: Extension[]) => void = () => undefined;
    vi.mocked(languageExtensions).mockReturnValueOnce(new Promise((resolve) => (answerLate = resolve)));
    const { result } = renderHook(() => useLanguageExtensions("/work/alpha", "/work/alpha/src/app.ts"));
    await settle();

    const extensions: Extension[] = [[]];
    vi.mocked(languageExtensions).mockResolvedValue(extensions);
    await trustBecomes(true);
    answerLate([]);
    await settle();

    expect(result.current).toBe(extensions);
  });

  it("still asks when the backend cannot say whether the folder is trusted", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(projectsApi.getFolderTrust).mockRejectedValue(new Error("ipc down"));
    const extensions: Extension[] = [[]];
    vi.mocked(languageExtensions).mockResolvedValue(extensions);

    const { result } = renderHook(() => useLanguageExtensions("/work/alpha", "/work/alpha/src/app.ts"));

    await waitFor(() => {
      expect(result.current).toBe(extensions);
    });
  });
});
