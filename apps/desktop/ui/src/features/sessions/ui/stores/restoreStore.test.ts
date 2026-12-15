import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/sessions/adapters/restoreApi";
import type { RestorableSession, RestoredSession } from "@/features/sessions/domain/types";
import { useRestoreStore, type RestoreFn } from "./restoreStore";

vi.mock("@/features/sessions/adapters/restoreApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isSessionCommandError: actual.isSessionCommandError,
    listRestorableSessions: vi.fn(),
    restoreSession: vi.fn(),
    discardRestorableSessions: vi.fn(),
  };
});

function restorable(id: string, overrides: Partial<RestorableSession> = {}): RestorableSession {
  return {
    id,
    name: null,
    provider: "claude",
    projectId: "p-alpha",
    projectName: "alpha",
    projectRoot: "/work/alpha",
    projectOpen: true,
    cwd: "/work/alpha",
    status: { state: "interrupted" },
    lastActiveAt: 1_000,
    restorable: true,
    notRestorableReason: null,
    ...overrides,
  };
}

function restored(id: string): RestoredSession {
  return {
    id,
    projectId: "p-alpha",
    provider: "claude",
    name: null,
    cwd: "/work/alpha",
    providerSessionId: "uuid",
    status: { state: "running" },
    tabOrder: 0,
    launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
    dangerous: false,
  };
}

const s1 = restorable("s1");
const s2 = restorable("s2", { provider: "codex" });
const blocked = restorable("s3", {
  provider: "codex",
  restorable: false,
  notRestorableReason: "providerSessionUnknown",
});

const store = () => useRestoreStore.getState();
/** A backend `SessionCommandError`, as an `Error` carrying its `kind`. */
function commandError(kind: string): Error {
  return Object.assign(new Error(kind), { kind });
}

const succeed: RestoreFn = (id) => Promise.resolve(restored(id));

async function opened(sessions: RestorableSession[]) {
  vi.mocked(api.listRestorableSessions).mockResolvedValueOnce(sessions);
  await store().load();
}

beforeEach(() => {
  vi.mocked(api.discardRestorableSessions).mockResolvedValue(undefined);
});

describe("restore store: loading", () => {
  it("opens with every restorable session selected, the others not", async () => {
    await opened([s1, s2, blocked]);

    expect(store().phase).toBe("open");
    expect(store().selectedIds).toEqual(["s1", "s2"]);
  });

  it("stays closed when the previous run left nothing open", async () => {
    await opened([]);

    expect(store().phase).toBe("closed");
  });

  it("asks once per run (StrictMode mounts twice)", async () => {
    vi.mocked(api.listRestorableSessions).mockResolvedValue([s1]);

    await Promise.all([store().load(), store().load()]);
    await store().load();

    expect(api.listRestorableSessions).toHaveBeenCalledTimes(1);
  });

  it("stays closed when the list cannot be read", async () => {
    vi.mocked(api.listRestorableSessions).mockRejectedValueOnce(new Error("bridge down"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    await store().load();

    expect(store().phase).toBe("closed");
  });
});

describe("restore store: choosing", () => {
  it("toggles a restorable session, never a blocked one", async () => {
    await opened([s1, s2, blocked]);

    store().toggle("s2", false);
    store().toggle("s3", true);

    expect(store().selectedIds).toEqual(["s1"]);
    store().toggle("s2", true);
    expect(store().selectedIds).toEqual(["s1", "s2"]);
  });
});

describe("restore store: restore selected", () => {
  it("restores the selected sessions one after another, in order, and discards the rest", async () => {
    await opened([s1, s2, blocked]);
    store().toggle("s2", false);
    const calls: string[] = [];

    const result = await store().restoreSelected((id) => {
      calls.push(id);
      return succeed(id);
    });

    expect(calls).toEqual(["s1"]);
    expect(api.discardRestorableSessions).toHaveBeenCalledWith(["s2", "s3"]);
    expect(result.map((s) => s.id)).toEqual(["s1"]);
    expect(store().phase).toBe("closed");
    expect(store().restored.map((s) => s.id)).toEqual(["s1"]);
  });

  it("does not call discard when every session was restored", async () => {
    await opened([s1, s2]);

    await store().restoreSelected(succeed);

    expect(api.discardRestorableSessions).not.toHaveBeenCalled();
    expect(store().phase).toBe("closed");
  });

  it("keeps the dialog open with the sessions that failed, and why", async () => {
    await opened([s1, s2]);

    await store().restoreSelected((id) =>
      id === "s2" ? Promise.reject(commandError("notRestorable")) : succeed(id),
    );

    expect(store().phase).toBe("open");
    expect(store().sessions.map((s) => s.id)).toEqual(["s2"]);
    expect(store().selectedIds).toEqual(["s2"]);
    expect(store().failures).toEqual({ s2: "notRestorable" });
    expect(store().restored.map((s) => s.id)).toEqual(["s1"]);
  });

  it("names unexpected failures as such", async () => {
    await opened([s1]);
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    await store().restoreSelected(() => Promise.reject(new Error("bridge down")));

    expect(store().failures).toEqual({ s1: "unexpected" });
  });

  it("keeps the unselected sessions on screen when discarding them fails", async () => {
    await opened([s1, blocked]);
    vi.mocked(api.discardRestorableSessions).mockRejectedValueOnce({ kind: "storageReadOnly", message: "x" });

    await store().restoreSelected(succeed);

    expect(store().phase).toBe("open");
    expect(store().sessions.map((s) => s.id)).toEqual(["s3"]);
    expect(store().discardError).toBe("storageReadOnly");
  });

  it("is busy while restoring and ignores a second request", async () => {
    await opened([s1]);
    let finish: (value: RestoredSession) => void = () => undefined;
    const restore = vi.fn<RestoreFn>(() => new Promise((resolve) => (finish = resolve)));

    const first = store().restoreSelected(restore);
    expect(store().busy).toBe(true);
    await store().restoreSelected(restore);
    finish(restored("s1"));
    await first;

    expect(restore).toHaveBeenCalledTimes(1);
    expect(store().busy).toBe(false);
  });
});

describe("restore store: not now and discard", () => {
  it("Not now closes without restoring or discarding anything (offered again next launch)", async () => {
    await opened([s1, blocked]);

    store().postpone();

    expect(store().phase).toBe("closed");
    expect(api.discardRestorableSessions).not.toHaveBeenCalled();
  });

  it("Discard all closes every listed session, restorable or not", async () => {
    await opened([s1, s2, blocked]);

    await store().discardAll();

    expect(api.discardRestorableSessions).toHaveBeenCalledWith(["s1", "s2", "s3"]);
    expect(store().phase).toBe("closed");
  });

  it("stays open and says why when discarding fails", async () => {
    await opened([s1]);
    vi.mocked(api.discardRestorableSessions).mockRejectedValueOnce({ kind: "storage", message: "x" });

    await store().discardAll();

    expect(store().phase).toBe("open");
    expect(store().discardError).toBe("storage");
  });
});
