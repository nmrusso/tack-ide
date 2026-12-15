import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { useAgentsStore } from "@/features/agents";
import { agentRun } from "@/features/agents/testing";
import { useRightPanelStore } from "@/features/layout";
import { useWorktreesStore } from "@/features/projects";
import { alpha, beta, workContext } from "@/features/projects/testing";
import * as api from "@/features/pulls/adapters/pullsApi";
import { check, pullRequest, pullStatus } from "@/features/pulls/domain/pullRequests.fixtures";
import type { PullRequest, PullRequestStatus } from "@/features/pulls/domain/types";
import { usePullsStore } from "@/features/pulls/ui/stores/pullsStore";
import { useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import * as clipboard from "@/shared/adapters/clipboard";
import { openExternal } from "@/shared/adapters/opener";
import { i18n } from "@/shared/i18n";
import { settle } from "@/shared/testing/settle";
import { PullRequestsPanel } from "./PullRequestsPanel";

vi.mock("@/features/pulls/adapters/pullsApi", async (importOriginal) =>
  (await import("@/features/pulls/adapters/pullsApi.fake")).mockPullsApi(importOriginal),
);
vi.mock("@/features/agents/adapters/agentsApi", async (importOriginal) =>
  (await import("@/features/agents/adapters/agentsApi.fake")).mockAgentsApi(importOriginal),
);
vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) =>
  (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal),
);
vi.mock("@/shared/adapters/clipboard");
vi.mock("@/shared/adapters/opener", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/shared/adapters/opener")>()),
  openExternal: vi.fn(() => Promise.resolve(true)),
}));

const ROOT = alpha.root;
const tree = (name: string) => `${ROOT}/.claude/worktrees/${name}`;
const at = (name: string, status: Partial<PullRequestStatus> | null, overrides: Partial<PullRequest> = {}) =>
  pullRequest({
    branch: name,
    worktrees: [tree(name)],
    status: status && pullStatus({ title: `Change ${name}`, url: `https://github.com/acme/app/pull/${String(status.number ?? 42)}`, ...status }),
    ...overrides,
  });

/** What GitHub knows, by worktree. */
let hosted: Record<string, PullRequest>;

async function renderPanel(context = workContext({ projectId: alpha.id, cwd: ROOT })) {
  render(
    <StrictMode>
      <PullRequestsPanel context={context} />
    </StrictMode>,
  );
  await settle();
}

const panel = () => screen.getByRole("region", { name: "Pull requests" });
const group = (name: string) => screen.getByRole("list", { name });
const numbers = () => [...document.querySelectorAll("[data-pull-request]")].map((row) => Number(row.getAttribute("data-pull-request")));

beforeEach(() => {
  hosted = {};
  vi.mocked(api.pullRequestFor).mockImplementation((path) => Promise.resolve(hosted[path] ?? null));
  useSessionsStore.getState().upsert(session("s-1", { name: "Fix login", cwd: tree("login") }));
  useSessionsStore.getState().upsert(session("s-2", { name: "Plan", cwd: ROOT, tabOrder: 1 }));
  useSessionsStore.getState().upsert(session("s-9", { projectId: beta.id, name: "Elsewhere", cwd: beta.root, tabOrder: 2 }));
  useSessionsStore.getState().activate("s-2");
  useAgentsStore.setState({
    runs: {
      "s-2": [
        agentRun({ id: "a-1", sessionId: "s-2", description: "Build the API", activeWorktree: tree("api") }),
        agentRun({ id: "a-2", sessionId: "s-2", description: "Write docs", activeWorktree: tree("docs"), status: { state: "done" }, finishedAt: 1 }),
        agentRun({ id: "a-3", sessionId: "s-2", description: "Review", activeWorktree: tree("ready"), status: { state: "done" }, finishedAt: 1 }),
        agentRun({ id: "a-4", sessionId: "s-2", description: "Look around" }),
      ],
    },
  });
});

