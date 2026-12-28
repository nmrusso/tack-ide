import { Channel } from "@tauri-apps/api/core";
import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { commands, events, type SessionStatusView } from "../../src/bindings";
import { isReviewCommandError } from "../../src/features/reviews/adapters/reviewsApi";
import { installBackend } from "./ipc";
import { COUPONS_WT, ROUNDING_WT, SHOP, SHOP_ROOT } from "./content/project";
import { createWorld } from "./world";

const decoder = new TextDecoder();

/** A terminal channel that collects what the demo prints into it. */
function terminalChannel(): { channel: Channel<ArrayBuffer>; output: () => string } {
  let text = "";
  const channel = new Channel<ArrayBuffer>((bytes) => {
    text += decoder.decode(new Uint8Array(bytes));
  });
  return { channel, output: () => text };
}

describe("demo world, live scene (the page's hero loop)", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
    clearMocks();
  });

  async function restoreLive(sessionId: string) {
    const world = createWorld({ restorable: true, autoRestore: false, live: true });
    installBackend(world.handlers, () => undefined);
    const statuses: SessionStatusView[] = [];
    const unlistenStatus = await events.sessionChanged.listen((event) => {
      if (event.payload.change === "statusChanged" && event.payload.sessionId === sessionId) statuses.push(event.payload.status);
    });
    const requests: unknown[] = [];
    const unlistenRequests = await events.pendingRequestsChanged.listen((event) => {
      requests.push(...event.payload.requests);
    });
    const terminal = terminalChannel();
    const restored = await world.handlers.restoreSession({ sessionId, cols: 80, rows: 24 }, terminal.channel);
    await vi.advanceTimersByTimeAsync(100);
    return {
      world,
      restored,
      statuses,
      requests,
      output: terminal.output,
      dispose: () => {
        unlistenStatus();
        unlistenRequests();
      },
    };
  }

  it("offers one project's four sessions and no Inbox request yet", async () => {
    const world = createWorld({ restorable: true, autoRestore: false, live: true });
    installBackend(world.handlers, () => undefined);

    const restorable = await commands.listRestorableSessions();
    const pending = await commands.listPendingRequests({});

    expect(restorable.map((s) => s.name)).toEqual([
      "checkout coupons",
      "cart rounding fix",
      "product page a11y",
      "release notes 2.4",
    ]);
    expect(pending).toEqual([]);
  });

  it("shows a restored session working on its prompt, and holds the rest until the scene starts", async () => {
    const live = await restoreLive("s-rounding");

    expect(live.restored.status).toEqual({ state: "working" });
    expect(live.output()).toContain("Some orders total one cent too much");
    expect(live.output()).not.toContain("Permission needed");

    await vi.advanceTimersByTimeAsync(20_000);
    expect(live.output()).not.toContain("Permission needed");
    live.dispose();
  });

  it("replays the turn line by line once started, then reaches its saved status and Inbox request", async () => {
    const live = await restoreLive("s-rounding");

    live.world.controls.startLive();
    await vi.advanceTimersByTimeAsync(1_000);
    const early = live.output();
    expect(early).toContain("Explored");
    expect(early).not.toContain("Permission needed");
    expect(live.statuses).toEqual([]);

    await vi.advanceTimersByTimeAsync(10_000);
    expect(live.output()).toContain("Permission needed");
    expect(live.statuses).toEqual([{ state: "waiting", reason: "permission" }]);
    expect(live.requests).toEqual([expect.objectContaining({ sessionId: "s-rounding", kind: "openSession" })]);
    live.dispose();
  });

  it("keeps a session that is still working moving: its spinner counts on", async () => {
    const live = await restoreLive("s-coupons");

    live.world.controls.startLive();
    await vi.advanceTimersByTimeAsync(10_000);
    await vi.advanceTimersByTimeAsync(3_000);

    expect(live.output()).toContain("Waiting for 2 subagents… 1m 14s");
    expect(live.statuses.at(-1)).toEqual({ state: "working" });
    live.dispose();
  });
});

