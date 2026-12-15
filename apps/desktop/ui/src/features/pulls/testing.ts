/** Test entry of the pulls feature (R6, R9): fakes, fixtures, and what other tests drive. */
export { mockPullsApi } from "./adapters/pullsApi.fake";
export type { PullRequestChange } from "./domain/types";
export { pullRequest, pullStatus } from "./domain/pullRequests.fixtures";
