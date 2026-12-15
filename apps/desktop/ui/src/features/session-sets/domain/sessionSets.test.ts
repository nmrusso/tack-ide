import { describe, expect, it } from "vitest";
import { activeSetOf, groupSetsOf, isSetActive, openSessionOf, savedSessionOf, savedSessionsOf } from "./sessionSets";
import type { SessionSetView } from "./types";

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

describe("session sets", () => {
  it("the active set holds an open session; the most recently saved wins", () => {
    const sets = [setView("newer", 3, ["s-2"]), setView("older", 1, ["s-1", "s-2"]), setView("parked", 2)];

    expect(activeSetOf(sets, new Set(["s-1"]))?.id).toBe("older");
    expect(activeSetOf(sets, new Set(["s-2"]))?.id).toBe("newer");
    expect(activeSetOf(sets, new Set(["s-9"]))).toBeNull();
  });

  it("tells sets from sessions saved for later, whose one session is nobody's active set", () => {
    const later: SessionSetView = { ...setView("later", 2, ["s-1"]), kind: "single" };
    const group = setView("group", 1, ["s-1"]);

    expect(groupSetsOf([later, group])).toEqual([group]);
    expect(savedSessionsOf([later, group])).toEqual([later]);
    expect(savedSessionOf(later)?.sessionId).toBe("s-1");
    expect(savedSessionOf(group)).toBeUndefined();
    expect(activeSetOf([later], new Set(["s-1"]))).toBeNull();
    expect(activeSetOf([later, group], new Set(["s-1"]))?.id).toBe("group");
  });

  it("a saved session is open when its conversation is, or the session itself when it has none", () => {
    const [entry] = setView("later", 1, ["s-1"]).entries;
    if (!entry) throw new Error("no entry");
    const open = [
      { id: "s-1", provider: "claude" as const, providerSessionId: "other" },
      { id: "s-2", provider: "codex" as const, providerSessionId: "conv" },
      { id: "s-3", provider: "claude" as const, providerSessionId: "conv" },
    ];

    expect(openSessionOf({ ...entry, conversationId: "conv" }, open)?.id).toBe("s-3");
    expect(openSessionOf({ ...entry, conversationId: "gone" }, open)).toBeUndefined();
    expect(openSessionOf(entry, open)?.id).toBe("s-1");
  });

  it("a set is active while one of its sessions is open", () => {
    expect(isSetActive(setView("a", 1, [null, "s-1"]), new Set(["s-1"]))).toBe(true);
    expect(isSetActive(setView("a", 1, [null, "s-1"]), new Set(["s-2"]))).toBe(false);
  });
});