describe("demo world, the app's contracts", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    installBackend(createWorld({ restorable: true, autoRestore: false }).handlers, () => undefined);
  });

  afterEach(() => {
    vi.useRealTimers();
    clearMocks();
  });

  async function restore(sessionId: string) {
    const terminal = terminalChannel();
    await commands.restoreSession({ sessionId, cols: 80, rows: 24 }, terminal.channel);
    await vi.advanceTimersByTimeAsync(100);
    return terminal;
  }

  it("sends a session's output again, and what follows, to a page that attaches to it", async () => {
    const before = await restore("s-coupons");
    const printed = before.output();
    const after = terminalChannel();

    await commands.attachSessionOutput({ sessionId: "s-coupons" }, after.channel);
    expect(printed).not.toBe("");
    expect(after.output()).toBe(printed);

    await commands.typeIntoSession({ sessionId: "s-coupons", text: "keep going" });
    expect(after.output()).toContain("keep going");
    expect(before.output()).toBe(printed);
  });

  it("trusts its projects and every worktree in them, until the trust is taken back", async () => {
    const projects = await commands.listOpenProjects();

    expect(projects.map((p) => p.trusted)).toEqual([true, true]);
    expect(await commands.getFolderTrust({ path: COUPONS_WT })).toEqual({ trusted: true, projectId: SHOP.id });

    await commands.setProjectTrust({ projectId: SHOP.id, trusted: false });
    expect(await commands.getFolderTrust({ path: COUPONS_WT })).toEqual({ trusted: false, projectId: SHOP.id });
  });

  it("reads the plan of the worktree that has one, and no plan elsewhere", async () => {
    const { artifacts } = await commands.listArtifacts({ root: COUPONS_WT });
    const files = artifacts.filter((a) => a.kind === "tasks").flatMap((a) => a.files.map((f) => ({ artifactId: a.id, path: f.path })));
    const { lists } = await commands.readTaskLists({ root: COUPONS_WT, files });

    expect(lists.map((list) => [list.tasks.length, list.progress.total])).toEqual([[7, 7]]);
    expect(await commands.readPlanProgress({ root: COUPONS_WT })).toMatchObject({ done: 3, total: 7 });
    expect(await commands.readPlanProgress({ root: SHOP_ROOT })).toBeNull();
  });

  it("sends the review that was previewed, and refuses any other", async () => {
    const scope = { sessionId: "s-coupons", worktreePath: COUPONS_WT };
    await restore(scope.sessionId);
    await commands.addReviewComment({ ...scope, file: "src/cart/totals.ts", side: "new", startLine: 1, endLine: 1, snippet: "x", body: "Add a test." });
    const preview = await commands.previewReview(scope);

    const refused: unknown = await commands.sendReview({ ...scope, previewedMessage: "something else" }).catch((error: unknown) => error);
    const sent = await commands.sendReview({ ...scope, previewedMessage: preview.message });

    expect(isReviewCommandError(refused) && refused.kind).toBe("previewOutdated");
    expect(sent.message).toBe(preview.message);
    expect(preview).toMatchObject({ commentCount: 1, warnings: { pathReferences: [], invisibleCharacters: [] } });
  });

  it("clears a stalled or finished subagent and says so; one at work is refused", async () => {
    const heard: unknown[] = [];
    const unlisten = await events.agentsChanged.listen(({ payload }) => {
      heard.push([payload.change, payload.sessionId, payload.run.id]);
    });
    const listed = async (sessionId: string) => (await commands.listSessionAgents({ sessionId })).map((run) => run.id);

    await commands.dismissAgent({ sessionId: "s-ratelimit", agentId: "ag-bench" });
    const refused: unknown = await commands.dismissAgent({ sessionId: "s-coupons", agentId: "ag-tests" }).catch((error: unknown) => error);
    const finished = await commands.dismissFinishedAgents({ sessionId: "s-coupons" });

    expect(refused).toMatchObject({ kind: "stillRunning" });
    expect(finished).toEqual(["ag-explore"]);
    expect(await listed("s-ratelimit")).toEqual([]);
    expect(await listed("s-coupons")).toEqual(["ag-tests", "ag-contract"]);
    expect(heard).toEqual([
      ["dismissed", "s-ratelimit", "ag-bench"],
      ["dismissed", "s-coupons", "ag-explore"],
    ]);
    unlisten();
  });

  it("gives a session's documents and reads them; another path is refused", async () => {
    const listed = await commands.listDocuments({ sessionId: "s-coupons" });
    expect(listed.map((document) => document.kind)).toEqual(["image", "image", "markdown", "image", "table", "system"]);
    expect(await commands.listDocuments({ sessionId: "s-ratelimit" })).toEqual([]);

    const [shot, , report] = await Promise.all(listed.map(({ path }) => commands.readDocument({ sessionId: "s-coupons", path })));
    expect(shot).toMatchObject({ kind: "image", data: expect.stringMatching(/^data:image\/svg\+xml,/) as string });
    expect(report).toMatchObject({ kind: "text" });

    const refused: unknown = await commands.readDocument({ sessionId: "s-coupons", path: "/etc/passwd" }).catch((error: unknown) => error);
    expect(refused).toMatchObject({ kind: "notRecorded" });
  });

  it("shows the image at a path a terminal prints, and opens it", async () => {
    const printed = { sessionId: "s-a11y", path: "/tmp/acme-shop-shots/product-focus.png" };

    expect(await commands.previewPrintedImage(printed)).toMatch(/^data:image\//);
    expect(await commands.recordPrintedPath(printed)).toMatchObject({ path: printed.path, kind: "image" });
    expect(await commands.previewPrintedImage({ ...printed, path: "/tmp/other.png" })).toBeNull();
  });

  it("compares two worktrees, and reads both sides of a file they differ in", async () => {
    const comparison = await commands.compareWorktrees({ left: COUPONS_WT, right: ROUNDING_WT });
    const file = [...comparison.committed, ...comparison.uncommitted].find((f) => f.path === "src/cart/totals.ts");
    const right = await commands.readFileAtRevision({ directory: COUPONS_WT, path: "src/cart/totals.ts", revision: comparison.right.head });

    expect([comparison.left.branch, comparison.right.branch]).toEqual(["feat/checkout-coupons", "fix/cart-rounding"]);
    expect(file?.status).toBe("modified");
    expect(right.kind).toBe("text");
  });
});
