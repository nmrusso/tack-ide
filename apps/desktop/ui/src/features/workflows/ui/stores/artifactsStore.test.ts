import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/workflows/adapters/workflowsApi";
import {
  FEATURE_PATH,
  installFakeBackend,
  PLAN_PATH,
  ROOT,
  sddBackend,
  task,
  type FakeWorkflowsBackend,
} from "@/features/workflows/adapters/workflowsApi.fake";
import { KEPT_ROWS, LOADING_TIMEOUT_MS, useArtifactsStore } from "./artifactsStore";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/workflows/adapters/workflowsApi", async (importOriginal) => {
  const fake = await import("@/features/workflows/adapters/workflowsApi.fake");
  return fake.mockWorkflowsApi(importOriginal);
});

let backend: FakeWorkflowsBackend;

const state = () => useArtifactsStore.getState();
const currentLocation = { root: ROOT, branch: null, sessionName: null };
/** Where the reads after `resolveWorkflow` go: with the ticket it answered. */
const withTicket = { ...currentLocation, ticket: "m7-workflows" };

/** Makes the next `resolveWorkflow` wait until the returned function answers it (with `backend.workflow`). */
function holdNextResolve(): () => void {
  const workflow = backend.workflow;
  if ("kind" in workflow) throw new Error("hold a workflow, not an error");
  let release: (() => void) | undefined;
  vi.mocked(api.resolveWorkflow).mockImplementationOnce(
    () =>
      new Promise((resolve) => {
        release = () => {
          resolve(workflow);
        };
      }),
  );
  return () => {
    release?.();
  };
}

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  backend = sddBackend();
  installFakeBackend(api, backend);
});

