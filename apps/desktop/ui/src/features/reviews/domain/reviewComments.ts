import type { SessionStatusView } from "@/bindings";
import type { DiffSide, ReviewComment, ReviewScope } from "./types";

/** The key a scope's comments are kept under. */
export function scopeKey({ sessionId, worktreePath }: ReviewScope): string {
  return `${sessionId}\n${worktreePath}`;
}

/** Whether `key` (a `scopeKey`) is one of `sessionId`'s scopes. */
export function isScopeOf(key: string, sessionId: string): boolean {
  return key.startsWith(`${sessionId}\n`);
}

/** Never a fresh `[]` from a selector (zustand compares by reference). */
export const NO_COMMENTS: readonly ReviewComment[] = [];

/** A comment the next review would carry: a draft, or an outdated one. */
export function isUnsent(comment: ReviewComment): boolean {
  return comment.state !== "sent";
}

/** What a review of these unsent comments depends on, as text: it changes when the message would. */
export function unsentKey(unsent: readonly ReviewComment[]): string {
  return JSON.stringify(
    unsent.map((c) => [c.id, c.state, c.subagentId, c.file, c.side, c.startLine, c.endLine, c.snippet, c.body]),
  );
}

/** One review sent: the comments it carried. */
export interface SentBatch {
  sentAt: number | null;
  comments: ReviewComment[];
}

/** The sent comments, by the review that carried them (same `sentAt`), latest first. */
export function sentBatches(comments: readonly ReviewComment[]): SentBatch[] {
  const batches = new Map<number | null, ReviewComment[]>();
  for (const comment of comments) {
    if (isUnsent(comment)) continue;
    const at = comment.sentAt ?? null;
    batches.set(at, [...(batches.get(at) ?? []), comment]);
  }
  return [...batches.entries()]
    .map(([sentAt, list]) => ({ sentAt, comments: list }))
    .sort((a, b) => (b.sentAt ?? 0) - (a.sentAt ?? 0));
}

/** Why a session cannot take a review now (nothing runs its CLI, or Enter would answer its own prompt). */
export type SendBlock = "starting" | "exited" | "failed" | "interrupted" | "waiting";

export function sendBlock(status: SessionStatusView): SendBlock | null {
  switch (status.state) {
    case "starting":
    case "exited":
    case "failed":
    case "interrupted":
    case "waiting":
      return status.state;
    case "running":
    case "working":
    case "idle":
      return null;
  }
}

/** The agent is mid-turn: its CLI queues the review until the turn ends. */
export function willQueue(status: SessionStatusView): boolean {
  return status.state === "working";
}

/**
 * The subagent a review is about: the one selected in the context, else the one the latest unsent
 * comment was written for (`null`: the session's own work).
 */
export function reviewSubagentId(selected: string | null, unsent: readonly ReviewComment[]): string | null {
  if (selected !== null) return selected;
  for (let i = unsent.length - 1; i >= 0; i -= 1) {
    const id = unsent[i]?.subagentId;
    if (id) return id;
  }
  return null;
}

/** The comments under one line of one side of a diff (they end there), and where the first starts. */
export interface ReviewThread {
  side: DiffSide;
  /** The line the thread shows under (1-based). */
  line: number;
  /** The first commented line of the thread (for highlighting). */
  from: number;
  comments: ReviewComment[];
}

/** A file's comments on one side, gathered by their last line, top to bottom. */
export function threadsOf(comments: readonly ReviewComment[], file: string, side: DiffSide): ReviewThread[] {
  const byLine = new Map<number, ReviewThread>();
  for (const comment of comments) {
    if (comment.file !== file || comment.side !== side) continue;
    const thread = byLine.get(comment.endLine);
    if (thread) {
      thread.comments.push(comment);
      thread.from = Math.min(thread.from, comment.startLine);
    } else {
      byLine.set(comment.endLine, { side, line: comment.endLine, from: comment.startLine, comments: [comment] });
    }
  }
  return [...byLine.values()].sort((a, b) => a.line - b.line);
}
