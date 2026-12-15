import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/assist/adapters/assistApi";
import { assistListenerCount, emitAssist, resetAssistApiFake } from "@/features/assist/adapters/assistApi.fake";
import {
  bufferedAssistEvents,
  EARLY_EVENTS_CAP,
  resetAssistStore,
  useAssistStore,
  type AssistInit,
} from "./assistStore";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/assist/adapters/assistApi", async (importOriginal) =>
  (await import("@/features/assist/adapters/assistApi.fake")).mockAssistApi(importOriginal),
);

const PATH = "/work/app/src/main.ts";
const INIT: AssistInit = {
  root: "/work/app",
  path: PATH,
  language: "typescript",
  target: { kind: "selection", startLine: 2, endLine: 3, text: "let a = 1;\nlet b = 2;" },
  contextBefore: "// top\n",
  contextAfter: "\n// end",
};

const store = () => useAssistStore.getState();
const session = () => {
  const found = store().sessions[PATH];
  if (!found) throw new Error("no session");
  return found;
};

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

async function sendDraft(text: string) {
  store().setDraft(PATH, text);
  await store().send(PATH);
}

beforeEach(() => {
  resetAssistApiFake(api);
  resetAssistStore();
});

describe("assist store", () => {
  it("opens a prompt in Edit mode on the target, once per file", () => {
    const opened = store().open(INIT);

    expect(opened).toMatchObject({ phase: "prompt", mode: "edit", provider: null, draft: "" });
    expect(store().open({ ...INIT, contextBefore: "other" })).toBe(opened);
  });

  it("listens to progress before it starts the request", async () => {
    const listening = deferred<() => void>();
    vi.mocked(api.onAssistProgress).mockReturnValueOnce(listening.promise);
    store().open(INIT);

    store().setDraft(PATH, "rename b");
    const sent = store().send(PATH);
    await flushPromises();
    expect(api.startAssist).not.toHaveBeenCalled();

    listening.resolve(() => undefined);
    await sent;
    expect(api.startAssist).toHaveBeenCalledTimes(1);
  });

  it("sends the file, its language, the target, its context, the mentions and the overrides", async () => {
    store().open(INIT);
    store().setMode(PATH, "ask");
    store().setProvider(PATH, "codex");

    await sendDraft("why @src/util.ts and @lib/x.rs?");

    expect(api.startAssist).toHaveBeenCalledWith({
      mode: "ask",
      root: "/work/app",
      filePath: PATH,
      language: "typescript",
      target: INIT.target,
      contextBefore: "// top\n",
      contextAfter: "\n// end",
      instruction: "why @src/util.ts and @lib/x.rs?",
      mentions: ["src/util.ts", "lib/x.rs"],
      followUp: null,
      provider: "codex",
    });
    expect(session()).toMatchObject({ phase: "running", requestId: "r1", instruction: "why @src/util.ts and @lib/x.rs?" });
  });

  it("does not send a blank instruction", async () => {
    store().open(INIT);

    await sendDraft("   ");

    expect(api.startAssist).not.toHaveBeenCalled();
    expect(session().phase).toBe("prompt");
  });

  it("streams text and tool steps, then ends an edit with its replacement", async () => {
    store().open(INIT);
    await sendDraft("rename b");

    emitAssist({ kind: "text", requestId: "r1", text: "Looking" });
    emitAssist({ kind: "tool", requestId: "r1", tool: "Read", target: "src/util.ts" });
    emitAssist({ kind: "text", requestId: "r1", text: " at it" });
    expect(session()).toMatchObject({ streamed: "Looking at it", activity: { tool: "Read", target: "src/util.ts" } });

    emitAssist({ kind: "done", requestId: "r1", replacement: "let a = 1;\nlet c = 2;", markdown: null });
    expect(session()).toMatchObject({ phase: "done", result: { kind: "edit", replacement: "let a = 1;\nlet c = 2;" } });
  });

  it("ends a question with its Markdown", async () => {
    store().open(INIT);
    store().setMode(PATH, "ask");
    await sendDraft("what is b?");

    emitAssist({ kind: "done", requestId: "r1", replacement: null, markdown: "**b** is two." });

    expect(session()).toMatchObject({ phase: "done", result: { kind: "ask", markdown: "**b** is two." } });
  });

  it("keeps the events that arrive before the request id and applies them once it does", async () => {
    const started = deferred<string>();
    vi.mocked(api.startAssist).mockReturnValueOnce(started.promise);
    store().open(INIT);
    store().setDraft(PATH, "rename b");
    const sent = store().send(PATH);
    await flushPromises();

    emitAssist({ kind: "text", requestId: "r9", text: "early" });
    emitAssist({ kind: "done", requestId: "r9", replacement: "x", markdown: null });
    started.resolve("r9");
    await sent;

    expect(session()).toMatchObject({ phase: "done", streamed: "early", result: { kind: "edit", replacement: "x" } });
  });

  it("ignores the events of other requests", async () => {
    store().open(INIT);
    await sendDraft("rename b");

    emitAssist({ kind: "text", requestId: "other", text: "nope" });
    await flushPromises();

    expect(session()).toMatchObject({ phase: "running", streamed: "" });
  });

  it("ends with the error the request reports", async () => {
    store().open(INIT);
    await sendDraft("rename b");

    emitAssist({ kind: "error", requestId: "r1", error: "notAuthenticated", message: "Run claude and log in." });

    expect(session()).toMatchObject({ phase: "error", error: { kind: "notAuthenticated", message: "Run claude and log in." } });
  });

  it("calls an edit that comes back without code a bad answer", async () => {
    store().open(INIT);
    await sendDraft("rename b");

    emitAssist({ kind: "done", requestId: "r1", replacement: null, markdown: null });

    expect(session()).toMatchObject({ phase: "error", error: { kind: "badOutput" } });
  });

  it("shows why startAssist refused, or an unexpected error", async () => {
    store().open(INIT);
    vi.mocked(api.startAssist).mockRejectedValueOnce({ kind: "cliMissing", message: "claude is not installed" });
    await sendDraft("rename b");
    expect(session()).toMatchObject({ phase: "error", error: { kind: "cliMissing", message: "claude is not installed" } });

    vi.mocked(api.startAssist).mockRejectedValueOnce(new Error("ipc broke"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    await store().retry(PATH);
    expect(session()).toMatchObject({ phase: "error", error: { kind: "unexpected" } });
  });

  it("cancels a running request back to the prompt, keeping the instruction, and ignores its end", async () => {
    store().open(INIT);
    await sendDraft("rename b");

    store().cancel(PATH);

    expect(api.cancelAssist).toHaveBeenCalledWith("r1");
    expect(session()).toMatchObject({ phase: "prompt", draft: "rename b", requestId: null });
    emitAssist({ kind: "error", requestId: "r1", error: "cancelled", message: "Cancelled." });
    expect(session().phase).toBe("prompt");
  });

  it("cancels a request whose id had not arrived yet as soon as it does", async () => {
    const started = deferred<string>();
    vi.mocked(api.startAssist).mockReturnValueOnce(started.promise);
    store().open(INIT);
    store().setDraft(PATH, "rename b");
    const sent = store().send(PATH);
    await flushPromises();

    store().cancel(PATH);
    started.resolve("r5");
    await sent;

    expect(api.cancelAssist).toHaveBeenCalledWith("r5");
    expect(session().phase).toBe("prompt");
  });

  it("refines the last answer with a follow-up", async () => {
    store().open(INIT);
    await sendDraft("rename b");
    emitAssist({ kind: "done", requestId: "r1", replacement: "let c = 2;", markdown: null });

    await store().followUp(PATH, "call it count");

    expect(api.startAssist).toHaveBeenLastCalledWith(
      expect.objectContaining({
        instruction: "call it count",
        followUp: { previousInstruction: "rename b", previousAnswer: "let c = 2;" },
      }),
    );
    expect(session()).toMatchObject({ phase: "running", requestId: "r2" });
  });

  it("retries the same instruction after an error", async () => {
    store().open(INIT);
    await sendDraft("rename b");
    emitAssist({ kind: "error", requestId: "r1", error: "rateLimited", message: "later" });

    await store().retry(PATH);

    expect(api.startAssist).toHaveBeenLastCalledWith(expect.objectContaining({ instruction: "rename b", followUp: null }));
    expect(session().phase).toBe("running");
  });

  it("closing a running request cancels it and forgets it", async () => {
    store().open(INIT);
    await sendDraft("rename b");

    store().close(PATH);

    expect(api.cancelAssist).toHaveBeenCalledWith("r1");
    expect(store().sessions[PATH]).toBeUndefined();
  });

  it("listens once for every request", async () => {
    store().open(INIT);
    await sendDraft("one");
    store().cancel(PATH);
    await sendDraft("two");

    expect(api.onAssistProgress).toHaveBeenCalledTimes(1);
    expect(assistListenerCount()).toBe(1);
  });

  it("listens again on the next request after the subscription failed, and shows its progress", async () => {
    vi.mocked(api.onAssistProgress).mockRejectedValueOnce(new Error("listen failed"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    store().open(INIT);
    await sendDraft("rename b");
    expect(session()).toMatchObject({ phase: "error", error: { kind: "unexpected" } });
    expect(api.startAssist).not.toHaveBeenCalled();

    await store().retry(PATH);

    expect(api.onAssistProgress).toHaveBeenCalledTimes(2);
    expect(assistListenerCount()).toBe(1);
    emitAssist({ kind: "text", requestId: "r1", text: "working" });
    expect(session()).toMatchObject({ phase: "running", requestId: "r1", streamed: "working" });
  });

  it("drops the events it kept once the pending request is answered", async () => {
    const started = deferred<string>();
    vi.mocked(api.startAssist).mockReturnValueOnce(started.promise);
    store().open(INIT);
    store().setDraft(PATH, "rename b");
    const sent = store().send(PATH);
    await flushPromises();

    emitAssist({ kind: "text", requestId: "r9", text: "early" });
    emitAssist({ kind: "text", requestId: "stale", text: "not mine" });
    expect(bufferedAssistEvents()).toBe(2);
    started.resolve("r9");
    await sent;

    expect(bufferedAssistEvents()).toBe(0);
    expect(session().streamed).toBe("early");
  });

  it("drops the events it kept when the pending request is refused", async () => {
    const started = deferred<string>();
    vi.mocked(api.startAssist).mockReturnValueOnce(started.promise);
    store().open(INIT);
    store().setDraft(PATH, "rename b");
    const sent = store().send(PATH);
    await flushPromises();

    emitAssist({ kind: "text", requestId: "r9", text: "early" });
    started.reject({ kind: "cliMissing", message: "claude is not installed" });
    await sent;

    expect(session().phase).toBe("error");
    expect(bufferedAssistEvents()).toBe(0);
  });

  it("keeps at most EARLY_EVENTS_CAP progress steps, but always the end of a request", async () => {
    const started = deferred<string>();
    vi.mocked(api.startAssist).mockReturnValueOnce(started.promise);
    store().open(INIT);
    store().setDraft(PATH, "rename b");
    const sent = store().send(PATH);
    await flushPromises();

    for (let i = 0; i < EARLY_EVENTS_CAP + 50; i += 1) emitAssist({ kind: "text", requestId: "r9", text: "x" });
    emitAssist({ kind: "done", requestId: "r9", replacement: "y", markdown: null });
    expect(bufferedAssistEvents()).toBe(EARLY_EVENTS_CAP + 1);
    started.resolve("r9");
    await sent;

    expect(session()).toMatchObject({ phase: "done", result: { kind: "edit", replacement: "y" } });
    expect(session().streamed).toHaveLength(EARLY_EVENTS_CAP);
    expect(bufferedAssistEvents()).toBe(0);
  });
});