describe("artifacts store", () => {
  it("loads the workflow, the artifacts and every task list of a root, then watches it", async () => {
    await state().open(ROOT);

    expect(state().status).toBe("ready");
    expect(state().workflow?.ticket?.id).toBe("m7-workflows");
    expect(state().artifacts.map((a) => a.id)).toEqual(["plan", "feature", "tests", "other"]);
    expect(state().taskLists.map((list) => list.path)).toEqual([PLAN_PATH]);
    expect(api.resolveWorkflow).toHaveBeenCalledWith(currentLocation);
    expect(api.listArtifacts).toHaveBeenCalledWith(withTicket);
    expect(api.readTaskLists).toHaveBeenCalledWith(withTicket, [{ artifactId: "plan", path: PLAN_PATH }]);
    expect(api.watchArtifacts).toHaveBeenCalledWith(withTicket);
    expect(backend.watched).toEqual([ROOT]);
  });

  it("is noProfile without a profile, and still watches (for the profile to appear)", async () => {
    backend.workflow = { root: ROOT, branch: "main", profile: null, ticket: null };

    await state().open(ROOT);

    expect(state().status).toBe("noProfile");
    expect(api.listArtifacts).not.toHaveBeenCalled();
    expect(backend.watched).toEqual([ROOT]);
  });

  it("opening the same place again without a profile reads nothing until the profile changes", async () => {
    backend.workflow = { root: ROOT, branch: "main", profile: null, ticket: null };
    await state().open(ROOT);
    expect(api.resolveWorkflow).toHaveBeenCalledTimes(1);

    await state().open(ROOT);
    expect(api.resolveWorkflow).toHaveBeenCalledTimes(1);
    expect(api.listArtifacts).not.toHaveBeenCalled();

    state().handleChanged({ root: ROOT, paths: [".tack/workflow.toml"] });
    await vi.waitFor(() => {
      expect(api.resolveWorkflow).toHaveBeenCalledTimes(2);
    });
  });

  it("keeps the backend's error (kind and message) for an invalid or newer profile", async () => {
    backend.workflow = { kind: "invalidProfile", message: "unknown key `foo` at line 3" };
    await state().open(ROOT);
    expect(state().status).toBe("error");
    expect(state().error).toEqual({ kind: "invalidProfile", message: "unknown key `foo` at line 3" });

    backend.workflow = { kind: "unsupportedVersion", message: "version 2 is newer than 1" };
    await state().refresh();
    expect(state().error?.kind).toBe("unsupportedVersion");
  });

  it("refetches on a change of its root only, and drops nothing that was shown", async () => {
    await state().open(ROOT);
    const ticked = [task("T1 Build the backend", "done"), task("T2 Build the panel", "done")];
    backend.taskLists[PLAN_PATH] = {
      artifactId: "plan",
      path: PLAN_PATH,
      exists: true,
      progress: { done: 2, total: 2, blocked: 0, current: null },
      tasks: ticked,
      isCut: false,
    };

    state().handleChanged({ root: "/work/other", paths: [PLAN_PATH] });
    await vi.waitFor(() => {
      expect(api.resolveWorkflow).toHaveBeenCalledTimes(1);
    });
    state().handleChanged({ root: ROOT, paths: [PLAN_PATH] });

    await vi.waitFor(() => {
      expect(state().taskLists[0]?.progress.done).toBe(2);
    });
    expect(state().status).toBe("ready");
  });

  it("re-watches when the profile appears so the artifact folders are followed too", async () => {
    backend.workflow = { root: ROOT, branch: "m7-workflows", profile: null, ticket: null };
    await state().open(ROOT);
    expect(api.watchArtifacts).toHaveBeenCalledTimes(1);

    backend.workflow = {
      root: ROOT,
      branch: "m7-workflows",
      profile: { name: "SDD", version: 1 },
      ticket: { id: "m7-workflows", url: null },
    };
    await state().refresh();
    expect(state().status).toBe("ready");
    expect(api.watchArtifacts).toHaveBeenCalledTimes(2);

    await state().refresh();
    expect(api.watchArtifacts).toHaveBeenCalledTimes(2);
  });

  it("on a change of the project's setting (no paths), refetches and watches again", async () => {
    await state().open(ROOT);
    expect(api.watchArtifacts).toHaveBeenCalledTimes(1);

    state().handleChanged({ root: ROOT, paths: [] });

    await vi.waitFor(() => {
      expect(api.watchArtifacts).toHaveBeenCalledTimes(2);
    });
    expect(api.resolveWorkflow).toHaveBeenCalledTimes(2);
  });

  it("reads the feature folders and resolves everything with the one picked", async () => {
    backend.features = {
      dir: "specs",
      features: [
        { name: "002-albums", modifiedMs: 2 },
        { name: "001-photos", modifiedMs: 1 },
      ],
      current: "002-albums",
      branchFeature: null,
    };
    await state().open(ROOT);
    expect(state().features?.current).toBe("002-albums");
    expect(api.listFeatures).toHaveBeenCalledWith(currentLocation);

    await state().pickFeature("001-photos");

    const picked = { ...currentLocation, feature: "001-photos" };
    expect(state().pickedFeature).toBe("001-photos");
    expect(api.resolveWorkflow).toHaveBeenLastCalledWith(picked);
    expect(api.listArtifacts).toHaveBeenLastCalledWith({ ...picked, ticket: "m7-workflows" });
    expect(api.listFeatures).toHaveBeenLastCalledWith(picked);
    expect(api.watchArtifacts).toHaveBeenLastCalledWith({ ...picked, ticket: "m7-workflows" });

    await state().pickFeature(null);
    expect(api.resolveWorkflow).toHaveBeenLastCalledWith(currentLocation);
  });

  it("without a ticket the reads go without one", async () => {
    backend.workflow = { root: ROOT, branch: "main", profile: { name: "SDD", version: 1 }, ticket: null };
    await state().open(ROOT);
    expect(api.listArtifacts).toHaveBeenCalledWith(currentLocation);
  });

  it("resolves with the ticket picked among the candidates, and back to Auto", async () => {
    backend.workflow = {
      root: ROOT,
      branch: "topic",
      profile: { name: "SDD", version: 1 },
      ticket: { id: "ABC-3", url: null },
      ticketCandidates: ["ABC-3", "ABC-2"],
    };
    await state().open(ROOT);
    expect(api.listArtifacts).toHaveBeenLastCalledWith({ ...currentLocation, ticket: "ABC-3" });

    backend.workflow = { ...backend.workflow, ticket: { id: "ABC-2", url: null } };
    await state().pickTicket("ABC-2");

    expect(state().pickedTicket).toBe("ABC-2");
    expect(api.resolveWorkflow).toHaveBeenLastCalledWith({ ...currentLocation, ticket: "ABC-2" });
    expect(api.listArtifacts).toHaveBeenLastCalledWith({ ...currentLocation, ticket: "ABC-2" });
    expect(api.watchArtifacts).toHaveBeenLastCalledWith({ ...currentLocation, ticket: "ABC-2" });

    await state().pickTicket(null);
    expect(state().pickedTicket).toBeNull();
    expect(api.resolveWorkflow).toHaveBeenLastCalledWith(currentLocation);
  });

  it("has no feature folders when the profile has no {feature} or they cannot be listed", async () => {
    await state().open(ROOT);
    expect(state().features?.dir).toBeNull();

    backend.features = { kind: "io", message: "denied" };
    await state().refresh();
    expect(state().features).toBeNull();
    expect(state().status).toBe("ready");
  });

  it("opens one document at a time and reloads it on refresh", async () => {
    await state().open(ROOT);

    await state().toggleDocument(FEATURE_PATH);
    expect(state().openDocument).toMatchObject({ path: FEATURE_PATH, status: "ready" });
    expect(state().openDocument?.content).toContain("# Feature");

    backend.documents[FEATURE_PATH] = "# Feature v2";
    await state().refresh();
    expect(state().openDocument?.content).toBe("# Feature v2");

    await state().toggleDocument(FEATURE_PATH);
    expect(state().openDocument).toBeNull();
  });

  it("unwatches on close and ignores answers that arrive after it", async () => {
    let release: (() => void) | undefined;
    vi.mocked(api.resolveWorkflow).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          release = () => {
            resolve({ root: ROOT, branch: "x", profile: null, ticket: null });
          };
        }),
    );
    const opening = state().open(ROOT);
    state().close();
    release?.();
    await opening;

    expect(state().root).toBeNull();
    expect(state().status).toBe("idle");
    expect(api.watchArtifacts).not.toHaveBeenCalled();
    expect(api.unwatchArtifacts).toHaveBeenCalledWith(ROOT);
  });

  it("never stays loading: a backend that does not answer in time shows a timeout error", async () => {
    vi.useFakeTimers();
    const release = holdNextResolve();
    const opening = state().open(ROOT);
    expect(state().status).toBe("loading");

    await vi.advanceTimersByTimeAsync(LOADING_TIMEOUT_MS - 1);
    expect(state().status).toBe("loading");
    await vi.advanceTimersByTimeAsync(1);
    expect(state().status).toBe("error");
    expect(state().error?.kind).toBe("timeout");

    release();
    await opening;
    expect(state().status).toBe("ready");
    expect(state().error).toBeNull();
  });

  it("a load that answers in time leaves no timeout behind", async () => {
    vi.useFakeTimers();
    await state().open(ROOT);
    await vi.advanceTimersByTimeAsync(LOADING_TIMEOUT_MS * 2);
    expect(state().status).toBe("ready");
  });

  it("changes while loading do not throw the load away: it ends, then reads once more", async () => {
    const release = holdNextResolve();
    const opening = state().open(ROOT);
    state().handleChanged({ root: ROOT, paths: [PLAN_PATH] });
    state().handleChanged({ root: ROOT, paths: [PLAN_PATH] });
    state().handleChanged({ root: ROOT, paths: [] });

    release();
    await opening;
    await vi.waitFor(() => {
      expect(api.resolveWorkflow).toHaveBeenCalledTimes(2);
    });
    expect(state().status).toBe("ready");
    await flushPromises();
    expect(api.resolveWorkflow).toHaveBeenCalledTimes(2);
  });

  it("an error while loading ends in the error state, never in loading", async () => {
    backend.workflow = { kind: "git", message: "git timed out" };
    await state().open(ROOT);
    expect(state().status).toBe("error");
    expect(state().error?.kind).toBe("git");
  });

  it("flags live updates as off when the folder cannot be watched", async () => {
    vi.mocked(api.watchArtifacts).mockRejectedValueOnce({ kind: "watch", message: "inotify limit" });

    await state().open(ROOT);

    expect(state().status).toBe("ready");
    expect(state().watchFailed).toBe(true);
  });

  it("watches again on Try again after a failed watch, and live updates resume", async () => {
    vi.mocked(api.watchArtifacts).mockRejectedValueOnce({ kind: "watch", message: "inotify limit" });
    await state().open(ROOT);
    expect(state().watchFailed).toBe(true);
    expect(backend.watched).toEqual([]);

    await state().refresh();

    expect(api.watchArtifacts).toHaveBeenCalledTimes(2);
    expect(api.watchArtifacts).toHaveBeenLastCalledWith(withTicket);
    expect(backend.watched).toEqual([ROOT]);
    expect(state().watchFailed).toBe(false);

    await state().refresh();
    expect(api.watchArtifacts).toHaveBeenCalledTimes(2);

    backend.taskLists[PLAN_PATH] = {
      artifactId: "plan",
      path: PLAN_PATH,
      exists: true,
      progress: { done: 2, total: 2, blocked: 0, current: null },
      tasks: [task("T1 Build the backend", "done"), task("T2 Build the panel", "done")],
      isCut: false,
    };
    state().handleChanged({ root: ROOT, paths: [PLAN_PATH] });
    await vi.waitFor(() => {
      expect(state().taskLists[0]?.progress.done).toBe(2);
    });
  });

  it("opening the same place again retries a watch that failed", async () => {
    vi.mocked(api.watchArtifacts).mockRejectedValueOnce({ kind: "watch", message: "inotify limit" });
    await state().open(ROOT);
    expect(state().watchFailed).toBe(true);

    await state().open(ROOT);

    expect(api.watchArtifacts).toHaveBeenCalledTimes(2);
    expect(state().watchFailed).toBe(false);
  });
});

