import type {
  InboxCommandError,
  PendingRequestsChangedEvent_Serialize,
  PendingRequestView_Serialize,
  PermissionSuggestionView_Serialize,
  QuestionView_Serialize,
  RequestAnswerView,
  RequestDetailView_Serialize,
} from "@/bindings";

/** A request waiting for the user, as the backend sends it. Times are ms since the epoch. */
export type PendingRequest = PendingRequestView_Serialize;
/** What a request is about, to show it in full (a command, an edit, a plan, a URL…). */
export type RequestDetail = RequestDetailView_Serialize;
/** The user's answer to a request. */
export type RequestAnswer = RequestAnswerView;
/** A permission the agent offers to keep ("always allow"). */
export type PermissionSuggestion = PermissionSuggestionView_Serialize;
/** One question of a question request. */
export type Question = QuestionView_Serialize;
/** One `pending-requests-changed` event: `requests` is all of that session's list now. */
export type PendingRequestsChange = PendingRequestsChangedEvent_Serialize;
/** Why the backend refused an answer (`{ kind, message }`). */
export type InboxError = InboxCommandError;
