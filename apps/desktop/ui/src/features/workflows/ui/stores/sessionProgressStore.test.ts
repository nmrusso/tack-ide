import { beforeEach, describe, expect, it, vi } from "vitest";
import type { TaskProgressView_Serialize } from "@/bindings";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { flushPromises } from "@/shared/testing/settle";
import * as api from "@/features/workflows/adapters/workflowsApi";
import { installFakeBackend, ROOT, sddBackend, type FakeWorkflowsBackend } from "@/features/workflows/adapters/workflowsApi.fake";
import { useSessionProgressStore } from "./sessionProgressStore";
import { locationKey } from "../../domain/progress";

vi.mock("@/features/workflows/adapters/workflowsApi", async (importOriginal) => {
  const fake = await import("@/features/workflows/adapters/workflowsApi.fake");
  return fake.mockWorkflowsApi(importOriginal);
});

let backend: FakeWorkflowsBackend;
const store = () => useSessionProgressStore.getState();
const here = { root: ROOT, branch: "main", sessionName: "api" };
const elsewhere = { root: ROOT, branch: "feature", sessionName: "api" };

const progress = (done: number): TaskProgressView_Serialize => ({ done, total: 4, blocked: 0, current: null });

/** Makes the next read wait until the returned function answers it. */
function holdNextRead(): (value: TaskProgressView_Serialize | null) => void {
  let answer: (value: TaskProgressView_Serialize | null) => void = () => undefined;
  vi.mocked(api.readPlanProgress).mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  return (value) => {
    answer(value);
  };
}

beforeEach(() => {
  backend = sddBackend();
  installFakeBackend(api, backend);
});

describe("session plan badges", () => {
  it("reads a place once, however many times it is asked for", async () => {
    store().ensure("s-1", here);
    store().ensure("s-1", here);
    store().ensure("s-2", here);
    await vi.waitFor(() => {
      expect(store().progress[locationKey(here)]).not.toBeUndefined();
    });
    store().ensure("s-1", here);

    expect(api.readPlanProgress).toHaveBeenCalledTimes(1);
    expect(store().progress[locationKey(here)]?.total).toBe(4);
  });

  it("without a profile, is not read again until its artifacts (the profile) change", async () => {
    backend.workflow = { kind: "noProfile", message: "no profile" };
    store().ensure("s-1", here);
    await vi.waitFor(() => {
      expect(locationKey(here) in store().progress).toBe(true);
    });
    expect(store().progress[locationKey(here)]).toBeNull();

    store().ensure("s-1", here);
    store().refreshRoot("/work/other");
    expect(api.readPlanProgress).toHaveBeenCalledTimes(1);

    backend.workflow = { root: ROOT, branch: "main", profile: { name: "SDD", version: 1 }, ticket: null };
    store().refreshRoot(ROOT);
    await vi.waitFor(() => {
      expect(store().progress[locationKey(here)]?.total).toBe(4);
    });
    expect(api.readPlanProgress).toHaveBeenCalledTimes(2);
  });

  it("a session that moves leaves its old place: a change there no longer reads it", async () => {
    store().ensure("s-1", here);
    await vi.waitFor(() => {
      expect(store().progress[locationKey(here)]).toBeTruthy();
    });
    store().ensure("s-1", elsewhere);
    await vi.waitFor(() => {
      expect(store().progress[locationKey(elsewhere)]).toBeTruthy();
    });
    expect(store().progress[locationKey(here)]).toBeUndefined();
    vi.mocked(api.readPlanProgress).mockClear();

    store().refreshRoot(ROOT);

    expect(api.readPlanProgress).toHaveBeenCalledTimes(1);
    expect(api.readPlanProgress).toHaveBeenCalledWith(elsewhere);
  });

  it("forgets a closed session's place unless another open session works there", async () => {
    store().ensure("s-1", here);
    store().ensure("s-2", here);
    store().ensure("s-1", elsewhere);
    await vi.waitFor(() => {
      expect(Object.keys(store().progress)).toHaveLength(2);
    });

    announceSessionClosed("s-1");
    expect(Object.keys(store().progress)).toEqual([locationKey(here)]);

    announceSessionClosed("s-2");
    expect(store().progress).toEqual({});
    expect(store().loadStates).toEqual({});
    expect(store().places).toEqual({});
  });

  it("a read still running when its session closes leaves nothing behind", async () => {
    const answer = holdNextRead();
    store().ensure("s-1", here);

    announceSessionClosed("s-1");
    answer(progress(1));
    await flushPromises();

    expect(store().progress).toEqual({});
  });

  it("asks only for the progress, never for the whole listing", async () => {
    store().ensure("s-1", here);
    await flushPromises();

    expect(api.readPlanProgress).toHaveBeenCalledWith(here);
    expect(api.listArtifacts).not.toHaveBeenCalled();
  });

  it("changes while a read is running do not start another: it ends and shows, then reads once more", async () => {
    const first = holdNextRead();
    const second = holdNextRead();
    store().ensure("s-1", here);
    for (let change = 0; change < 50; change += 1) store().refreshRoot(ROOT);
    expect(api.readPlanProgress).toHaveBeenCalledTimes(1);

    first(progress(1));
    await flushPromises();
    expect(store().progress[locationKey(here)]?.done).toBe(1);
    expect(api.readPlanProgress).toHaveBeenCalledTimes(2);

    second(progress(2));
    await flushPromises();
    expect(store().progress[locationKey(here)]?.done).toBe(2);
    expect(api.readPlanProgress).toHaveBeenCalledTimes(2);
  });

  it("a change while a read that fails is running is read too", async () => {
    vi.mocked(api.readPlanProgress).mockRejectedValueOnce({ kind: "git", message: "timed out" });
    store().ensure("s-1", here);
    store().refreshRoot(ROOT);
    await flushPromises();

    expect(api.readPlanProgress).toHaveBeenCalledTimes(2);
    expect(store().progress[locationKey(here)]?.total).toBe(4);
  });

  it("a place left and taken again while its read is running waits for it, then reads once", async () => {
    const abandoned = holdNextRead();
    store().ensure("s-1", here);
    announceSessionClosed("s-1");
    store().ensure("s-2", here);
    store().ensure("s-3", here);
    expect(api.readPlanProgress).toHaveBeenCalledTimes(1);

    abandoned(progress(1));
    await flushPromises();

    expect(api.readPlanProgress).toHaveBeenCalledTimes(2);
    expect(store().progress[locationKey(here)]?.total).toBe(4);
  });

  it("a place left while a change waits for its read is not read again", async () => {
    const running = holdNextRead();
    store().ensure("s-1", here);
    store().refreshRoot(ROOT);
    announceSessionClosed("s-1");

    running(progress(1));
    await flushPromises();

    expect(api.readPlanProgress).toHaveBeenCalledTimes(1);
    expect(store().progress).toEqual({});
  });
});