describe("task lists of one refresh", () => {
  /** `count` task files of one glob artifact, each with its list. */
  function manyLists(count: number) {
    const paths = Array.from({ length: count }, (_, n) => `plans/${String(n)}.md`);
    const progress = { done: 0, total: 1, blocked: 0, current: null };
    backend.artifacts = [
      { id: "plans", label: "Plans", kind: "tasks", missingVariable: null, files: paths.map((path) => ({ path, exists: true, progress })) },
    ];
    backend.taskLists = Object.fromEntries(
      paths.map((path) => [path, { artifactId: "plans", path, exists: true, progress, tasks: [task("One", "pending")], isCut: false }]),
    );
  }

  it("are asked for in one call, however many files there are, and only the last answer is kept", async () => {
    manyLists(500);
    await state().open(ROOT);
    expect(api.readTaskLists).toHaveBeenCalledTimes(1);
    expect(state().taskLists).toHaveLength(500);

    manyLists(2);
    await state().refresh();
    expect(api.readTaskLists).toHaveBeenCalledTimes(2);
    expect(state().taskLists).toHaveLength(2);
  });

  it("are not asked for by a refresh that a newer one replaced", async () => {
    await state().open(ROOT);
    vi.mocked(api.readTaskLists).mockClear();

    let answer: () => void = () => undefined;
    vi.mocked(api.listArtifacts).mockReturnValueOnce(
      new Promise((resolve) => {
        answer = () => {
          resolve({ artifacts: backend.artifacts, isCut: false });
        };
      }),
    );
    const replaced = state().pickFeature("a");
    await flushPromises();
    await state().pickFeature("b");
    answer();
    await replaced;

    expect(api.readTaskLists).toHaveBeenCalledTimes(1);
    expect(api.readTaskLists).toHaveBeenCalledWith({ ...withTicket, feature: "b" }, expect.anything());
  });

  it("keep whether the listing and the lists were cut, until an answer that was not", async () => {
    backend.isCut = true;
    backend.taskListsCut = true;
    await state().open(ROOT);
    expect(state()).toMatchObject({ isCut: true, taskListsCut: true });

    state().close();
    expect(state()).toMatchObject({ isCut: false, taskListsCut: false });
    const opening = state().open(ROOT);
    expect(state()).toMatchObject({ status: "ready", isCut: true, taskListsCut: true });
    await opening;

    backend.isCut = false;
    backend.taskListsCut = false;
    await state().refresh();
    expect(state()).toMatchObject({ isCut: false, taskListsCut: false });
  });
});

