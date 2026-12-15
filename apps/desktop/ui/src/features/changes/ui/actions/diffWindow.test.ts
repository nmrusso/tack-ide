import { act } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as windowApi from "@/features/changes/adapters/diffWindowApi";
import { changeSet, fileChange } from "@/features/changes/domain/changes.fixtures";
import { uncommittedDiff } from "@/features/changes/domain/diffSources";
import type { DiffWindowState } from "@/features/changes/domain/types";
import { useToastsStore } from "@/shared/state/toasts";
import { useChangesStore } from "../stores/changesStore";
import { useDiffWindowStore } from "../stores/diffWindowStore";
import { followMainWindow, popOutDiff } from "./diffWindow";

vi.mock("@/features/changes/adapters/diffWindowApi");

const source = uncommittedDiff(changeSet(), fileChange("src/app.ts", "modified"));

beforeEach(() => {
  vi.mocked(windowApi.openDiffWindow).mockResolvedValue(undefined);
  vi.mocked(windowApi.sendDiffWindowState).mockResolvedValue(undefined);
  vi.mocked(windowApi.onDiffWindowReady).mockResolvedValue(() => undefined);
  vi.mocked(windowApi.onDiffWindowClosed).mockResolvedValue(() => undefined);
  useChangesStore.setState({ diff: { source, status: "ready", left: null, right: null, error: null } });
});

describe("popping the diff out", () => {
  it("opens the window titled after the file, and records no failure", async () => {
    await act(() => popOutDiff());

    expect(windowApi.openDiffWindow).toHaveBeenCalledWith("Diff: src/app.ts");
    expect(useDiffWindowStore.getState()).toMatchObject({ open: true, failure: null });
  });

  it("records why the window could not open; the UI says it in the user's language", async () => {
    vi.mocked(windowApi.openDiffWindow).mockRejectedValueOnce(new Error("no"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    await act(() => popOutDiff());

    expect(useDiffWindowStore.getState()).toMatchObject({ open: false, failure: "cannotOpen", stopFollowing: null });
    expect(useToastsStore.getState().toasts).toEqual([
      expect.objectContaining({ tone: "warning", message: "The diff could not open in a new window." }),
    ]);
  });

  it("forgets the failure once the window opens", async () => {
    vi.mocked(windowApi.openDiffWindow).mockRejectedValueOnce(new Error("no"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    await act(() => popOutDiff());

    await act(() => popOutDiff());

    expect(useDiffWindowStore.getState()).toMatchObject({ open: true, failure: null });
  });
});

describe("the diff's own window", () => {
  it("follows what the main window says, asks for it once listening, and closes with it", async () => {
    let state: (next: DiffWindowState) => void = () => undefined;
    let mainClosed: () => void = () => undefined;
    vi.mocked(windowApi.onDiffWindowState).mockImplementation((listener) => {
      state = listener;
      return Promise.resolve(() => undefined);
    });
    vi.mocked(windowApi.onMainWindowClosed).mockImplementation((listener) => {
      mainClosed = listener;
      return Promise.resolve(() => undefined);
    });
    vi.mocked(windowApi.announceDiffWindowReady).mockResolvedValue(undefined);
    vi.mocked(windowApi.closeThisWindow).mockResolvedValue(undefined);
    const shown = vi.fn();

    const stop = followMainWindow(shown);
    await act(() => Promise.resolve());
    await vi.waitFor(() => {
      expect(windowApi.announceDiffWindowReady).toHaveBeenCalledOnce();
    });

    const next = { source, mode: "unified", review: null } as const;
    state(next);
    expect(shown).toHaveBeenCalledWith(next);
    mainClosed();
    expect(windowApi.closeThisWindow).toHaveBeenCalledOnce();
    stop();
  });
});