describe("PRs tab: the selected one", () => {
  const onLogin = workContext({ projectId: alpha.id, sessionId: "s-1", cwd: tree("login") });
  const onApi = workContext({ projectId: alpha.id, sessionId: "s-2", agentId: "a-1", cwd: tree("api") });
  const onMain = workContext({ projectId: alpha.id, sessionId: "s-2", cwd: ROOT });
  const back = () => screen.getByRole("button", { name: "All pull requests" });
  const shown = () => screen.queryByRole("article")?.getAttribute("aria-label") ?? null;

  beforeEach(() => {
    hosted = { [tree("login")]: at("login", { number: 3 }), [tree("api")]: at("api", { number: 4 }) };
  });

  it("is the pull request of the context, and follows the session or subagent selected", async () => {
    const { rerender } = render(<PullRequestsPanel context={onLogin} />);
    await settle();
    expect(shown()).toBe("Pull request #3");

    rerender(<PullRequestsPanel context={onApi} />);
    await settle();
    expect(shown()).toBe("Pull request #4");

    rerender(<PullRequestsPanel context={onMain} />);
    await settle();
    expect(shown()).toBeNull();
    expect(numbers()).toEqual([4, 3]);
  });

  it("goes back to the list for that selection only, the keyboard staying where it was", async () => {
    useSessionsStore.getState().activate("s-1");
    const { rerender } = render(<PullRequestsPanel context={onLogin} />);
    await settle();

    back().focus();
    await userEvent.keyboard("{Enter}");
    expect(numbers()).toEqual([4, 3]);
    const row = screen.getByRole("button", { name: /^#3 / });
    expect(row).toHaveFocus();

    await userEvent.keyboard("{Enter}");
    expect(shown()).toBe("Pull request #3");
    expect(back()).toHaveFocus();

    await userEvent.click(back());
    rerender(<PullRequestsPanel context={onApi} />);
    await settle();
    expect(shown()).toBe("Pull request #4");
  });

  it("says it is looking for it, with the list at hand", async () => {
    vi.mocked(api.pullRequestFor).mockImplementation(() => new Promise(() => undefined));
    render(<PullRequestsPanel context={onLogin} />);
    await settle();
    expect(screen.getByRole("status")).toHaveTextContent("Looking for the pull request…");
    await userEvent.click(back());
    expect(panel()).toHaveTextContent("Looking for pull requests…");
  });

  it("asks GitHub again on demand, also when the branch has none yet", async () => {
    hosted = { [tree("login")]: at("login", null) };
    vi.mocked(api.refreshPullRequest).mockResolvedValue(at("login", { number: 8 }));
    render(<PullRequestsPanel context={onLogin} />);
    await settle();
    expect(panel()).toHaveTextContent("No pull request for login yet.");

    await userEvent.click(screen.getByRole("button", { name: "Refresh the pull request" }));
    await settle();
    expect(api.refreshPullRequest).toHaveBeenLastCalledWith(tree("login"));
    expect(shown()).toBe("Pull request #8");

    await userEvent.click(screen.getByRole("button", { name: "Refresh the pull request" }));
    expect(api.refreshPullRequest).toHaveBeenCalledTimes(2);
  });

  it.each([
    [{ kind: "invalidInput", message: "raw" }, "This folder cannot be asked about.", "No se puede consultar esta carpeta."],
    [
      { kind: "unknownRoot", message: "raw" },
      "This folder is not an open project nor where a session works.",
      "Esta carpeta no es un proyecto abierto ni donde trabaja una sesión.",
    ],
    [new Error("ipc closed"), "Something went wrong reading the pull request.", "Algo salió mal al leer el pull request."],
  ])("words why it could not be read by its kind, also where no session works (%o)", async (rejection, english, spanish) => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.pullRequestFor).mockRejectedValue(rejection);
    render(<PullRequestsPanel context={workContext({ projectId: "p-empty", cwd: beta.root })} />);
    await settle();
    expect(screen.getByRole("alert")).toHaveTextContent(english);
    await act(() => i18n.changeLanguage("es"));
    expect(screen.getByRole("alert")).toHaveTextContent(spanish);
  });

  it("gives the hint where no session works too", async () => {
    hosted = { [beta.root]: at("x", null, { availability: "ghMissing" }) };
    render(<PullRequestsPanel context={workContext({ projectId: "p-empty", cwd: beta.root })} />);
    await settle();
    await userEvent.click(within(screen.getByRole("note")).getByRole("link", { name: "cli.github.com" }));
    expect(openExternal).toHaveBeenCalledWith("https://cli.github.com");
  });
});

