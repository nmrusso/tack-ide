import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useAgentsStore } from "@/features/agents";
import { agentRun } from "@/features/agents/testing";
import { forgetTreeContext, remapOpenFiles, type OpenFile } from "@/features/files";
import { useProjectsStore, useWorkContextStore } from "@/features/projects";
import { alpha } from "@/features/projects/testing";
import { useSessionLocationStore, useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { useToastsStore } from "@/shared/state/toasts";
import { settle } from "@/shared/testing/settle";
import { followSessionMove, followWorkContext } from "./workContextFollowers";

vi.mock("@/features/files", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/files")>()),
  forgetTreeContext: vi.fn(),
  remapOpenFiles: vi.fn(() => Promise.resolve([])),
}));

const ROOT = "/work/alpha";
const FEAT = `${ROOT}/.worktrees/feat`;
const sessions = useSessionsStore.getState;
let stop: () => void = () => undefined;

beforeEach(() => {
  vi.mocked(remapOpenFiles).mockClear();
  vi.mocked(forgetTreeContext).mockClear();
  useProjectsStore.setState({ projects: [alpha], activeProjectId: alpha.id });
  sessions().upsert(session("a", { projectId: alpha.id, cwd: ROOT }));
  sessions().upsert(session("b", { projectId: alpha.id, cwd: ROOT, tabOrder: 1 }));
  sessions().activate("a");
  stop = followWorkContext();
});

afterEach(() => {
  stop();
});

describe("the panels follow the active session's moves", () => {
  it("take its open editors to the same relative paths, warning about an unsaved one left behind", async () => {
    const unsaved = { name: "app.ts" } as OpenFile;
    vi.mocked(remapOpenFiles).mockResolvedValueOnce([unsaved]);

    followSessionMove("a", FEAT);
    await settle();

    expect(remapOpenFiles).toHaveBeenCalledWith(ROOT, FEAT);
    expect(useToastsStore.getState().toasts.map((t) => t.message)).toEqual([
      `app.ts has unsaved changes, so it stays open in ${ROOT}.`,
    ]);
  });

  it("drop a picked worktree instead, its editors staying where they are", () => {
    useWorkContextStore.getState().pin(alpha.id, { path: FEAT, sessionId: "a", agentId: null });
    useSessionLocationStore.getState().set("a", { cwd: ROOT, branch: "main", source: { kind: "launched" }, since: null });

    followSessionMove("a", `${ROOT}/.worktrees/fix`);

    expect(useWorkContextStore.getState().pinned[alpha.id]).toBeUndefined();
    expect(remapOpenFiles).not.toHaveBeenCalled();
  });

  it("ignore another session's move, and the session's while one of its subagents is selected", () => {
    followSessionMove("b", FEAT);
    useAgentsStore.setState({ runs: { a: [agentRun({ id: "x", sessionId: "a" })] } });
    useAgentsStore.getState().select("a", "x");
    followSessionMove("a", FEAT);

    expect(remapOpenFiles).not.toHaveBeenCalled();
  });
});

describe("a closed session", () => {
  it("leaves no remembered file tree, until the followers stop", () => {
    announceSessionClosed("a");
    expect(forgetTreeContext).toHaveBeenCalledWith("session:a");

    stop();
    announceSessionClosed("b");
    expect(forgetTreeContext).toHaveBeenCalledTimes(1);
  });
});
