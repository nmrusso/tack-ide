import { describe, expect, it } from "vitest";
import { isUnsent, reviewSubagentId, sendBlock, sentBatches, threadsOf } from "./reviewComments";
import { reviewComment } from "./reviews.fixtures";

describe("review rules", () => {
  it("counts drafts and outdated comments as unsent", () => {
    expect(isUnsent(reviewComment({ id: "a" }))).toBe(true);
    expect(isUnsent(reviewComment({ id: "b", state: "outdated" }))).toBe(true);
    expect(isUnsent(reviewComment({ id: "c", state: "sent" }))).toBe(false);
  });

  it("groups sent comments by the review that carried them, latest first", () => {
    const batches = sentBatches([
      reviewComment({ id: "a", state: "sent", sentAt: 10 }),
      reviewComment({ id: "b" }),
      reviewComment({ id: "c", state: "sent", sentAt: 20 }),
      reviewComment({ id: "d", state: "sent", sentAt: 10 }),
    ]);

    expect(batches.map((b) => [b.sentAt, b.comments.map((c) => c.id)])).toEqual([
      [20, ["c"]],
      [10, ["a", "d"]],
    ]);
  });

  it.each([
    [{ state: "starting" }, "starting"],
    [{ state: "exited", code: 0 }, "exited"],
    [{ state: "failed", failure: { kind: "spawnFailed", reason: "x" } }, "failed"],
    [{ state: "interrupted" }, "interrupted"],
    [{ state: "waiting", reason: "permission" }, "waiting"],
    [{ state: "working" }, null],
    [{ state: "idle" }, null],
    [{ state: "running" }, null],
  ] as const)("a session %j can take a review unless %s", (status, block) => {
    expect(sendBlock(status)).toBe(block);
  });

  it("addresses the selected subagent, else the one the unsent comments are about", () => {
    const unsent = [reviewComment({ id: "a", subagentId: "ag-1" }), reviewComment({ id: "b", subagentId: "ag-2" })];
    expect(reviewSubagentId("ag-9", unsent)).toBe("ag-9");
    expect(reviewSubagentId(null, unsent)).toBe("ag-2");
    expect(reviewSubagentId(null, [reviewComment({ id: "c" })])).toBeNull();
  });

  it("gathers a file's comments on one side into threads under their last line", () => {
    const threads = threadsOf(
      [
        reviewComment({ id: "a", startLine: 1, endLine: 3 }),
        reviewComment({ id: "b", startLine: 3, endLine: 3 }),
        reviewComment({ id: "c", side: "old", endLine: 3 }),
        reviewComment({ id: "d", file: "other.ts", endLine: 3 }),
      ],
      "src/app.ts",
      "new",
    );

    expect(threads).toEqual([{ side: "new", line: 3, from: 1, comments: [expect.objectContaining({ id: "a" }), expect.objectContaining({ id: "b" })] }]);
  });
});
