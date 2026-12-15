import type {
  ChecksStateView,
  CheckStateView,
  HostAvailabilityView,
  PullRequestChangedEvent_Serialize,
  PullRequestCheckView_Serialize,
  PullRequestStatusView_Serialize,
  PullRequestView_Serialize,
  ReviewDecisionView,
} from "@/bindings";

/** What is known about the pull request of a branch (`status` `null`: none, or GitHub cannot be asked). */
export type PullRequest = PullRequestView_Serialize;
/** A pull request as GitHub reports it: number, title, state, checks, review. */
export type PullRequestStatus = PullRequestStatusView_Serialize;
/** One CI check of a pull request. */
export type PullRequestCheck = PullRequestCheckView_Serialize;
/** One `pull-request-changed`: rows whose worktree is in `worktrees` show `status`. */
export type PullRequestChange = PullRequestChangedEvent_Serialize;
/** Whether GitHub can be asked (the `gh` CLI found and signed in). */
export type HostAvailability = HostAvailabilityView;
/** The checks of a pull request, all together. */
export type ChecksState = ChecksStateView;
/** One check's state. */
export type CheckState = CheckStateView;
/** What the review of a pull request decided so far. */
export type ReviewDecision = ReviewDecisionView;
