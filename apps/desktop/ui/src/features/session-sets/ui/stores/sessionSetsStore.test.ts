import { describe, expect, it, vi } from "vitest";
import * as api from "@/features/session-sets/adapters/sessionSetsApi";
import type { SessionSetView } from "@/features/session-sets/domain/types";
import { findSet, setsOf, useSessionSetsStore } from "./sessionSetsStore";

vi.mock("@/features/session-sets/adapters/sessionSetsApi", () => ({ listSessionSets: vi.fn() }));

function setView(id: string, updatedAt: number, sessionIds: (string | null)[] = [null]): SessionSetView {
  return {
    id,
    projectId: "p",
    kind: "group",
    name: id,
    createdAt: 0,
    updatedAt,
    sessionCount: sessionIds.length,
    entries: sessionIds.map((sessionId, index) => ({
      layoutSlot: `slot-${index}`,
      name: null,
      provider: "claude",
      launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
      dangerous: false,
      cwd: "/p",
      sessionId,
    })),
    layoutJson: "null",
  };
}

const store = () => useSessionSetsStore.getState();

describe("sessionSetsStore", () => {
  it("keeps only the answer to the latest listing of a project", async () => {
    let answerFirst: (sets: SessionSetView[]) => void = () => undefined;
    vi.mocked(api.listSessionSets)
      .mockImplementationOnce(() => new Promise((resolve) => { answerFirst = resolve; }))
      .mockResolvedValueOnce([setView("new", 2)]);

    const first = store().load("p");
    await store().load("p");
    answerFirst([setView("old", 1)]);
    await first;

    expect(setsOf(store(), "p").map((s) => s.id)).toEqual(["new"]);
  });

  it("keeps a listing failure from clearing what was listed", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.listSessionSets).mockResolvedValueOnce([setView("a", 1)]).mockRejectedValueOnce(new Error("ipc"));

    await store().load("p");
    await store().load("p");

    expect(setsOf(store(), "p").map((s) => s.id)).toEqual(["a"]);
  });

  it("puts a saved set first and drops a deleted one", () => {
    store().put(setView("a", 1));
    store().put(setView("b", 5));
    store().put({ ...setView("a", 9), name: "renamed" });

    expect(setsOf(store(), "p").map((s) => s.name)).toEqual(["renamed", "b"]);
    expect(findSet("b")?.updatedAt).toBe(5);
    store().drop("b");
    expect(findSet("b")).toBeUndefined();
  });
});
