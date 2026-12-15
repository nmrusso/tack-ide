import { act, renderHook } from "@testing-library/react";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectView } from "@/bindings";
import * as api from "@/features/projects/adapters/worktreesApi";
import type { ProjectWorktree, ProjectWorktreesChange } from "@/features/projects/domain/types";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { useWorktreesStore } from "@/features/projects/ui/stores/worktreesStore";
import { emitProjectTrustChanged, resetProjectsApiFake } from "../../adapters/projectsApi.fake";
import { useProjectsEvents } from "./useProjectsEvents";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/projects/adapters/worktreesApi");
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("../../adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);

const alpha: ProjectView = { id: "p-alpha", name: "alpha", root: "/work/alpha", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };
const wt = (path: string, branch: string | null, isMain = false): ProjectWorktree => ({
  path,
  branch,
  head: null,
  isMain,
  locked: false,
  prunable: false,
});
const MAIN = wt("/work/alpha", "main", true);
const FEAT = wt("/work/alpha/.claude/worktrees/feat", "feat");

let emit: (change: ProjectWorktreesChange) => void = () => undefined;
const flush = () =>
  act(async () => {
    await flushPromises();
  });

beforeEach(() => {
  resetProjectsApiFake();
  vi.mocked(api.listProjectWorktrees).mockResolvedValue([MAIN, FEAT]);
  vi.mocked(api.onProjectWorktreesChanged).mockImplementation((listener) => {
    emit = listener;
    return Promise.resolve(() => undefined);
  });
});

const mount = () =>
  renderHook(() => {
    useProjectsEvents();
  }, { wrapper: StrictMode });

describe("useProjectsEvents", () => {
  it("lists a project's worktrees when it opens, and forgets them when it closes", async () => {
    const { unmount } = mount();
    act(() => {
      useProjectsStore.setState({ projects: [alpha] });
    });
    await flush();

    expect(api.listProjectWorktrees).toHaveBeenCalledWith(alpha.id);
    expect(useWorktreesStore.getState().byProject[alpha.id]).toEqual([MAIN, FEAT]);

    act(() => {
      useProjectsStore.setState({ projects: [] });
    });
    expect(useWorktreesStore.getState().byProject).toEqual({});
    unmount();
  });

  it("takes each event's whole list, even over a read still on its way", async () => {
    useProjectsStore.setState({ projects: [alpha] });
    let answer: (list: ProjectWorktree[]) => void = () => undefined;
    vi.mocked(api.listProjectWorktrees).mockReturnValue(new Promise((resolve) => (answer = resolve)));
    const { unmount } = mount();
    await flush();

    act(() => {
      emit({ projectId: alpha.id, worktrees: [MAIN] });
    });
    answer([MAIN, FEAT]);
    await flush();

    expect(useWorktreesStore.getState().byProject[alpha.id]).toEqual([MAIN]);
    unmount();
  });

  it("takes a project's trust as each event says, until unmounted", async () => {
    useProjectsStore.setState({ projects: [alpha] });
    const trusted = () => useProjectsStore.getState().projects[0]?.trusted;
    const { unmount } = mount();
    await flush();

    emitProjectTrustChanged({ projectId: alpha.id, trusted: false });
    expect(trusted()).toBe(false);
    emitProjectTrustChanged({ projectId: "p-other", trusted: true });
    expect(trusted()).toBe(false);
    unmount();
    emitProjectTrustChanged({ projectId: alpha.id, trusted: true });

    expect(trusted()).toBe(false);
  });

  it("stops following projects once unmounted", async () => {
    const { unmount } = mount();
    await flush();
    unmount();

    useProjectsStore.setState({ projects: [alpha] });
    await flush();

    expect(api.listProjectWorktrees).not.toHaveBeenCalled();
  });
});
