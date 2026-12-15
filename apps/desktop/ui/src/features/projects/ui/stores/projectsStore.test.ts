import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectCommandError, ProjectView, RecentProjectView } from "@/bindings";
import * as api from "@/features/projects/adapters/projectsApi";
import { useProjectsStore } from "./projectsStore";

vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isProjectCommandError: actual.isProjectCommandError,
    pickFolder: vi.fn(),
    openProject: vi.fn(),
    closeProject: vi.fn(),
    listOpenProjects: vi.fn(),
    listRecentProjects: vi.fn(),
  };
});

const alpha: ProjectView = { id: "p-alpha", name: "alpha", root: "/work/alpha", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };
const beta: ProjectView = { id: "p-beta", name: "beta", root: "/work/beta", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };
const gamma: ProjectView = { id: "p-gamma", name: "gamma", root: "/work/gamma", worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true };

const store = () => useProjectsStore.getState();

function rejection(kind: ProjectCommandError["kind"]): ProjectCommandError {
  return { kind, message: `backend says ${kind}` };
}

/** Next folder the picker returns, then the project the backend answers for it. */
function picks(project: ProjectView) {
  vi.mocked(api.pickFolder).mockResolvedValueOnce(project.root);
  vi.mocked(api.openProject).mockResolvedValueOnce(project);
}

beforeEach(() => {
  vi.mocked(api.closeProject).mockResolvedValue(undefined);
});

describe("projects store: loading", () => {
  it("starts unloaded with no project", () => {
    expect(store().loaded).toBe(false);
    expect(store().projects).toEqual([]);
    expect(store().activeProjectId).toBeNull();
  });

  it("loads the projects the backend has open and makes the first one active", async () => {
    vi.mocked(api.listOpenProjects).mockResolvedValue([alpha, beta]);

    await store().load();

    expect(store().loaded).toBe(true);
    expect(store().projects).toEqual([alpha, beta]);
    expect(store().activeProjectId).toBe(alpha.id);
  });

  it("is loaded (with no project) even when the backend cannot list them", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.listOpenProjects).mockRejectedValue(new Error("ipc down"));

    await store().load();

    expect(store().loaded).toBe(true);
    expect(store().projects).toEqual([]);
  });
});

describe("projects store: opening a folder", () => {
  it("opens the picked folder as the active project", async () => {
    picks(alpha);

    await store().openFolder();

    expect(api.openProject).toHaveBeenCalledWith(alpha.root);
    expect(store().projects).toEqual([alpha]);
    expect(store().activeProjectId).toBe(alpha.id);
    expect(store().opening).toBe(false);
  });

  it("does nothing when the picker is cancelled", async () => {
    vi.mocked(api.pickFolder).mockResolvedValueOnce(null);

    await store().openFolder();

    expect(api.openProject).not.toHaveBeenCalled();
    expect(store().projects).toEqual([]);
    expect(store().error).toBeNull();
  });

  it("adds another project after the open ones and activates it", async () => {
    picks(alpha);
    picks(beta);

    await store().openFolder();
    await store().openFolder();

    expect(store().projects.map((p) => p.id)).toEqual([alpha.id, beta.id]);
    expect(store().activeProjectId).toBe(beta.id);
  });

  it("re-opening an open folder activates and expands it instead of adding it twice", async () => {
    picks(alpha);
    picks(beta);
    await store().openFolder();
    await store().openFolder();
    store().toggleCollapsed(alpha.id);
    picks(alpha);

    await store().openFolder();

    expect(store().projects.map((p) => p.id)).toEqual([alpha.id, beta.id]);
    expect(store().activeProjectId).toBe(alpha.id);
    expect(store().isCollapsed(alpha.id)).toBe(false);
  });

  it("keeps the backend's error kind and the path it was opening", async () => {
    vi.mocked(api.pickFolder).mockResolvedValueOnce("/work/gone");
    vi.mocked(api.openProject).mockRejectedValueOnce(rejection("pathNotFound"));

    await store().openFolder();

    expect(store().error).toEqual({ action: "open", kind: "pathNotFound", path: "/work/gone" });
    expect(store().projects).toEqual([]);
    expect(store().opening).toBe(false);
  });

  it("reports a failing picker as unexpected", async () => {
    vi.mocked(api.pickFolder).mockRejectedValueOnce(new Error("no portal"));

    await store().openFolder();

    expect(store().error).toEqual({ action: "open", kind: "unexpected", path: null });
  });

  it("clears the last error on a new attempt", async () => {
    vi.mocked(api.pickFolder).mockResolvedValueOnce("/work/file.txt");
    vi.mocked(api.openProject).mockRejectedValueOnce(rejection("notADirectory"));
    await store().openFolder();
    picks(alpha);

    await store().openFolder();

    expect(store().error).toBeNull();
  });

  it("ignores a second request while a folder is being picked", async () => {
    let choose: (path: string | null) => void = () => undefined;
    vi.mocked(api.pickFolder).mockReturnValueOnce(
      new Promise((resolve) => {
        choose = resolve;
      }),
    );

    const first = store().openFolder();
    expect(store().opening).toBe(true);
    await store().openFolder();
    choose(null);
    await first;

    expect(api.pickFolder).toHaveBeenCalledTimes(1);
  });
});

