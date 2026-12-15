import { act, render, screen } from "@testing-library/react";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/pulls/adapters/pullsApi";
import type { PullRequestChange } from "@/features/pulls/domain/types";
import { check, pullRequest, pullStatus } from "@/features/pulls/domain/pullRequests.fixtures";
import { usePullsStore } from "@/features/pulls/ui/stores/pullsStore";
import { i18n } from "@/shared/i18n";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { PullRequestBadge } from "./PullRequestBadge";
import { usePullRequests } from "../hooks/usePullRequests";
import { settle } from "@/shared/testing/settle";
import { resetStores } from "@/shared/testing/resetStores";

vi.mock("@/features/pulls/adapters/pullsApi", async (importOriginal) =>
  (await import("@/features/pulls/adapters/pullsApi.fake")).mockPullsApi(importOriginal),
);

const FEATURE = "/work/alpha/.claude/worktrees/feature";

let announce: ((change: PullRequestChange) => void) | null = null;

function Harness() {
  usePullRequests();
  return <PullRequestBadge projectId="p-alpha" path={FEATURE} />;
}

async function renderBadge() {
  const view = render(
    <StrictMode>
      <Harness />
    </StrictMode>,
  );
  await settle();
  return view;
}

beforeEach(() => {
  announce = null;
  vi.mocked(api.onPullRequestChanged).mockImplementation((listener) => {
    announce = listener;
    return Promise.resolve(() => undefined);
  });
  vi.mocked(api.pullRequestFor).mockResolvedValue(pullRequest());
});

describe("PullRequestBadge", () => {
  it("keeps the CI icon and #N together, then marks the review's decision; its name and tooltip say it all", async () => {
    vi.mocked(api.pullRequestFor).mockResolvedValue(
      pullRequest({
        status: pullStatus({
          checks: [check("test", { state: "failing", conclusion: "failure" }), check("build"), check("lint")],
          reviewDecision: "changesRequested",
          unresolvedThreads: 2,
        }),
      }),
    );

    await renderBadge();

    const badge = screen.getByRole("img", { name: /^Pull request #42/ });
    expect(badge).toHaveTextContent("#42");
    const [fixed, review] = [...badge.children];
    expect(fixed).toHaveTextContent("#42");
    expect(fixed?.querySelector("svg")).toHaveAttribute("data-tone", "failing");
    // Only the review mark gives way on a narrow row.
    expect(fixed).not.toHaveAttribute("data-collapsible");
    expect(review).toHaveAttribute("data-collapsible");
    expect(review?.querySelectorAll("svg")).toHaveLength(1);
    expect(badge).toHaveAttribute("data-checks", "failing");
    expect(badge).toHaveAttribute("data-review", "changesRequested");
    expect(badge.getAttribute("title")).toBe(
      [
        "Pull request #42 · Open: Show the pull request of each session",
        "Checks: 1 failing, 2 passing",
        "Review: Changes requested",
        "Unresolved threads: 2",
      ].join("\n"),
    );
    expect(api.pullRequestFor).toHaveBeenCalledTimes(1);
  });

  it("marks pending and passing CI and a review still required", async () => {
    vi.mocked(api.pullRequestFor).mockResolvedValue(
      pullRequest({ status: pullStatus({ checks: [check("build", { state: "pending", completedAt: null })] }) }),
    );

    await renderBadge();

    const badge = screen.getByRole("img", { name: /^Pull request #42/ });
    expect(badge).toHaveAttribute("data-checks", "pending");
    expect(badge).toHaveAttribute("data-review", "reviewRequired");
    expect(badge.querySelectorAll("svg")).toHaveLength(1);
  });

  it("shows nothing on the default branch, without a pull request or without gh", async () => {
    vi.mocked(api.pullRequestFor).mockResolvedValue(null);
    const { unmount } = await renderBadge();
    expect(screen.queryByRole("img")).not.toBeInTheDocument();
    unmount();

    resetStores();
    vi.mocked(api.pullRequestFor).mockResolvedValue(pullRequest({ status: null, availability: "ghMissing" }));
    await renderBadge();
    expect(screen.queryByRole("img")).not.toBeInTheDocument();
  });

  it("follows pull-request-changed live", async () => {
    vi.mocked(api.pullRequestFor).mockResolvedValue(pullRequest({ status: null }));
    await renderBadge();
    expect(screen.queryByRole("img")).not.toBeInTheDocument();

    act(() => {
      announce?.(pullRequest({ status: pullStatus({ number: 9, reviewDecision: "approved" }) }));
    });

    const badge = screen.getByRole("img", { name: /^Pull request #9/ });
    expect(badge).toHaveAttribute("data-review", "approved");
    expect(badge).toHaveAttribute("data-checks", "passing");
  });

  it("shows a pull request without checks with a neutral pull request icon", async () => {
    vi.mocked(api.pullRequestFor).mockResolvedValue(pullRequest({ status: pullStatus({ checks: [] }) }));

    await renderBadge();

    const badge = screen.getByRole("img", { name: /^Pull request #42/ });
    expect(badge).toHaveAttribute("data-checks", "none");
    expect(badge.querySelectorAll("svg")).toHaveLength(1);
    expect(badge.querySelector("svg")).toHaveAttribute("data-tone", "none");
  });

  it("shows a merged pull request by its state, without CI or review marks", async () => {
    vi.mocked(api.pullRequestFor).mockResolvedValue(
      pullRequest({ status: pullStatus({ state: "merged", reviewDecision: "approved" }) }),
    );

    await renderBadge();

    const badge = screen.getByRole("img", { name: /^Pull request #42 · Merged/ });
    expect(badge).toHaveAttribute("data-state", "merged");
    expect(badge.querySelectorAll("svg")).toHaveLength(1);
    expect(badge.querySelector("svg")).toHaveAttribute("data-tone", "merged");
    expect(badge).not.toHaveAttribute("data-checks");
    expect(badge).not.toHaveAttribute("data-review");
  });

  it("calls a draft a draft", async () => {
    vi.mocked(api.pullRequestFor).mockResolvedValue(pullRequest({ status: pullStatus({ isDraft: true }) }));

    await renderBadge();

    expect(screen.getByRole("img", { name: /^Pull request #42 · Draft/ })).toHaveAttribute("data-state", "draft");
  });

  it("is not a control: the row's end belongs to its Close button on hover", async () => {
    await renderBadge();

    expect(screen.getByRole("img", { name: /^Pull request #42/ })).toBeInTheDocument();
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    await renderBadge();

    expect(screen.getByRole("img", { name: /^Pull request #42 · Abierto/ })).toBeInTheDocument();
  });

  it("keeps its pull request while shown when a session closes, and lets it go once unmounted", async () => {
    const view = await renderBadge();
    expect(screen.getByRole("img", { name: /^Pull request #42/ })).toBeInTheDocument();

    act(() => {
      announceSessionClosed("s-1");
    });
    expect(screen.getByRole("img", { name: /^Pull request #42/ })).toBeInTheDocument();
    expect(api.pullRequestFor).toHaveBeenCalledTimes(1);

    view.unmount();
    announceSessionClosed("s-1");
    expect(usePullsStore.getState().byPath).toEqual({});
  });
});
