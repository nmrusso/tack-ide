import { describe, expect, it, vi } from "vitest";
import { handleSessionChange } from "@/features/sessions/ui/actions/sessionActions";
import { session } from "@/features/sessions/domain/sessions.fixtures";
import { useSessionLocationStore } from "./sessionLocationStore";
import { useSessionsStore } from "./sessionsStore";
import { onSessionMoved } from "./sessionMoves";

vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);

const FEAT = "/work/alpha/.worktrees/feat";

describe("the session-moved hook", () => {
  it("tells each listener where a session moved, while the old location is still the recorded one", () => {
    useSessionsStore.getState().upsert(session("a", { cwd: "/work/alpha" }));
    const seen: [string, string, string | undefined][] = [];
    const stop = onSessionMoved((sessionId, to) => {
      seen.push([sessionId, to, useSessionLocationStore.getState().locations[sessionId]?.cwd]);
    });

    handleSessionChange({ change: "locationChanged", sessionId: "a", cwd: FEAT, branch: "feat", source: { kind: "agent", tool: "EnterWorktree" }, since: null });

    expect(seen).toEqual([["a", FEAT, undefined]]);
    expect(useSessionLocationStore.getState().locations.a?.cwd).toBe(FEAT);

    stop();
    handleSessionChange({ change: "locationChanged", sessionId: "a", cwd: "/work/alpha", branch: "main", source: { kind: "agent", tool: null }, since: null });
    expect(seen).toHaveLength(1);
  });

  it("keeps telling the others when one listener throws", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const heard = vi.fn();
    const stopBroken = onSessionMoved(() => {
      throw new Error("broken");
    });
    const stop = onSessionMoved(heard);

    handleSessionChange({ change: "locationChanged", sessionId: "a", cwd: FEAT, branch: null, source: { kind: "launched" }, since: null });

    expect(heard).toHaveBeenCalledWith("a", FEAT);
    expect(warn).toHaveBeenCalled();
    stopBroken();
    stop();
    warn.mockRestore();
  });
});
