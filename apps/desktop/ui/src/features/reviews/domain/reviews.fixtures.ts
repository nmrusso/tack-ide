import type { ReviewComment, ReviewPreview, ReviewSent } from "./types";

/** Test data for the reviews module (synthetic paths, ids and times). */

export const ROOT = "/work/alpha";

export function reviewComment(overrides: Partial<ReviewComment> & { id: string }): ReviewComment {
  return {
    projectId: "p-alpha",
    sessionId: "s-1",
    subagentId: null,
    worktreePath: ROOT,
    file: "src/app.ts",
    side: "new",
    startLine: 2,
    endLine: 2,
    snippet: "const b = 2;",
    body: "Rename this.",
    state: "draft",
    createdAt: 1_000,
    sentAt: null,
    ...overrides,
  };
}

export function reviewPreview(overrides: Partial<ReviewPreview> = {}): ReviewPreview {
  return {
    message: "Review of your work in /work/alpha:\n\nsrc/app.ts:2\n```\nconst b = 2;\n```\nRename this.",
    target: { kind: "session" },
    commentCount: 1,
    warnings: { pathReferences: [], invisibleCharacters: [] },
    ...overrides,
  };
}

export function reviewSent(overrides: Partial<ReviewSent> = {}): ReviewSent {
  return {
    delivery: "delivered",
    target: { kind: "session" },
    sentAt: 5_000,
    message: reviewPreview().message,
    comments: [],
    ...overrides,
  };
}
