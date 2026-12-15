import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useChangesStore } from "@/features/changes";
import { fileChange, pushedChanges } from "@/features/changes/testing";
import { useWorktreesStore } from "@/features/projects";
import { workContext } from "@/features/projects/testing";
import * as api from "@/features/pulls/adapters/pullsApi";
import { check, pullRequest, pullStatus } from "@/features/pulls/domain/pullRequests.fixtures";
import { usePullsStore } from "@/features/pulls/ui/stores/pullsStore";
import * as clipboard from "@/shared/adapters/clipboard";
import { openExternal } from "@/shared/adapters/opener";
import { i18n } from "@/shared/i18n";
import { settle } from "@/shared/testing/settle";
import { PullRequestsPanel } from "./PullRequestsPanel";

vi.mock("@/features/pulls/adapters/pullsApi", async (importOriginal) =>
  (await import("@/features/pulls/adapters/pullsApi.fake")).mockPullsApi(importOriginal),
);
vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) =>
  (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal),
);
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
vi.mock("@/shared/adapters/clipboard");
vi.mock("@/shared/adapters/opener", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/shared/adapters/opener")>()),
  openExternal: vi.fn(() => Promise.resolve(true)),
}));

const FEATURE = "/work/alpha/.claude/worktrees/feature";
const context = workContext({ projectId: "p-alpha", cwd: FEATURE });

const CHECKS = [
  check("build"),
  check("e2e", { state: "pending", conclusion: "in_progress", completedAt: null, startedAt: "2026-12-14T10:03:30Z" }),
  check("unit", { state: "failing", conclusion: "failure", completedAt: "2026-12-14T10:02:05Z" }),
  check("docs", { state: "skipped", conclusion: "skipped", url: null, startedAt: null, completedAt: null }),
];

async function renderDetail() {
  const view = render(
    <StrictMode>
      <PullRequestsPanel context={context} />
    </StrictMode>,
  );
  await settle();
  return view;
}

const detail = () => screen.getByRole("article", { name: "Pull request #42" });
const answer = (overrides: Parameters<typeof pullStatus>[0]) =>
  vi.mocked(api.pullRequestFor).mockResolvedValue(pullRequest({ status: pullStatus(overrides) }));

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(Date.parse("2026-12-14T10:05:00Z"));
  answer({ checks: CHECKS, reviewDecision: "changesRequested", unresolvedThreads: 3, mergeable: "conflicting" });
  vi.mocked(api.refreshPullRequest).mockResolvedValue(pullRequest());
  vi.mocked(changesApi.listPushedChanges).mockResolvedValue(
    pushedChanges({ root: FEATURE, files: [fileChange("src/app.ts", "modified", { additions: 3, deletions: 1 })] }),
  );
});

afterEach(() => {
  vi.useRealTimers();
});

describe("a pull request's detail", () => {
  it("has its title, which opens in the browser, its state, its branches and a button that copies its address", async () => {
    vi.mocked(clipboard.writeClipboardText).mockResolvedValue(undefined);
    await renderDetail();

    await userEvent.click(within(detail()).getByRole("link", { name: "#42 Show the pull request of each session" }));
    expect(openExternal).toHaveBeenCalledWith("https://github.com/acme/app/pull/42");
    expect(within(detail()).getByText("Open")).toBeInTheDocument();
    expect(within(detail()).getByText("feature → main")).toBeInTheDocument();
    await userEvent.click(within(detail()).getByRole("button", { name: "Copy the link to pull request #42" }));
    expect(clipboard.writeClipboardText).toHaveBeenCalledWith("https://github.com/acme/app/pull/42");
  });

  it("says first what needs the user, then its files, then its checks", async () => {
    await renderDetail();

    const needs = within(detail()).getByRole("list", { name: "Needs you" });
    expect(within(needs).getAllByRole("listitem").map((line) => line.textContent)).toEqual([
      "1 check failing: unit",
      "3 unresolved threads",
      "Has conflicts with main",
      "Changes requested",
    ]);
    expect(within(detail()).getAllByRole("heading").map((heading) => heading.textContent)).toEqual([
      "Needs you4",
      "Files, as pushed1",
      "Checks: 1 failing, 1 pending, 1 passing, 1 skipped",
    ]);
  });

  it("asks nothing when nothing needs the user, and says where its review and its conflicts stand", async () => {
    answer({ reviewDecision: "approved" });
    await renderDetail();
    expect(within(detail()).queryByRole("list", { name: "Needs you" })).not.toBeInTheDocument();
    expect(within(detail()).getByText("Approved")).toBeInTheDocument();
    expect(within(detail()).getByText("No conflicts")).toBeInTheDocument();
  });
});

