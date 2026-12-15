import { describe, expect, it, vi } from "vitest";
import * as api from "@/features/reviews/adapters/reviewsApi";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { reviewComment, reviewSent, ROOT } from "../../domain/reviews.fixtures";
import { scopeKey } from "../../domain/reviewComments";
import type { ReviewComment } from "../../domain/types";
import { isWritingComment, useReviewsStore } from "./reviewsStore";

vi.mock("@/features/reviews/adapters/reviewsApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    ...actual,
    addReviewComment: vi.fn(),
    updateReviewComment: vi.fn(),
    deleteReviewComment: vi.fn(),
    listReviewComments: vi.fn(),
    previewReview: vi.fn(),
    sendReview: vi.fn(),
    onReviewCommentsChanged: vi.fn(),
  };
});

const scope = { sessionId: "s-1", worktreePath: ROOT };
const key = scopeKey(scope);
const listed = () => useReviewsStore.getState().comments[key] ?? [];

describe("reviews store", () => {
  it("lists a session's comments on a worktree once, and again when the backend says they changed", async () => {
    vi.mocked(api.listReviewComments).mockResolvedValue([reviewComment({ id: "c-1" })]);

    useReviewsStore.getState().ensureLoaded(scope);
    useReviewsStore.getState().ensureLoaded(scope);
    await vi.waitFor(() => {
      expect(listed()).toHaveLength(1);
    });
    expect(api.listReviewComments).toHaveBeenCalledTimes(1);
    expect(api.listReviewComments).toHaveBeenCalledWith(scope);

    vi.mocked(api.listReviewComments).mockResolvedValue([reviewComment({ id: "c-1" }), reviewComment({ id: "c-2" })]);
    useReviewsStore.getState().handleChanged({ sessionId: "s-2", worktreePath: ROOT });
    useReviewsStore.getState().handleChanged(scope);
    await vi.waitFor(() => {
      expect(listed()).toHaveLength(2);
    });
    // Another session's comments were never listed here: nothing to reload for them.
    expect(api.listReviewComments).toHaveBeenCalledTimes(2);
  });

  it("adds the composed comment with its scope, lines and snippet, and closes the composer", async () => {
    const saved = reviewComment({ id: "c-9", startLine: 3, endLine: 4, snippet: "a\nb", body: "Why?" });
    vi.mocked(api.addReviewComment).mockResolvedValue(saved);
    const store = useReviewsStore.getState();
    store.openComposer(scope, { file: "src/app.ts", side: "new", startLine: 3, endLine: 4, snippet: "a\nb" });

    const error = await useReviewsStore.getState().add({ subagentId: "ag-1", body: "Why?" });

    expect(error).toBeNull();
    expect(api.addReviewComment).toHaveBeenCalledWith({
      sessionId: "s-1",
      worktreePath: ROOT,
      subagentId: "ag-1",
      file: "src/app.ts",
      side: "new",
      startLine: 3,
      endLine: 4,
      snippet: "a\nb",
      body: "Why?",
    });
    expect(useReviewsStore.getState().composer).toBeNull();
    expect(listed()).toEqual([saved]);
  });

  it("keeps the composer open and says why when the comment is refused", async () => {
    vi.mocked(api.addReviewComment).mockRejectedValue({ kind: "emptyBody", message: "empty" });
    useReviewsStore.getState().openComposer(scope, { file: "a.ts", side: "old", startLine: 1, endLine: 1, snippet: "x" });

    const error = await useReviewsStore.getState().add({ subagentId: null, body: "  " });

    expect(error).toBe("emptyBody");
    expect(useReviewsStore.getState().composer).not.toBeNull();
  });

  it("edits and deletes comments in place", async () => {
    useReviewsStore.setState({ comments: { [key]: [reviewComment({ id: "c-1" }), reviewComment({ id: "c-2" })] } });
    vi.mocked(api.updateReviewComment).mockResolvedValue(reviewComment({ id: "c-1", body: "Better." }));
    vi.mocked(api.deleteReviewComment).mockResolvedValue();

    expect(await useReviewsStore.getState().update("c-1", "Better.")).toBeNull();
    expect(await useReviewsStore.getState().remove("c-2")).toBeNull();

    expect(api.updateReviewComment).toHaveBeenCalledWith("c-1", "Better.");
    expect(listed().map((c) => [c.id, c.body])).toEqual([["c-1", "Better."]]);
  });

  it("sends the review and takes the comments it marked sent", async () => {
    const sent = reviewComment({ id: "c-1", state: "sent", sentAt: 5_000 });
    useReviewsStore.setState({ comments: { [key]: [reviewComment({ id: "c-1" })] } });
    vi.mocked(api.sendReview).mockResolvedValue(reviewSent({ delivery: "queued", comments: [sent] }));

    const result = await useReviewsStore.getState().send({ ...scope, subagentId: null, note: "Thanks", previewedMessage: "Review" });

    expect(result).toMatchObject({ ok: true, sent: { delivery: "queued" } });
    expect(api.sendReview).toHaveBeenCalledWith({ ...scope, subagentId: null, note: "Thanks", previewedMessage: "Review" });
    expect(listed()).toEqual([sent]);
  });

  it("reports why a send was refused, with the backend's words", async () => {
    vi.mocked(api.sendReview).mockRejectedValue({ kind: "sessionUnavailable", message: "its CLI exited" });

    const result = await useReviewsStore.getState().send({ ...scope, subagentId: null, note: null, previewedMessage: "Review" });

    expect(result).toEqual({ ok: false, reason: "sessionUnavailable", detail: "its CLI exited" });
  });
});

