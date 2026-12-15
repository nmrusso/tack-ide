import { describe, expect, it, vi } from "vitest";
import { agentRun } from "@/features/agents/testing";
import * as api from "@/features/runs/adapters/runsApi";
import type { RunView } from "@/features/runs/domain/types";
import type { WorkContext } from "@/features/projects";
import { runConfiguration, runView } from "../../domain/runs.fixtures";
import { runContextOf, sessionRunContextOf } from "./runContext";
import { useRunsStore } from "./runsStore";
import { chosenConfiguration, configurationsKey, isRunLive, previewedRun, runOf, runsOfOwner } from "../../domain/runs";

vi.mock("@/features/runs/adapters/runsApi", async (importOriginal) =>
  (await import("@/features/runs/adapters/runsApi.fake")).mockRunsApi(importOriginal),
);

const FEATURE = "/work/alpha/.claude/worktrees/feature";

function context(overrides: Partial<WorkContext> = {}): WorkContext {
  return {
    sessionId: "s-a",
    sessionName: "Claude 1",
    agentId: null,
    projectId: "p-alpha",
    cwd: "/work/alpha",
    branch: "main",
    pinned: false,
    locked: false,
    autoCwd: "/work/alpha",
    key: "session:s-a",
    origin: null,
    ...overrides,
  };
}

const worktrees = [
  { path: "/work/alpha", branch: "main", head: null, isMain: true, locked: false, prunable: false },
  { path: FEATURE, branch: "feature", head: null, isMain: false, locked: false, prunable: false },
];

describe("runs", () => {
  it("is live while running, stopping or restarting", () => {
    expect(isRunLive(runView({ id: "r1" }))).toBe(true);
    expect(isRunLive(runView({ id: "r1", status: "stopping" }))).toBe(true);
    expect(isRunLive(runView({ id: "r1", status: "restarting" }))).toBe(true);
    expect(isRunLive(runView({ id: "r1", status: "exited", exitCode: 0 }))).toBe(false);
    expect(isRunLive(runView({ id: "r1", status: "failed" }))).toBe(false);
  });

  it("finds a configuration's run in a worktree, and a session's or a subagent's runs", () => {
    const runs = [
      runView({ id: "r1" }),
      runView({ id: "r2", worktree: FEATURE, subagentId: "ag-1" }),
      runView({ id: "r3", configurationKey: "package:storybook", name: "storybook" }),
    ];
    expect(runOf(runs, "p-alpha", "package:dev", FEATURE)?.id).toBe("r2");
    expect(runOf(runs, "p-alpha", "package:dev", "/work/alpha")?.id).toBe("r1");
    expect(runsOfOwner(runs, "s-a", null).map((r) => r.id)).toEqual(["r1", "r3"]);
    expect(runsOfOwner(runs, "s-a", "ag-1").map((r) => r.id)).toEqual(["r2"]);
  });

  it("previews the followed run of a worktree, else its newest live one with a page", () => {
    const runs = [
      runView({ id: "old", url: null }),
      runView({ id: "web" }),
      runView({ id: "api", url: null, configurationKey: "package:api" }),
      runView({ id: "other", worktree: FEATURE }),
    ];
    expect(previewedRun(runs, "/work/alpha", undefined)?.id).toBe("web");
    expect(previewedRun(runs, "/work/alpha", "api")?.id).toBe("api");
    // Following a run of another worktree does not count here.
    expect(previewedRun(runs, "/work/alpha", "other")?.id).toBe("web");
    expect(previewedRun([runView({ id: "done", status: "stopped" })], "/work/alpha", undefined)?.id).toBe("done");
    expect(previewedRun(runs, "/elsewhere", undefined)).toBeUndefined();
  });

  it("runs the chosen configuration, else the first one listed", () => {
    const list = [runConfiguration({ key: "package:dev", name: "dev" }), runConfiguration({ key: "package:test", name: "test" })];
    expect(chosenConfiguration(list, "package:test")?.key).toBe("package:test");
    expect(chosenConfiguration(list, "package:gone")?.key).toBe("package:dev");
    expect(chosenConfiguration([], undefined)).toBeUndefined();
  });

  it("lists a context's configurations, keeping the last list while reading again or when it fails", async () => {
    vi.mocked(api.listRunConfigurations).mockResolvedValueOnce([runConfiguration({ key: "package:dev", name: "dev" })]);
    await useRunsStore.getState().loadConfigurations("p-alpha", FEATURE);
    const key = configurationsKey("p-alpha", FEATURE);
    expect(useRunsStore.getState().configurations[key]).toMatchObject({ state: "loaded", items: [{ key: "package:dev" }] });
    expect(api.listRunConfigurations).toHaveBeenCalledWith("p-alpha", FEATURE);

    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.listRunConfigurations).mockRejectedValueOnce(new Error("broken"));
    await useRunsStore.getState().loadConfigurations("p-alpha", FEATURE);
    expect(useRunsStore.getState().configurations[key]).toMatchObject({ state: "failed", items: [{ key: "package:dev" }] });
  });

  it("keeps a runs-changed heard while listing (it is newer)", async () => {
    let answer: (runs: RunView[]) => void = () => undefined;
    vi.mocked(api.listRuns).mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
    const loading = useRunsStore.getState().load();
    useRunsStore.getState().setRuns([runView({ id: "live" })]);
    answer([runView({ id: "stale" })]);
    await loading;
    expect(useRunsStore.getState().runs.map((r) => r.id)).toEqual(["live"]);
  });
});

describe("run context", () => {
  it("is the session's worktree (its root, even from a folder inside it)", () => {
    expect(runContextOf(context({ cwd: `${FEATURE}/src` }), undefined, worktrees)).toEqual({
      projectId: "p-alpha",
      sessionId: "s-a",
      subagent: null,
      worktree: FEATURE,
    });
  });

  it("is the selected subagent's when the context shows its worktree", () => {
    const selected = agentRun({ id: "ag-1", sessionId: "s-a", activeWorktree: `${FEATURE}/web` });
    expect(runContextOf(context({ cwd: FEATURE }), selected, worktrees)).toMatchObject({
      subagent: { id: "ag-1" },
      worktree: FEATURE,
    });
    // Pinned elsewhere: the context is the pinned worktree, the session's own.
    expect(runContextOf(context({ cwd: "/work/alpha", pinned: true }), selected, worktrees)).toMatchObject({
      subagent: null,
      worktree: "/work/alpha",
    });
  });

  it("needs a session", () => {
    expect(runContextOf(context({ sessionId: null }), undefined, worktrees)).toBeNull();
    expect(runContextOf(null, undefined, worktrees)).toBeNull();
  });

  it("of a session not active: where it works", () => {
    expect(
      sessionRunContextOf({ id: "s-b", projectId: "p-alpha", cwd: "/work/alpha", activeWorktree: FEATURE }, undefined, worktrees),
    ).toEqual({ projectId: "p-alpha", sessionId: "s-b", subagent: null, worktree: FEATURE });
  });

  it("of a session not active: where its main agent last reported first, as the context reads it", () => {
    expect(
      sessionRunContextOf(
        { id: "s-b", projectId: "p-alpha", cwd: "/work/alpha", activeWorktree: FEATURE },
        { cwd: "/work/alpha/src" },
        worktrees,
      ),
    ).toEqual({ projectId: "p-alpha", sessionId: "s-b", subagent: null, worktree: "/work/alpha" });
  });
});
