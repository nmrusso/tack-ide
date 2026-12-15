import { act, renderHook } from "@testing-library/react";
import { createElement, StrictMode, type ReactNode } from "react";
import { describe, expect, it } from "vitest";
import { useAgentsStore } from "@/features/agents";
import { agentRun } from "@/features/agents/testing";
import { currentWorkContext, useProjectsStore, useWorkContext, type ProjectWorktree } from "@/features/projects";
import { alpha, beta } from "@/features/projects/testing";
import { useSessionsStore } from "@/features/sessions";
import { session as sessionView } from "@/features/sessions/testing";
import { activeContext, activeContextOf, activeWorktreePaths } from "./activeContext";

const ROOT = "/work/alpha";
const FEAT = `${ROOT}/.claude/worktrees/feat`;
const FIX = `${ROOT}/.claude/worktrees/fix`;
const wt = (path: string, branch: string | null, isMain = false): ProjectWorktree => ({
  path,
  branch,
  head: null,
  isMain,
  locked: false,
  prunable: false,
});
const WORKTREES = [wt(ROOT, "main", true), wt(FEAT, "feat"), wt(FIX, "fix")];

const session = { id: "s-a", projectId: "p", name: "api", cwd: ROOT };
const base = {
  sessions: { sessions: [session], activeId: "s-a" },
  locations: { "s-a": { cwd: ROOT, branch: "main" } },
  projects: { projects: [{ id: "p", root: ROOT }], activeProjectId: "p" },
  worktrees: { p: WORKTREES },
};
const atFeat = { locations: { "s-a": { cwd: FEAT, branch: "feat" } } };
const sessionPin = (path: string) => ({ p: { path, sessionId: "s-a", agentId: null } });

describe("active context: Auto", () => {
  it("is the session's own folder: where its main agent works", () => {
    expect(activeContextOf(base)).toMatchObject({ cwd: ROOT, branch: "main", pinned: false, locked: false });
    expect(activeContextOf({ ...base, ...atFeat })).toMatchObject({ cwd: FEAT, branch: "feat", locked: true });
  });

  it("is the session's active worktree, else its launch folder, while its folder is not known yet", () => {
    const sessions = { sessions: [{ ...session, activeWorktree: FEAT }], activeId: "s-a" };
    expect(activeContextOf({ ...base, sessions, locations: {} })).toMatchObject({ cwd: FEAT });
    expect(activeContextOf({ ...base, locations: {} })).toMatchObject({ cwd: ROOT });
  });

  it("is the selected subagent's worktree over the session's folder", () => {
    expect(activeContextOf({ ...base, selectedAgent: { id: "x", worktree: FIX } })).toMatchObject({
      cwd: FIX,
      branch: "fix",
      agentId: "x",
      locked: true,
    });
  });

  it("is the session's folder for a selected subagent with no work attributed yet", () => {
    expect(activeContextOf({ ...base, selectedAgent: { id: "x", worktree: null } })).toMatchObject({
      cwd: ROOT,
      agentId: "x",
    });
  });

  it("is the project's root without an active session", () => {
    const sessions = { sessions: [], activeId: null };
    expect(activeContextOf({ ...base, sessions })).toMatchObject({ sessionId: null, cwd: ROOT, branch: "main" });
  });
});

describe("active context: pinned", () => {
  it("shows the picked worktree while the session works in the main checkout", () => {
    expect(activeContextOf({ ...base, pinned: sessionPin(FIX) })).toMatchObject({
      cwd: FIX,
      branch: "fix",
      pinned: true,
      locked: false,
      // Where Auto is, for "Back to api".
      autoCwd: ROOT,
    });
  });

  it("counts for nothing while the session or the selected subagent works in a linked worktree", () => {
    expect(activeContextOf({ ...base, ...atFeat, pinned: sessionPin(FIX) })).toMatchObject({
      cwd: FEAT,
      pinned: false,
      locked: true,
    });
    const pin = { p: { path: ROOT, sessionId: "s-a", agentId: "x" } };
    expect(activeContextOf({ ...base, selectedAgent: { id: "x", worktree: FIX }, pinned: pin })).toMatchObject({
      cwd: FIX,
      pinned: false,
    });
  });

  it("belongs to the selection it was made under: another session or subagent does not see it", () => {
    expect(activeContextOf({ ...base, selectedAgent: { id: "x", worktree: null }, pinned: sessionPin(FIX) })).toMatchObject({
      cwd: ROOT,
      pinned: false,
    });
    const other = { p: { path: FIX, sessionId: "s-b", agentId: null } };
    expect(activeContextOf({ ...base, pinned: other })).toMatchObject({ cwd: ROOT, pinned: false });
  });

  it("falls back to Auto once the pinned worktree is gone", () => {
    expect(activeContextOf({ ...base, worktrees: { p: WORKTREES.slice(0, 1) }, pinned: sessionPin(FEAT) })).toMatchObject({
      cwd: ROOT,
      pinned: false,
    });
  });
});