describe("closed sessions", () => {
  const one = { branch: "one", sessionName: "one" };
  const two = { branch: "two", sessionName: "two" };

  /** Opens a place, lets it load, and leaves it (what it showed is kept for the next visit). */
  async function visit(scope: { branch: string | null; sessionName: string | null }, holder: string | null) {
    await state().open(ROOT, scope, holder);
    state().close();
  }

  it("forgets what a closed session's places showed; other sessions' and session-less places stay", async () => {
    await visit(one, "s-1");
    await visit(two, "s-2");
    await visit({ branch: null, sessionName: null }, null);
    expect(Object.keys(state().snapshots)).toHaveLength(3);

    announceSessionClosed("s-1");

    expect(Object.keys(state().snapshots)).toHaveLength(2);
    void state().open(ROOT, one, "s-3");
    expect(state().status).toBe("loading");
    state().close();
    void state().open(ROOT, two, "s-2");
    expect(state().status).toBe("ready");
  });

  it("keeps the places left last when together they hold very many tasks, and every ordinary one", async () => {
    for (let place = 0; place < 20; place += 1) await visit({ branch: `small-${String(place)}`, sessionName: null }, null);
    expect(Object.keys(state().snapshots)).toHaveLength(20);

    const list = backend.taskLists[PLAN_PATH];
    if (list === undefined) throw new Error("the SDD backend has a plan");
    const tasks = Array.from({ length: KEPT_ROWS * 0.6 }, (_, n) => task("One", "pending", 0, n));
    backend.taskLists[PLAN_PATH] = { ...list, tasks };
    await visit(one, null);
    await visit(two, null);

    expect(Object.keys(state().snapshots)).toEqual([expect.stringContaining("two")]);
  });

  it("does not keep the place a closed session was showing when the panel leaves it", async () => {
    await state().open(ROOT, one, "s-1");

    announceSessionClosed("s-1");
    state().close();

    expect(state().snapshots).toEqual({});
  });
});
