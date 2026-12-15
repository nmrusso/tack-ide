import type {
  DiffSideView,
  ReviewCommandError,
  ReviewCommentView_Serialize,
  ReviewPreviewView_Serialize,
  ReviewSentView_Serialize,
  ReviewTargetView_Serialize,
} from "@/bindings";
import type { LoadState } from "@/shared/lib/resource";

/** A review comment as the backend sends it (lines 1-based, inclusive; times in ms since the epoch). */
export type ReviewComment = ReviewCommentView_Serialize;
/** A side of a diff: `old` (before the change) or `new` (after it). */
export type DiffSide = DiffSideView;
export type ReviewPreview = ReviewPreviewView_Serialize;
export type ReviewSent = ReviewSentView_Serialize;
export type ReviewTarget = ReviewTargetView_Serialize;
type ReviewErrorKind = ReviewCommandError["kind"];

/** Where a review lives: a session's comments on one worktree (its root, as Changes reports it). */
export interface ReviewScope {
  sessionId: string;
  worktreePath: string;
}

export interface NewReviewComment extends ReviewScope {
  /** The subagent whose work it is; `null`: the session's own. */
  subagentId: string | null;
  /** Relative to the worktree root. */
  file: string;
  side: DiffSide;
  startLine: number;
  endLine: number;
  /** The commented lines as shown, joined with `\n`. */
  snippet: string;
  body: string;
}

/** What a review is sent with: the subagent it is about (`null`: the session's own work) and a note. */
export interface ReviewRequest extends ReviewScope {
  subagentId: string | null;
  note: string | null;
}

/** A review to send: `previewedMessage` is the message the user saw, the only one the backend sends. */
export interface ReviewSendRequest extends ReviewRequest {
  previewedMessage: string;
}

/** Why a review action failed: the backend's kind, or `unexpected` (the IPC itself broke). */
export type ReviewErrorReason = ReviewErrorKind | "unexpected";

export type ReviewLoadState = LoadState;

/** Lines picked in a diff to comment: `startLine`–`endLine` (1-based, inclusive) of one side. */
export interface LinePick {
  file: string;
  side: DiffSide;
  startLine: number;
  endLine: number;
  /** The picked lines as shown, joined with `\n`. */
  snippet: string;
}

/** The comment being written, anchored under its last line in the diff. */
export interface Composer extends LinePick {
  scope: ReviewScope;
}

/** A request to bring a comment's line into view (the review bar's "jump to"). */
export interface JumpRequest {
  file: string;
  side: DiffSide;
  line: number;
  seq: number;
}

export type PreviewResult = { ok: true; preview: ReviewPreview } | { ok: false; reason: ReviewErrorReason };

export type SendResult =
  | { ok: true; sent: ReviewSent }
  | { ok: false; reason: ReviewErrorReason; detail: string | null };