describe("active worktrees", () => {
  it("are where each session works and where each running subagent works", () => {
    const runs = {
      "s-a": [
        agentRun({ id: "x", activeWorktree: FIX }),
        agentRun({ id: "y", activeWorktree: `${ROOT}/src`, status: { state: "done" } }),
      ],
    };
    expect([...activeWorktreePaths(WORKTREES, [session], { "s-a": { cwd: FEAT } }, runs)].sort()).toEqual([FEAT, FIX]);
  });

  it("count a session at its own folder, never where its subagents work", () => {
    const runs = { "s-a": [agentRun({ id: "x", activeWorktree: FIX })] };
    const paths = activeWorktreePaths(WORKTREES, [session], { "s-a": { cwd: `${ROOT}/src` } }, runs);
    expect([...paths].sort()).toEqual([ROOT, FIX]);
    expect([...activeWorktreePaths(WORKTREES, [session], { "s-a": { cwd: `${FEAT}/src` } }, {})]).toEqual([FEAT]);
  });
});

describe("active context: the files UI's root", () => {
  it("is the active session's folder, else the active project's root", () => {
    useProjectsStore.setState({ projects: [alpha, beta], activeProjectId: beta.id });
    const sessions = useSessionsStore.getState;
    const context = () => activeContextOf({ sessions: sessions(), locations: {}, projects: useProjectsStore.getState() });
    expect(context()).toMatchObject({ sessionId: null, cwd: "/work/beta", key: "project:p-beta" });

    sessions().upsert(sessionView("a", { name: null, cwd: "/work/alpha/worktree" }));
    sessions().activate("a");

    expect(context()).toMatchObject({ sessionId: "a", cwd: "/work/alpha/worktree", branch: null, key: "session:a" });
    expect(
      activeContextOf({
        sessions: sessions(),
        locations: { a: { cwd: "/work/alpha/.worktrees/x", branch: "x" } },
        projects: useProjectsStore.getState(),
      }),
    ).toMatchObject({ cwd: "/work/alpha/.worktrees/x", branch: "x" });
  });
});

describe("active context: what the workbench provides to the features below it", () => {
  const strict = ({ children }: { children: ReactNode }) => createElement(StrictMode, null, children);

  it("is the context it computes, now and live, following a session switch and a subagent selection", () => {
    useProjectsStore.setState({ projects: [alpha], activeProjectId: alpha.id });
    const sessions = useSessionsStore.getState;
    sessions().upsert(sessionView("a", { cwd: ROOT }));
    sessions().upsert(sessionView("b", { cwd: FEAT, tabOrder: 1 }));
    sessions().activate("a");
    const { result } = renderHook(() => useWorkContext(), { wrapper: strict });
    expect(currentWorkContext()).toEqual(activeContext());
    expect(result.current).toMatchObject({ sessionId: "a", cwd: ROOT });

    act(() => {
      sessions().activate("b");
    });
    expect(result.current).toMatchObject({ sessionId: "b", cwd: FEAT });
    expect(currentWorkContext()).toMatchObject({ sessionId: "b", cwd: FEAT });

    act(() => {
      useAgentsStore.setState({ runs: { b: [agentRun({ id: "x", sessionId: "b", activeWorktree: FIX })] } });
      useAgentsStore.getState().select("b", "x");
    });
    expect(result.current).toMatchObject({ sessionId: "b", agentId: "x", cwd: FIX });
  });

  it("re-renders nothing on a status tick of the active session", () => {
    useProjectsStore.setState({ projects: [alpha], activeProjectId: alpha.id });
    useSessionsStore.getState().upsert(sessionView("a", { cwd: ROOT }));
    let renders = 0;
    const { result } = renderHook(() => {
      renders += 1;
      return useWorkContext();
    });
    const before = result.current;
    const rendered = renders;

    act(() => {
      useSessionsStore.getState().setStatus("a", { state: "working" });
    });

    expect(result.current).toBe(before);
    expect(renders).toBe(rendered);
  });
});
