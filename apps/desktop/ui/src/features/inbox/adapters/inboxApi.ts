import { commands, events, type InboxCommandError } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { PendingRequest, PendingRequestsChange, RequestAnswer } from "../domain/types";

/** Whether a rejection is the backend's `InboxCommandError` (`{ kind, message }`). */
export const isInboxCommandError = isCommandError<InboxCommandError["kind"]>({
  invalidInput: true,
  notFound: true,
  gone: true,
  notSupported: true,
  invalidAnswer: true,
  internal: true,
});

/** Every pending request of every session, oldest first. */
export function listPendingRequests(): Promise<PendingRequest[]> {
  return commands.listPendingRequests({});
}

/**
 * Answers a request. Rejects with an `InboxCommandError`; `notFound` / `gone` mean it was answered
 * elsewhere (in the terminal, in another window) and left the inbox.
 */
export async function answerPendingRequest(sessionId: string, requestId: string, answer: RequestAnswer): Promise<void> {
  await commands.answerPendingRequest({ sessionId, requestId, answer });
}

/** Calls `listener` on every change of a session's pending requests, in order. */
export function onPendingRequestsChanged(listener: (change: PendingRequestsChange) => void): Promise<() => void> {
  return events.pendingRequestsChanged.listen((event) => {
    listener(event.payload);
  });
}
