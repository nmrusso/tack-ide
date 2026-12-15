import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/inbox/adapters/inboxApi";
import { inboxGroups, inboxItems, pendingCount, requestKey } from "@/features/inbox/domain/requests";
import type { PendingRequest } from "@/features/inbox/domain/types";
import { useInboxStore } from "./inboxStore";
import { pendingRequest } from "../../domain/pendingRequests.fixtures";

vi.mock("@/features/inbox/adapters/inboxApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isInboxCommandError: actual.isInboxCommandError,
    listPendingRequests: vi.fn(),
    answerPendingRequest: vi.fn(),
    onPendingRequestsChanged: vi.fn(),
  };
});

const store = () => useInboxStore.getState();
const ids = () => inboxItems(store().bySession).map((r) => r.id);

beforeEach(() => {
  vi.mocked(api.answerPendingRequest).mockResolvedValue(undefined);
});

describe("inbox store: the list", () => {
  it("lists every session's requests, grouped by session, the session waiting longest first", async () => {
    vi.mocked(api.listPendingRequests).mockResolvedValue([
      pendingRequest({ id: "r1", sessionId: "s-2", receivedAt: 10 }),
      pendingRequest({ id: "r2", sessionId: "s-1", receivedAt: 20 }),
      pendingRequest({ id: "r3", sessionId: "s-2", receivedAt: 30 }),
    ]);

    await store().load();

    expect(inboxGroups(store().bySession).map((g) => [g.sessionId, g.requests.map((r) => r.id)])).toEqual([
      ["s-2", ["r1", "r3"]],
      ["s-1", ["r2"]],
    ]);
    expect(pendingCount(store().bySession)).toBe(3);
    expect(store().loaded).toBe(true);
  });

  it("replaces a session's list on pending-requests-changed; an empty list removes the session", () => {
    store().apply({ sessionId: "s-1", requests: [pendingRequest({ id: "r1" }), pendingRequest({ id: "r2" })] });
    store().apply({ sessionId: "s-1", requests: [pendingRequest({ id: "r2" })] });
    expect(ids()).toEqual(["r2"]);

    store().apply({ sessionId: "s-1", requests: [] });
    expect(store().bySession).toEqual({});
  });

  it("keeps what was heard live while listing (events are the latest word)", async () => {
    let resolve: (requests: PendingRequest[]) => void = () => undefined;
    vi.mocked(api.listPendingRequests).mockReturnValue(
      new Promise((r) => {
        resolve = r;
      }),
    );
    const loading = store().load();
    store().apply({ sessionId: "s-1", requests: [] });
    store().apply({ sessionId: "s-3", requests: [pendingRequest({ id: "live", sessionId: "s-3" })] });
    resolve([pendingRequest({ id: "stale", sessionId: "s-1" }), pendingRequest({ id: "r2", sessionId: "s-2" })]);
    await loading;

    expect(ids().sort()).toEqual(["live", "r2"]);
  });

  it("stays usable when listing fails", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.listPendingRequests).mockRejectedValue(new Error("down"));

    await store().load();

    expect(store().bySession).toEqual({});
  });
});

describe("inbox store: answering", () => {
  beforeEach(() => {
    store().apply({
      sessionId: "s-1",
      requests: [pendingRequest({ id: "r1" }), pendingRequest({ id: "r2" }), pendingRequest({ id: "r3" })],
    });
    store().open({ sessionId: "s-1", requestId: "r2" });
  });

  it("sends the answer, drops the request and moves to the one after it", async () => {
    await store().answer("s-1", "r2", { kind: "allow" });

    expect(api.answerPendingRequest).toHaveBeenCalledWith("s-1", "r2", { kind: "allow" });
    expect(ids()).toEqual(["r1", "r3"]);
    expect(store().current).toBe(requestKey("s-1", "r3"));
  });

  it("drops a request answered elsewhere (notFound, gone) without a word", async () => {
    vi.mocked(api.answerPendingRequest).mockRejectedValueOnce({ kind: "gone", message: "answered in the terminal" });
    await store().answer("s-1", "r2", { kind: "allow" });
    vi.mocked(api.answerPendingRequest).mockRejectedValueOnce({ kind: "notFound", message: "no such request" });
    await store().answer("s-1", "r3", { kind: "deny", message: "" });

    expect(ids()).toEqual(["r1"]);
    expect(store().errors).toEqual({});
    expect(store().current).toBe(requestKey("s-1", "r1"));
  });

  it("keeps a refused answer's request, with why", async () => {
    vi.mocked(api.answerPendingRequest).mockRejectedValueOnce({ kind: "invalidAnswer", message: "unknown suggestion" });

    await store().answer("s-1", "r2", { kind: "allowAlways", suggestion: 4 });

    expect(ids()).toEqual(["r1", "r2", "r3"]);
    expect(store().errors[requestKey("s-1", "r2")]).toEqual({ kind: "invalidAnswer", message: "unknown suggestion" });
  });

  it("never sends a second answer while the first is on its way", async () => {
    let finish: () => void = () => undefined;
    vi.mocked(api.answerPendingRequest).mockReturnValueOnce(
      new Promise((r) => {
        finish = r;
      }),
    );

    const first = store().answer("s-1", "r2", { kind: "allow" });
    expect(store().sending[requestKey("s-1", "r2")]).toBe(true);
    await store().answer("s-1", "r2", { kind: "deny", message: "" });
    finish();
    await first;

    expect(api.answerPendingRequest).toHaveBeenCalledTimes(1);
    expect(store().sending).toEqual({});
  });

  it("moves on when the current request is answered in the terminal", () => {
    store().apply({ sessionId: "s-1", requests: [pendingRequest({ id: "r1" }), pendingRequest({ id: "r3" })] });

    expect(store().current).toBe(requestKey("s-1", "r3"));
  });
});

describe("inbox store: opening", () => {
  beforeEach(() => {
    store().apply({ sessionId: "s-1", requests: [pendingRequest({ id: "r1", receivedAt: 1 })] });
    store().apply({
      sessionId: "s-2",
      requests: [pendingRequest({ id: "r2", sessionId: "s-2", receivedAt: 2 }), pendingRequest({ id: "r3", sessionId: "s-2", receivedAt: 3 })],
    });
  });

  it("opens on the oldest request, or on a session's first one", () => {
    store().open();
    expect(store().isOpen).toBe(true);
    expect(store().current).toBe(requestKey("s-1", "r1"));

    store().close();
    store().open({ sessionId: "s-2" });
    expect(store().current).toBe(requestKey("s-2", "r2"));
  });

  it("moves through every request with next and previous, across sessions, without wrapping", () => {
    store().open();
    store().move(1);
    store().move(1);
    expect(store().current).toBe(requestKey("s-2", "r3"));
    store().move(1);
    expect(store().current).toBe(requestKey("s-2", "r3"));
    store().move(-1);
    expect(store().current).toBe(requestKey("s-2", "r2"));
  });

  it("keeps each request's deny message and question answers until it is answered", async () => {
    const key = requestKey("s-1", "r1");
    store().setDenyMessage(key, "use pnpm");
    store().setQuestionDraft(key, 1, { picked: ["lint"], own: "" });
    expect(store().denyMessages[key]).toBe("use pnpm");
    expect(store().questionDrafts[key]).toEqual({ 1: { picked: ["lint"], own: "" } });

    await store().answer("s-1", "r1", { kind: "deny", message: "use pnpm" });
    expect(store().denyMessages).toEqual({});
    expect(store().questionDrafts).toEqual({});
  });
});