describe("PRs tab: the list", () => {
  it("lists the pull requests of the project's sessions and subagents, the ones that need the user first", async () => {
    hosted = {
      [tree("login")]: at("login", { number: 3, checks: [check("test", { state: "pending" })] }),
      [tree("api")]: at("api", { number: 4, checks: [check("test", { state: "failing" })], reviewDecision: "changesRequested", unresolvedThreads: 2, mergeable: "conflicting" }),
      [tree("docs")]: at("docs", { number: 2, state: "merged" }),
      [tree("ready")]: at("ready", { number: 5, reviewDecision: "approved" }),
      [beta.root]: at("other", { number: 99 }),
    };
    await renderPanel();

    expect(numbers()).toEqual([4, 5, 3, 2]);
    const needed = within(group("Needs you")).getByRole("button", { name: /^#4 Change api/ });
    for (const fact of ["Open", "1 failing", "Changes requested", "2 unresolved threads", "Has conflicts with main", "Build the API · Plan"]) {
      expect(needed).toHaveTextContent(fact);
    }
    expect(within(group("Ready to merge")).getByRole("button", { name: /Review \(finished\) · Plan$/ })).toBeInTheDocument();
    expect(within(group("In progress")).getByRole("button", { name: /^#3 Change login.*Fix login$/ })).toBeInTheDocument();
    expect(within(group("Merged or closed")).getByRole("button", { name: /^#2 Change docs.*Merged.*Write docs \(finished\)/ })).toBeInTheDocument();
  });

  it("lists a session's pull request under it while its agent is back in the main checkout", async () => {
    // Its hooks report the main checkout again (or it was restored there): it still works in "plan".
    useSessionsStore.getState().upsert(session("s-2", { name: "Plan", cwd: ROOT, activeWorktree: ROOT, workWorktree: tree("plan"), tabOrder: 1 }));
    useSessionsStore.getState().activate("s-1");
    hosted = { [tree("plan")]: at("plan", { number: 7 }) };
    await renderPanel();

    expect(numbers()).toEqual([7]);
    await userEvent.click(within(group("In progress")).getByRole("button", { name: /^#7 Change plan.*Plan$/ }));
    expect(useSessionsStore.getState().activeId).toBe("s-2");
  });

  it("selects the session or the subagent a row is about, by click and by keyboard, and stays in front", async () => {
    useRightPanelStore.getState().setTabs(["changes", "pulls", "subagents"]);
    hosted = { [tree("login")]: at("login", { number: 3 }), [tree("api")]: at("api", { number: 4 }) };
    await renderPanel();

    await userEvent.click(screen.getByRole("button", { name: /^#3 / }));
    expect(useSessionsStore.getState().activeId).toBe("s-1");
    expect(screen.getByRole("button", { name: /^#3 / })).toHaveAttribute("aria-current", "true");

    screen.getByRole("button", { name: /^#4 / }).focus();
    await userEvent.keyboard("{Enter}");
    expect(useSessionsStore.getState().activeId).toBe("s-2");
    expect(useAgentsStore.getState().selected).toEqual({ sessionId: "s-2", agentId: "a-1" });
    expect(screen.getByRole("button", { name: /^#4 / })).toHaveAttribute("aria-current", "true");
    expect(useRightPanelStore.getState().layout.groups[0]?.active).toBe("pulls");
  });

  it("is one row for a branch several work on, with a button for each of the others", async () => {
    const shared = at("login", { number: 3 }, { worktrees: [tree("login"), tree("api")] });
    hosted = { [tree("login")]: shared, [tree("api")]: shared };
    await renderPanel();

    expect(numbers()).toEqual([3]);
    const others = screen.getByRole("list", { name: "Also on this branch" });
    await userEvent.click(within(others).getByRole("button", { name: "Build the API · Plan" }));
    expect(useAgentsStore.getState().selected).toEqual({ sessionId: "s-2", agentId: "a-1" });
  });

  it("opens a row's pull request in the browser and copies its address, selecting nothing", async () => {
    vi.mocked(clipboard.writeClipboardText).mockResolvedValue(undefined);
    hosted = { [tree("login")]: at("login", { number: 3 }) };
    await renderPanel();

    await userEvent.click(screen.getByRole("button", { name: "Open pull request #3 in the browser" }));
    await userEvent.click(screen.getByRole("button", { name: "Copy the link to pull request #3" }));

    expect(openExternal).toHaveBeenCalledWith("https://github.com/acme/app/pull/3");
    expect(clipboard.writeClipboardText).toHaveBeenCalledWith("https://github.com/acme/app/pull/3");
    expect(useSessionsStore.getState().activeId).toBe("s-2");
  });

  it("follows the news, and drops a cleared subagent's pull request unless someone else has its branch", async () => {
    const onDocs = (worktrees: string[]) => at("docs", { number: 2 }, { worktrees });
    hosted = { [tree("docs")]: onDocs([tree("docs")]), [tree("api")]: at("api", { number: 4 }) };
    await renderPanel();
    expect(numbers()).toEqual([4, 2]);

    act(() => {
      usePullsStore.getState().apply(at("api", { number: 4, state: "merged" }));
    });
    expect(numbers()).toEqual([2, 4]);

    act(() => {
      useAgentsStore.setState(({ runs }) => ({ runs: { "s-2": (runs["s-2"] ?? []).filter((run) => run.id !== "a-2") } }));
    });
    expect(numbers()).toEqual([4]);
  });

  it("keeps the pull request of an ended subagent whose worktree was removed", async () => {
    useWorktreesStore.setState({
      byProject: { [alpha.id]: [{ path: ROOT, branch: "main", head: null, isMain: true, locked: false, prunable: false }] },
    });
    hosted = { [tree("docs")]: at("docs", { number: 2 }) };
    await renderPanel();

    expect(api.pullRequestFor).toHaveBeenCalledWith(tree("docs"));
    expect(numbers()).toEqual([2]);
  });

  it("says it is looking, then that there is none", async () => {
    let answer: (view: PullRequest | null) => void = () => undefined;
    vi.mocked(api.pullRequestFor).mockImplementation(() => new Promise((resolve) => (answer = resolve)));
    useAgentsStore.setState({ runs: { "s-2": [] } });
    useSessionsStore.getState().remove("s-1", [alpha]);
    await renderPanel();
    await userEvent.click(screen.getByRole("button", { name: "All pull requests" }));
    expect(panel()).toHaveAttribute("aria-busy", "true");
    expect(panel()).toHaveTextContent("Looking for pull requests…");

    await act(async () => {
      answer(null);
      await Promise.resolve();
    });
    expect(panel()).toHaveAttribute("aria-busy", "false");
    expect(panel()).toHaveTextContent("No pull requests yet.");
  });

  it.each([
    ["ghMissing", /Install the GitHub CLI/],
    ["notAuthenticated", /gh auth login/],
    ["unsupportedRemote", /only for repositories hosted on GitHub/],
  ] as const)("says once why GitHub cannot be asked: %s", async (availability, hint) => {
    hosted = {
      [tree("login")]: at("login", null, { availability }),
      [tree("api")]: at("api", null, { availability }),
    };
    await renderPanel();
    expect(panel()).toHaveTextContent(hint);
    expect(panel().children).toHaveLength(1);
    expect(panel()).not.toHaveTextContent("No pull requests yet");
  });

  it("offers to try again what could not be read, under what is known", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    hosted = { [tree("login")]: at("login", { number: 3 }) };
    vi.mocked(api.pullRequestFor).mockImplementation((path) =>
      path === tree("api") ? Promise.reject(Object.assign(new Error("git"), { kind: "gitFailed" })) : Promise.resolve(hosted[path] ?? null),
    );
    vi.mocked(api.refreshPullRequest).mockResolvedValue(at("api", { number: 4 }));
    await renderPanel();
    expect(numbers()).toEqual([3]);

    await userEvent.click(screen.getByRole("button", { name: "Try again" }));
    await settle();

    expect(api.refreshPullRequest).toHaveBeenCalledExactlyOnceWith(tree("api"));
    expect(numbers()).toEqual([4, 3]);
    expect(screen.queryByRole("button", { name: "Try again" })).not.toBeInTheDocument();
  });

  it("asks for a project when none is open", () => {
    render(<PullRequestsPanel context={null} />);
    expect(screen.getByText("Open a project to see its pull requests.")).toBeInTheDocument();
  });

  it("speaks Spanish", async () => {
    hosted = { [tree("docs")]: at("docs", { number: 2, state: "closed" }) };
    await act(() => i18n.changeLanguage("es"));
    await renderPanel();
    expect(within(group("Fusionados o cerrados")).getByRole("button", { name: /Write docs \(terminado\) · Plan$/ })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Copiar el enlace al pull request #2" })).toBeInTheDocument();
    await act(() => i18n.changeLanguage("en"));
  });
});
