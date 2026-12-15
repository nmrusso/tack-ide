import { commands, events, type ReviewCommandError, type ReviewCommentsChangedEvent } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { NewReviewComment, ReviewComment, ReviewPreview, ReviewRequest, ReviewScope, ReviewSendRequest, ReviewSent } from "../domain/types";

/** Whether a rejection is the backend's `ReviewCommandError` (`{ kind, message }`). */
export const isReviewCommandError = isCommandError<ReviewCommandError["kind"]>({
  invalidInput: true,
  emptyBody: true,
  bodyTooLong: true,
  notFound: true,
  alreadySent: true,
  nothingToSend: true,
  previewOutdated: true,
  sessionNotFound: true,
  sessionUnavailable: true,
  sendFailed: true,
  storageReadOnly: true,
  storage: true,
  internal: true,
});

export function addReviewComment(comment: NewReviewComment): Promise<ReviewComment> {
  return commands.addReviewComment(comment);
}

export function updateReviewComment(commentId: string, body: string): Promise<ReviewComment> {
  return commands.updateReviewComment({ commentId, body });
}

export async function deleteReviewComment(commentId: string): Promise<void> {
  await commands.deleteReviewComment({ commentId });
}

/** Every comment (draft, outdated, sent) the session has on the worktree, oldest first. */
export function listReviewComments({ sessionId, worktreePath }: ReviewScope): Promise<ReviewComment[]> {
  return commands.listReviewComments({ sessionId, worktreePath });
}

/** The message `sendReview` would send now. */
export function previewReview(request: ReviewRequest): Promise<ReviewPreview> {
  return commands.previewReview(request);
}

/**
 * Sends every unsent comment of the scope to the session as one message and marks them sent.
 * Rejects with `previewOutdated` when that message is no longer the previewed one.
 */
export function sendReview(request: ReviewSendRequest): Promise<ReviewSent> {
  return commands.sendReview(request);
}

/** Calls `listener` whenever a session's comments on a worktree changed. Resolves to the unsubscribe function. */
export function onReviewCommentsChanged(
  listener: (event: ReviewCommentsChangedEvent) => void,
): Promise<() => void> {
  return events.reviewCommentsChanged.listen((event) => {
    listener(event.payload);
  });
}
