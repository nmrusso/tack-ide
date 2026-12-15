import { vi } from "vitest";
import type * as PullsApi from "./pullsApi";

/**
 * The mock factory for `vi.mock("@/features/pulls/adapters/pullsApi", …)`: real guard, mocked calls that answer
 * "nothing to show" (no pull request, no news) until a test says otherwise. Never calls GitHub.
 */
export async function mockPullsApi(importOriginal: <T>() => Promise<T>): Promise<typeof PullsApi> {
  const actual = await importOriginal<typeof PullsApi>();
  return {
    isPullsCommandError: actual.isPullsCommandError,
    pullRequestFor: vi.fn(() => Promise.resolve(null)),
    refreshPullRequest: vi.fn(() => Promise.resolve(null)),
    onPullRequestChanged: vi.fn(() => Promise.resolve(() => undefined)),
  };
}