describe("a comment being written", () => {
  it("is known by its session, new or edited, until it is done", async () => {
    vi.mocked(api.listReviewComments).mockResolvedValue([reviewComment({ id: "c-1" })]);
    await useReviewsStore.getState().load(scope);
    expect(isWritingComment("s-1")).toBe(false);

    useReviewsStore.getState().openComposer(scope, { file: "a.ts", side: "new", startLine: 1, endLine: 1, snippet: "x" });
    expect(isWritingComment("s-1")).toBe(true);
    expect(isWritingComment("s-2")).toBe(false);
    useReviewsStore.getState().closeComposer();

    useReviewsStore.getState().setEditing("c-1", true);
    expect(isWritingComment("s-1")).toBe(true);
    useReviewsStore.getState().setEditing("c-1", false);
    expect(isWritingComment("s-1")).toBe(false);
  });
});

describe("closed sessions", () => {
  it("forgets every scope of a closed session and its composer; other sessions' comments stay", async () => {
    const other = { sessionId: "s-2", worktreePath: ROOT };
    const linked = { sessionId: "s-1", worktreePath: `${ROOT}/.claude/worktrees/x` };
    vi.mocked(api.listReviewComments).mockResolvedValue([reviewComment({ id: "c-1" })]);
    await useReviewsStore.getState().load(scope);
    await useReviewsStore.getState().load(linked);
    await useReviewsStore.getState().load(other);
    useReviewsStore.getState().openComposer(scope, { file: "a.ts", side: "new", startLine: 1, endLine: 1, snippet: "x" });

    announceSessionClosed("s-1");

    const state = useReviewsStore.getState();
    expect(Object.keys(state.comments)).toEqual([scopeKey(other)]);
    expect(Object.keys(state.loadStates)).toEqual([scopeKey(other)]);
    expect(state.composer).toBeNull();
  });

  it("a list still loading when its session closes leaves nothing behind", async () => {
    let answer: (comments: ReviewComment[]) => void = () => undefined;
    vi.mocked(api.listReviewComments).mockReturnValue(
      new Promise((resolve) => {
        answer = resolve;
      }),
    );
    const loading = useReviewsStore.getState().load(scope);

    announceSessionClosed("s-1");
    answer([reviewComment({ id: "c-1" })]);
    await loading;

    expect(useReviewsStore.getState().comments[key]).toBeUndefined();
    expect(useReviewsStore.getState().loadStates[key]).toBeUndefined();
  });
});
