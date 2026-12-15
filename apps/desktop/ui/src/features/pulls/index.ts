/**
 * Public API of the pulls module, for other modules.
 *
 * - `PullRequestBadge`: the pull request of the branch checked out at a path (`#N`, CI, review).
 * - `PullRequestLine`: the pull request of the branch Changes shows, in one line above its files.
 * - `PullRequestsPanel`: the right panel's PRs tab, the context's pull request and the project's list.
 * - `usePullRequests()`: routes `pull-request-changed` to the pulls store (mount once).
 */
export { PullRequestBadge } from "./ui/components/PullRequestBadge";
export { PullRequestsPanel } from "./ui/components/PullRequestsPanel";
export { PullRequestLine } from "./ui/components/PullRequestLine";
export { usePullRequests } from "./ui/hooks/usePullRequests";