describe("a pull request's checks", () => {
  it("are one line with the failing ones under it; opened, the rest, with durations and links", async () => {
    await renderDetail();

    const failing = within(detail()).getByRole("list", { name: "Failing checks" });
    expect(within(failing).getByRole("listitem")).toHaveTextContent("unit2m 05s");
    await userEvent.click(within(failing).getByRole("link", { name: "unit" }));
    expect(openExternal).toHaveBeenCalledWith("https://github.com/acme/app/actions/runs/1/unit");
    expect(within(detail()).queryByRole("list", { name: "Other checks" })).not.toBeInTheDocument();

    await userEvent.click(within(detail()).getByRole("button", { name: /^Checks: 1 failing/, expanded: false }));
    const others = within(detail()).getByRole("list", { name: "Other checks" });
    const rows = within(others).getAllByRole("listitem");
    expect(rows.map((row) => row.getAttribute("data-state"))).toEqual(["pending", "passing", "skipped"]);
    expect(rows[0]).toHaveTextContent("1m 30s");
    expect(within(others).queryByRole("link", { name: "docs" })).not.toBeInTheDocument();
  });

  it("are closed when none fails, and have nothing to open when all do", async () => {
    answer({});
    const { unmount } = await renderDetail();
    expect(within(detail()).getByRole("button", { name: "Checks: 2 passing", expanded: false })).toBeInTheDocument();
    expect(within(detail()).queryByRole("list", { name: "Failing checks" })).not.toBeInTheDocument();
    unmount();

    act(() => {
      usePullsStore.getState().apply(pullRequest({ status: pullStatus({ checks: [check("unit", { state: "failing" })] }) }));
    });
    await renderDetail();
    expect(within(detail()).queryByRole("button", { name: /^Checks/ })).not.toBeInTheDocument();
  });

  it("may share a name (a matrix) without a duplicate-key warning", async () => {
    const consoleError = vi.spyOn(console, "error").mockImplementation(() => undefined);
    const lint = check("lint", { state: "skipped", conclusion: "skipped", url: null });
    answer({ checks: [check("build", { url: "https://github.com/acme/app/1" }), check("build", { url: "https://github.com/acme/app/2" }), lint, lint] });
    await renderDetail();
    await userEvent.click(within(detail()).getByRole("button", { name: /^Checks/ }));

    expect(within(within(detail()).getByRole("list", { name: "Other checks" })).getAllByRole("listitem")).toHaveLength(4);
    expect(consoleError.mock.calls.filter((call) => call.map(String).join(" ").includes("same key"))).toEqual([]);
  });
});

