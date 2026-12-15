import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { pushedChanges } from "@/features/changes/testing";
import { useRightPanelStore } from "@/features/layout";
import * as api from "@/features/pulls/adapters/pullsApi";
import { check, pullRequest, pullStatus } from "@/features/pulls/domain/pullRequests.fixtures";
import * as clipboard from "@/shared/adapters/clipboard";
import { i18n } from "@/shared/i18n";
import { settle } from "@/shared/testing/settle";
import { PullRequestLine } from "./PullRequestLine";

vi.mock("@/features/pulls/adapters/pullsApi", async (importOriginal) =>
  (await import("@/features/pulls/adapters/pullsApi.fake")).mockPullsApi(importOriginal),
);
vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) =>
  (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal),
);
const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
vi.mock("@/shared/adapters/clipboard");

const FEATURE = "/work/alpha/.claude/worktrees/feature";

async function renderLine() {
  const view = render(<PullRequestLine projectId="p-alpha" directory={FEATURE} />);
  await settle();
  return view;
}

const line = () => screen.getByRole("button", { name: /^Show pull request #42/ });

beforeEach(() => {
  useRightPanelStore.getState().setTabs(["changes", "pulls"]);
  vi.mocked(api.pullRequestFor).mockResolvedValue(
    pullRequest({ status: pullStatus({ checks: [check("unit", { state: "failing" }), check("build")] }) }),
  );
});

describe("the pull request's line in Changes", () => {
  it("has its checks, its number and its title, and opens it in the PRs tab", async () => {
    await renderLine();

    expect(line()).toHaveAccessibleName("Show pull request #42 (Open, 1 failing, 1 passing)");
    expect(line()).toHaveTextContent("#42Show the pull request of each session");
    expect(line().querySelector("svg")).toHaveAttribute("data-tone", "failing");

    await userEvent.click(line());
    expect(useRightPanelStore.getState().layout.groups[0]?.active).toBe("pulls");
  });

  it("copies its address", async () => {
    vi.mocked(clipboard.writeClipboardText).mockResolvedValue(undefined);
    await renderLine();
    await userEvent.click(screen.getByRole("button", { name: "Copy the link to pull request #42" }));
    expect(clipboard.writeClipboardText).toHaveBeenCalledWith("https://github.com/acme/app/pull/42");
  });

  it.each([
    [{ notPushed: 2 }, "2 commits not pushed"],
    [{ notPushed: 1, notHere: 3 }, "1 commit not pushed, 3 commits not in this worktree"],
    [{ isOutdated: true }, "new commits on GitHub"],
  ])("says what the branch here and the pushed one do not share: %o", async (state, text) => {
    vi.mocked(changesApi.listPushedChanges).mockResolvedValue(pushedChanges(state));
    await renderLine();
    expect(changesApi.listPushedChanges).toHaveBeenCalledWith({ directory: FEATURE, branch: "feature", base: "main", headCommit: "p1", withFiles: false });
    expect(within(line()).getByText(text)).toBeInTheDocument();
  });

  it("says how a merged one ended, not what is left in its branch", async () => {
    vi.mocked(changesApi.listPushedChanges).mockResolvedValue(pushedChanges({ notPushed: 2 }));
    vi.mocked(api.pullRequestFor).mockResolvedValue(pullRequest({ status: pullStatus({ state: "merged" }) }));
    await renderLine();
    expect(line()).toHaveAccessibleName("Show pull request #42 (Merged)");
    expect(line().querySelector("svg")).toHaveAttribute("data-tone", "merged");
  });

  it.each([[null], [pullRequest({ status: null })], [pullRequest({ status: null, availability: "ghMissing" })]])(
    "is nothing without a pull request (%#)",
    async (view) => {
      vi.mocked(api.pullRequestFor).mockResolvedValue(view);
      const { container } = await renderLine();
      expect(container).toBeEmptyDOMElement();
    },
  );

  it("speaks Spanish", async () => {
    vi.mocked(changesApi.listPushedChanges).mockResolvedValue(pushedChanges({ notPushed: 2 }));
    await act(() => i18n.changeLanguage("es"));
    await renderLine();
    expect(screen.getByRole("button", { name: /^Ver el pull request #42 \(Abierto, / })).toHaveTextContent("2 commits sin subir");
  });
});