describe("projects store: active, collapse and close", () => {
  beforeEach(async () => {
    vi.mocked(api.listOpenProjects).mockResolvedValue([alpha, beta, gamma]);
    await store().load();
  });

  it("activates a project", () => {
    store().setActive(gamma.id);
    expect(store().activeProjectId).toBe(gamma.id);
  });

  it("collapses and expands a project", () => {
    store().toggleCollapsed(beta.id);
    expect(store().isCollapsed(beta.id)).toBe(true);
    expect(store().isCollapsed(alpha.id)).toBe(false);

    store().toggleCollapsed(beta.id);
    expect(store().isCollapsed(beta.id)).toBe(false);
  });

  it("closes a project in the backend and drops it", async () => {
    store().setActive(alpha.id);

    await store().closeProject(beta.id);

    expect(api.closeProject).toHaveBeenCalledWith(beta.id);
    expect(store().projects.map((p) => p.id)).toEqual([alpha.id, gamma.id]);
    expect(store().activeProjectId).toBe(alpha.id);
  });

  it("closing the active project activates the next one, or the previous one when it was last", async () => {
    store().setActive(beta.id);
    await store().closeProject(beta.id);
    expect(store().activeProjectId).toBe(gamma.id);

    await store().closeProject(gamma.id);
    expect(store().activeProjectId).toBe(alpha.id);

    await store().closeProject(alpha.id);
    expect(store().activeProjectId).toBeNull();
    expect(store().projects).toEqual([]);
  });

  it("forgets the collapsed state of a closed project", async () => {
    store().toggleCollapsed(beta.id);
    await store().closeProject(beta.id);
    vi.mocked(api.pickFolder).mockResolvedValueOnce(beta.root);
    vi.mocked(api.openProject).mockResolvedValueOnce(beta);

    await store().openFolder();

    expect(store().isCollapsed(beta.id)).toBe(false);
  });

  it("drops a project the backend no longer knows", async () => {
    vi.mocked(api.closeProject).mockRejectedValueOnce(rejection("notFound"));

    await store().closeProject(beta.id);

    expect(store().projects.map((p) => p.id)).toEqual([alpha.id, gamma.id]);
    expect(store().error).toBeNull();
  });

  it("keeps the project and reports why when closing fails", async () => {
    vi.mocked(api.closeProject).mockRejectedValueOnce(rejection("invalidInput"));

    await store().closeProject(beta.id);

    expect(store().projects).toHaveLength(3);
    expect(store().error).toEqual({ action: "close", kind: "invalidInput", path: beta.root });
  });

  it("dismisses the error", async () => {
    vi.mocked(api.closeProject).mockRejectedValueOnce(rejection("inaccessible"));
    await store().closeProject(beta.id);

    store().dismissError();

    expect(store().error).toBeNull();
  });
});

describe("projects store: recent projects", () => {
  const recentAlpha: RecentProjectView = { ...alpha, isOpen: false, lastOpenedAt: 2_000 };
  const recentBeta: RecentProjectView = { ...beta, isOpen: true, lastOpenedAt: 1_000 };

  it("loads the recent projects as the backend orders them", async () => {
    vi.mocked(api.listRecentProjects).mockResolvedValueOnce([recentAlpha, recentBeta]);

    await store().loadRecents();

    expect(store().recents).toEqual([recentAlpha, recentBeta]);
  });

  it("keeps no recents when they cannot be read", async () => {
    vi.mocked(api.listRecentProjects).mockRejectedValueOnce(new Error("bridge down"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    await store().loadRecents();

    expect(store().recents).toEqual([]);
  });

  it("reopens a recent project by its folder, without the picker, as the active one", async () => {
    vi.mocked(api.openProject).mockResolvedValueOnce(alpha);

    await store().openPath(alpha.root);

    expect(api.pickFolder).not.toHaveBeenCalled();
    expect(api.openProject).toHaveBeenCalledWith(alpha.root);
    expect(store().projects).toEqual([alpha]);
    expect(store().activeProjectId).toBe(alpha.id);
  });

  it("reports why a recent project could not be reopened, with its folder", async () => {
    vi.mocked(api.openProject).mockRejectedValueOnce(rejection("pathNotFound"));

    await store().openPath("/work/gone");

    expect(store().error).toEqual({ action: "open", kind: "pathNotFound", path: "/work/gone" });
    expect(store().opening).toBe(false);
  });

  it("names a read-only database as such", async () => {
    vi.mocked(api.openProject).mockRejectedValueOnce(rejection("storageReadOnly"));

    await store().openPath(alpha.root);

    expect(store().error?.kind).toBe("storageReadOnly");
  });
});