describe("a pull request's files", () => {
  it("are the pushed ones, and open their diff as in Changes", async () => {
    await renderDetail();

    expect(changesApi.listPushedChanges).toHaveBeenCalledWith({ directory: FEATURE, branch: "feature", base: "main", headCommit: "p1", withFiles: true });
    const row = within(within(detail()).getByRole("list", { name: "Files, as pushed" })).getByRole("button", { name: "Show the diff of src/app.ts" });
    expect(row).toHaveTextContent("+3 −1");
    await userEvent.click(row);
    expect(useChangesStore.getState().diff?.source).toMatchObject({
      group: "pushed",
      left: { directory: FEATURE, revision: "mb1" },
      right: { directory: FEATURE, revision: "p1" },
    });
  });

  it("are said to be of the last fetch when GitHub has newer commits, with the command that brings them", async () => {
    vi.mocked(changesApi.listPushedChanges).mockResolvedValue(pushedChanges({ isOutdated: true, files: [fileChange("src/app.ts")] }));
    await renderDetail();

    expect(within(detail()).getByRole("note")).toHaveTextContent(
      "Out of date: GitHub has commits that are not in this repository. Run git fetch in a terminal to bring them.",
    );
    expect(within(detail()).getByRole("list", { name: "Files, as last fetched" })).toBeInTheDocument();
    expect(within(detail()).queryByRole("list", { name: "Files, as pushed" })).not.toBeInTheDocument();
  });

  it("do not count what was not pushed, and say so", async () => {
    vi.mocked(changesApi.listPushedChanges).mockResolvedValue(pushedChanges({ notPushed: 2 }));
    await renderDetail();
    expect(within(detail()).getByText("Not part of these files: 2 commits not pushed.")).toBeInTheDocument();
  });

  it.each([
    [{ head: null, mergeBase: null, isOutdated: true }, "open", /the pushed branch feature is not in this repository\. Run git fetch/],
    [{ mergeBase: null }, "open", /the base branch main is not in this repository\. Run git fetch/],
    [{ head: null, mergeBase: null }, "merged", /the pushed branch feature is no longer in this repository\./],
    [{ head: "p1", mergeBase: "p1" }, "merged", /Its commits are in main already/],
  ] as const)("are never shown empty when they cannot be told: %o, %s", async (view, state, text) => {
    answer({ state });
    vi.mocked(changesApi.listPushedChanges).mockResolvedValue(pushedChanges(view));
    await renderDetail();
    expect(detail()).toHaveTextContent(text);
    // Fetching mends only an open one.
    expect(within(detail()).queryAllByRole("note")).toHaveLength(state === "open" ? 1 : 0);
    expect(within(detail()).queryByRole("list", { name: /^Files/ })).not.toBeInTheDocument();
  });

  it("can be read again after a failure, and are read again when GitHub has another last commit", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(changesApi.listPushedChanges).mockRejectedValue({ kind: "timedOut", message: "raw" });
    await renderDetail();
    expect(within(detail()).getByRole("alert")).toHaveTextContent("Git took too long to answer.");

    vi.mocked(changesApi.listPushedChanges).mockResolvedValue(pushedChanges());
    await userEvent.click(within(detail()).getByRole("button", { name: "Try again" }));
    await settle();
    expect(within(detail()).getByRole("list", { name: "Files, as pushed" })).toBeInTheDocument();

    act(() => {
      usePullsStore.getState().apply(pullRequest({ worktrees: [FEATURE], status: pullStatus({ headCommit: "p2" }) }));
    });
    await settle();
    expect(changesApi.listPushedChanges).toHaveBeenLastCalledWith(expect.objectContaining({ headCommit: "p2" }));
  });

  it("are read in the project's main worktree once their own was removed", async () => {
    useWorktreesStore.setState({
      byProject: { "p-alpha": [{ path: "/work/alpha", branch: "main", head: null, isMain: true, locked: false, prunable: false }] },
    });
    usePullsStore.getState().apply(pullRequest({ worktrees: [FEATURE] }));
    await renderDetail();
    expect(detail()).toBeInTheDocument();
    expect(changesApi.listPushedChanges).toHaveBeenLastCalledWith(expect.objectContaining({ directory: "/work/alpha", branch: "feature" }));
  });
});

describe("a pull request's detail: language", () => {
  it("speaks Spanish", async () => {
    await act(() => i18n.changeLanguage("es"));
    await renderDetail();
    expect(within(detail()).getByRole("list", { name: "Te necesitan" })).toHaveTextContent("1 check fallando: unit3 conversaciones sin resolver");
    expect(within(detail()).getByRole("list", { name: "Archivos, como se subieron" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Todos los pull requests" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Actualizar el pull request" })).toBeInTheDocument();
  });
});
