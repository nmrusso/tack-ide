import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectView } from "@/bindings";
import { useAgents } from "@/features/agents";
import { agentRun, emitAgentsChanged, resetAgentsApiFake } from "@/features/agents/testing";
import { resetChangesApiFake } from "@/features/changes/testing";
import { directoryEntry, resetFilesApiFake } from "@/features/files/testing";
import { useInbox } from "@/features/inbox";
import { pendingRequest, resetInboxApiFake } from "@/features/inbox/testing";
import { useProjects, type ProjectWorktree } from "@/features/projects";
import { alpha, emitWorktreesChanged, resetProjectsApiFake, resetWorktreesApiFake, seedOpenProjects } from "@/features/projects/testing";
import { resetProvidersApiFake } from "@/features/providers/testing";
import { usePullRequests } from "@/features/pulls";
import { pullRequest, pullStatus, type PullRequestChange } from "@/features/pulls/testing";
import { NewSessionDialog, useSessions, useSessionsStore, type SessionView } from "@/features/sessions";
import { CLAUDE, emitSessionChange, resetSessionsApiFake, seedOpenSessions, session as aSession } from "@/features/sessions/testing";
import { i18n } from "@/shared/i18n";
import { useShortcutDispatcher } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { settle } from "@/shared/testing/settle";
import { ProjectSettingsDialog } from "../ProjectSettingsDialog";
import type { ProjectSettingsPages } from "../projectSettingsPages";
import { SessionSidebar } from "./SessionSidebar";

/**
 * The sessions sidebar at its own boundary (TECHNICAL.md §3.5 Project, Context): each project's
 * sessions with their subagents nested (where each works, pull requests, waiting requests, clearing
 * the finished ones), the context selector in the Files header (Auto, pinned, or the linked
 * worktree's label) with the file tree following it, and what the rows' menus open (Project
 * settings → Worktrees, the New session dialog). The backend is faked at each feature's adapter and
 * the features' root hooks load and follow it, as the composition root mounts them. How the other
 * panels and the status bar follow the same context is in `app/integration.test.tsx`.
 */

vi.mock("@/bindings", async () =>
  (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
);
vi.mock("@/features/agents/adapters/agentsApi", async (importOriginal) => (await import("@/features/agents/adapters/agentsApi.fake")).mockAgentsApi(importOriginal));
vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) =>
  (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal),
);
vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => (await import("@/features/files/adapters/filesApi.fake")).mockFilesApi(importOriginal));
vi.mock("@/features/inbox/adapters/inboxApi", async (importOriginal) => (await import("@/features/inbox/adapters/inboxApi.fake")).mockInboxApi(importOriginal));
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
vi.mock("@/features/projects/adapters/worktreesApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/worktreesApi.fake")).mockWorktreesApi(importOriginal),
);
vi.mock("@/features/providers/adapters/providersApi", async (importOriginal) =>
  (await import("@/features/providers/adapters/providersApi.fake")).mockProvidersApi(importOriginal),
);
vi.mock("@/features/pulls/adapters/pullsApi", async (importOriginal) => (await import("@/features/pulls/adapters/pullsApi.fake")).mockPullsApi(importOriginal));
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);

// Other features' adapters: as the mocks made them (to stub and inspect their calls).
const agentsApi = await vi.importMock<typeof import("@/features/agents/adapters/agentsApi")>("@/features/agents/adapters/agentsApi");
const filesApi = await vi.importMock<typeof import("@/features/files/adapters/filesApi")>("@/features/files/adapters/filesApi");
const inboxApi = await vi.importMock<typeof import("@/features/inbox/adapters/inboxApi")>("@/features/inbox/adapters/inboxApi");
const projectsApi = await vi.importMock<typeof import("@/features/projects/adapters/projectsApi")>("@/features/projects/adapters/projectsApi");
const worktreesApi = await vi.importMock<typeof import("@/features/projects/adapters/worktreesApi")>("@/features/projects/adapters/worktreesApi");
const providersApi = await vi.importMock<typeof import("@/features/providers/adapters/providersApi")>("@/features/providers/adapters/providersApi");
const pullsApi = await vi.importMock<typeof import("@/features/pulls/adapters/pullsApi")>("@/features/pulls/adapters/pullsApi");
const sessionsApi = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");

const ROOT = "/work/alpha";
const FEAT = `${ROOT}/.claude/worktrees/feat`;
const FIX = `${ROOT}/.claude/worktrees/fix`;

const worktree = (path: string, branch: string | null, isMain = false): ProjectWorktree => ({
  path,
  branch,
  head: "abc123",
  isMain,
  locked: false,
  prunable: false,
});
const MAIN_WT = worktree(ROOT, "main", true);
const FEAT_WT = worktree(FEAT, "feat");
const FIX_WT = worktree(FIX, "fix");

/** A session as the backend reports it, "api" unless `overrides` names it. */
function session(id: string, overrides: Partial<SessionView> = {}): SessionView {
  return aSession(id, { name: "api", ...overrides });
}

const BRANCHES: Readonly<Record<string, string>> = { [ROOT]: "main", [FEAT]: "feat", [FIX]: "fix" };

/** Project settings' pages the composition root adds (Worktrees is the projects feature's own). */
const NO_PAGES: ProjectSettingsPages = { artifacts: () => null, run: () => null };

/** The sidebar with what its menus open, and the root hooks of the features it shows (as `App` mounts them). */
function SidebarHarness() {
  useShortcutDispatcher();
  useProjects();
  useSessions();
  useAgents();
  usePullRequests();
  useInbox();
  return (
    <>
      <SessionSidebar />
      <ProjectSettingsDialog pages={NO_PAGES} onClosed={() => undefined} />
      <NewSessionDialog />
    </>
  );
}

/** alpha open with `sessions` ("api" alone by default), each where its active worktree says (StrictMode, as `main.tsx`). */
async function renderSidebar(open: { projects?: ProjectView[]; sessions?: SessionView[] } = {}) {
  const sessions = open.sessions ?? [session("s-a")];
  seedOpenProjects(open.projects ?? [alpha]);
  seedOpenSessions(sessions);
  // A session with an active worktree is one whose main agent moved there: the backend says so.
  vi.mocked(sessionsApi.sessionLocation).mockImplementation((id) => {
    const listed = sessions.find((s) => s.id === id);
    const cwd = listed?.activeWorktree ?? listed?.cwd ?? ROOT;
    return Promise.resolve({ cwd, branch: BRANCHES[cwd] ?? null, source: { kind: "launched" }, since: null });
  });
  const user = userEvent.setup();
  render(
    <StrictMode>
      <SidebarHarness />
    </StrictMode>,
  );
  await settle();
  return user;
}

const sidebar = () => within(screen.getByRole("complementary", { name: "Projects and sessions" }));
const sideItem = (id: string) => {
  const item = screen
    .getByRole("complementary", { name: "Projects and sessions" })
    .querySelector<HTMLElement>(`[data-session-id="${id}"]`);
  if (!item) throw new Error(`no sidebar item for ${id}`);
  return within(item);
};
/** The context selector in the Files header. */
const filesContext = () => sidebar().getByRole("combobox", { name: /^Context:/ });
/** The context in the Files header: the selector, or its read-only label. */
const filesContextLabel = () => sidebar().getByLabelText(/^Context:/);

async function pickContext(user: ReturnType<typeof userEvent.setup>, option: RegExp) {
  await user.click(filesContext());
  await user.click(await screen.findByRole("option", { name: option }));
  await settle();
}

beforeEach(() => {
  localStorage.clear();
  installFakeResizeObserver();
  for (const reset of [
    resetAgentsApiFake,
    resetChangesApiFake,
    resetFilesApiFake,
    resetInboxApiFake,
    resetProjectsApiFake,
    resetWorktreesApiFake,
    resetProvidersApiFake,
    resetSessionsApiFake,
  ]) {
    reset();
  }
  vi.mocked(providersApi.listProviders).mockResolvedValue([CLAUDE]);
  vi.mocked(filesApi.listDirectory).mockImplementation((_root, path) => Promise.resolve([directoryEntry(`${path}/src`, "directory")]));
  vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT]);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("sidebar: project → sessions → subagents", () => {
  it("lists no worktree rows; a session row labels its worktree only when it is not the main one", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
    await renderSidebar({
      sessions: [session("s-a", { activeWorktree: FEAT }), session("s-b", { name: "docs", tabOrder: 1, activeWorktree: ROOT })],
    });

    expect(sidebar().queryByRole("list", { name: /^Worktrees of/ })).not.toBeInTheDocument();
    expect(sidebar().queryByRole("button", { name: /^main/ })).not.toBeInTheDocument();
    expect(sideItem("s-a").getByLabelText("Works in feat")).toHaveTextContent("feat");
    expect(sideItem("s-b").queryByLabelText(/^Works in/)).not.toBeInTheDocument();
  });

  it("nests each session's subagents: running ones shown, finished ones folded in a collapsed group", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
    vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([
      agentRun({ id: "x", sessionId: "s-a", agentType: "Explore", description: "Map the hooks", activeWorktree: FIX }),
      agentRun({ id: "y", sessionId: "s-a", agentType: "Plan", description: "Plan the split", activeWorktree: ROOT }),
      agentRun({ id: "z", sessionId: "s-a", description: "Old review", status: { state: "done" }, finishedAt: 10 }),
      agentRun({ id: "w", sessionId: "s-a", description: "Broken run", status: { state: "failed", reason: "boom" }, finishedAt: 12 }),
    ]);
    const user = await renderSidebar();

    const subagents = () => within(sidebar().getByRole("list", { name: "Subagents of api" }));
    expect(subagents().getByRole("button", { name: /Map the hooks/ })).toBeInTheDocument();
    expect(subagents().getByRole("button", { name: /Plan the split/ })).toBeInTheDocument();
    expect(subagents().getByLabelText("Works in fix")).toBeInTheDocument();
    expect(subagents().queryByLabelText("Works in main")).not.toBeInTheDocument();
    const folded = subagents().getByRole("button", { name: "2 finished" });
    expect(folded).toHaveAttribute("aria-expanded", "false");
    expect(subagents().queryByRole("button", { name: /^Old review/ })).not.toBeInTheDocument();

    await user.click(folded);
    expect(folded).toHaveAttribute("aria-expanded", "true");
    expect(subagents().getByRole("button", { name: /^Old review/ })).toBeInTheDocument();
    expect(subagents().getByRole("button", { name: /^Broken run/ })).toBeInTheDocument();
    await user.click(folded);

    // One finishing live joins the folded group.
    emitAgentsChanged({
      change: "finished",
      sessionId: "s-a",
      run: agentRun({ id: "y", sessionId: "s-a", agentType: "Plan", description: "Plan the split", status: { state: "done" } }),
    });
    expect(subagents().getByRole("button", { name: "3 finished" })).toBeInTheDocument();
    expect(subagents().queryByRole("button", { name: /Plan the split/ })).not.toBeInTheDocument();
  });
});

describe("sidebar: what the subagents do, without selecting them", () => {
  const rowsOf = (id: string) => [...document.querySelectorAll<HTMLElement>(`[data-session-id="${id}"] [data-agent-id]`)];
  const stateOf = (row: HTMLElement | undefined) => row?.querySelector("[data-agent-state]")?.getAttribute("data-agent-state");

  it("one that waits for the user comes first and says what it asks; each state has its mark and its words", async () => {
    vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([
      agentRun({ id: "w", sessionId: "s-a", description: "Read the docs" }),
      agentRun({ id: "q", sessionId: "s-a", description: "Map the API", status: { state: "silent", since: 0 } }),
      agentRun({ id: "x", sessionId: "s-a", description: "Write the tests", status: { state: "waiting", since: 0 } }),
    ]);
    vi.mocked(inboxApi.listPendingRequests).mockResolvedValue([
      pendingRequest({ id: "r", sessionId: "s-a", agentId: "x", agentType: "Explore" }),
    ]);
    await renderSidebar();

    const rows = rowsOf("s-a");
    expect(rows.map((row) => [row.getAttribute("data-agent-id"), stateOf(row)])).toEqual([
      ["x", "waiting"],
      ["w", "running"],
      ["q", "silent"],
    ]);
    const asking = sideItem("s-a").getByRole("button", { name: /Write the tests/ });
    expect(asking).toHaveTextContent("Waiting for you: Bash: pnpm test");
    expect(asking.title).toContain("Waiting for you: Bash: pnpm test");
    expect(sideItem("s-a").getByRole("button", { name: /Read the docs/ }).title).toContain("Running");
  });

  it("its session's row says so too: a subagent waits, or works in the background", async () => {
    const run = agentRun({ id: "x", sessionId: "s-a", description: "Write the tests" });
    vi.mocked(agentsApi.listSessionAgents).mockImplementation((id) => Promise.resolve(id === "s-a" ? [run] : []));
    await renderSidebar({ sessions: [session("s-a", { status: { state: "idle" } })] });

    const row = () => sideItem("s-a").getByRole("button", { name: "api" });
    const tone = () => row().querySelector("[data-tone]")?.getAttribute("data-tone");
    expect(row()).toHaveAccessibleDescription(/^Working in the background/);
    expect(tone()).toBe("background");

    emitAgentsChanged({ change: "waiting", sessionId: "s-a", run: { ...run, status: { state: "waiting", since: 0 } } });
    expect(row()).toHaveAccessibleDescription(/^A subagent waits for you/);
    expect(tone()).toBe("waiting");
  });
});

describe("sidebar: clearing finished subagents", () => {
  const running = agentRun({ id: "x", sessionId: "s-a", agentType: "Explore", description: "Map the hooks" });
  const review = agentRun({ id: "z", sessionId: "s-a", description: "Old review", status: { state: "done" }, finishedAt: 10 });
  const broken = agentRun({
    id: "w",
    sessionId: "s-a",
    description: "Broken run",
    status: { state: "failed", reason: "boom" },
    finishedAt: 12,
  });
  const finishedRuns = () => [running, review, broken];
  const subagents = () => within(sidebar().getByRole("list", { name: "Subagents of api" }));

  beforeEach(() => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT]);
    vi.mocked(agentsApi.listSessionAgents).mockResolvedValue(finishedRuns());
    vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue({ fromLine: 0, nextLine: 0, entries: [] });
    vi.mocked(agentsApi.dismissAgent).mockResolvedValue(undefined);
    vi.mocked(agentsApi.dismissFinishedAgents).mockResolvedValue(["z", "w"]);
  });

  it("a finished row has a keyboard-reachable clear button; a running one has none", async () => {
    const user = await renderSidebar();
    await user.click(subagents().getByRole("button", { name: "2 finished" }));

    expect(subagents().queryByRole("button", { name: "Clear Map the hooks" })).not.toBeInTheDocument();
    const clear = subagents().getByRole("button", { name: "Clear Old review" });
    clear.focus();
    await user.keyboard("{Enter}");
    await settle();

    expect(agentsApi.dismissAgent).toHaveBeenCalledWith("s-a", "z");
    expect(subagents().queryByRole("button", { name: /^Old review/ })).not.toBeInTheDocument();
    expect(subagents().getByRole("button", { name: "1 finished" })).toBeInTheDocument();
    expect(subagents().getByRole("button", { name: /Map the hooks/ })).toBeInTheDocument();
  });

  it("Clear finished on the group clears every finished one; the running ones stay", async () => {
    const user = await renderSidebar();

    await user.click(subagents().getByRole("button", { name: "Clear the finished subagents of api" }));
    await settle();

    expect(agentsApi.dismissFinishedAgents).toHaveBeenCalledWith("s-a");
    expect(subagents().queryByRole("button", { name: /finished$/ })).not.toBeInTheDocument();
    expect(subagents().getByRole("button", { name: /Map the hooks/ })).toBeInTheDocument();
  });

  it("the session's context menu clears the finished ones too", async () => {
    const user = await renderSidebar();

    fireEvent.contextMenu(sideItem("s-a").getByRole("button", { name: "api" }));
    await user.click(screen.getByRole("menuitem", { name: "Clear finished subagents" }));
    await settle();

    expect(agentsApi.dismissFinishedAgents).toHaveBeenCalledWith("s-a");
    expect(subagents().queryByRole("button", { name: /finished$/ })).not.toBeInTheDocument();
  });

  it("the menu item is off while no subagent has finished", async () => {
    vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([running]);
    await renderSidebar();

    fireEvent.contextMenu(sideItem("s-a").getByRole("button", { name: "api" }));

    expect(screen.getByRole("menuitem", { name: "Clear finished subagents" })).toHaveAttribute("aria-disabled", "true");
  });

  it("a clear from another window drops the row here too", async () => {
    const user = await renderSidebar();
    await user.click(subagents().getByRole("button", { name: "2 finished" }));

    emitAgentsChanged({ change: "dismissed", sessionId: "s-a", run: review });

    expect(subagents().queryByRole("button", { name: /^Old review/ })).not.toBeInTheDocument();
    expect(subagents().getByRole("button", { name: "1 finished" })).toBeInTheDocument();
  });
});

describe("sidebar: clearing stalled and silent subagents (S24)", () => {
  const silent = agentRun({ id: "q", sessionId: "s-a", description: "Map the API", status: { state: "silent", since: 0 } });
  const stalled = agentRun({
    id: "st",
    sessionId: "s-a",
    description: "Run it",
    status: { state: "stalled", tool: { name: "Bash", summary: "sleep 999" }, since: 0 },
  });
  const asking = agentRun({ id: "x", sessionId: "s-a", description: "Write the tests", status: { state: "waiting", since: 0 } });
  const row = () => sideItem("s-a");
  const clearOf = (name: string) => row().queryByRole("button", { name: `Clear ${name} from the list` });

  beforeEach(() => {
    vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([silent, stalled]);
    vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue({ fromLine: 0, nextLine: 0, entries: [] });
    vi.mocked(agentsApi.dismissAgent).mockResolvedValue(undefined);
  });

  it("each has a clear button, always in sight, that says it does not stop it; one that waits has none", async () => {
    vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([silent, stalled, asking]);
    await renderSidebar();

    for (const button of [clearOf("Map the API"), clearOf("Run it")]) {
      expect(button).toHaveAccessibleDescription(/does not stop the subagent.*comes back/);
      expect(button?.className).not.toMatch(/opacity-0/);
    }
    expect(clearOf("Write the tests")).toBeNull();
  });

  it("from the keyboard, it leaves the list, the counter and the session's alert at once; working again, it is back", async () => {
    const user = await renderSidebar({ sessions: [session("s-a", { status: { state: "idle" } })] });
    expect(row().getByRole("status", { name: "Subagents running: 2. Stalled or silent: 2" })).toHaveAttribute("data-alert", "true");

    for (const name of ["Map the API", "Run it"]) {
      clearOf(name)?.focus();
      await user.keyboard("{Enter}");
      await settle();
    }

    expect(vi.mocked(agentsApi.dismissAgent).mock.calls).toEqual([["s-a", "q"], ["s-a", "st"]]);
    expect(row().queryByRole("list", { name: "Subagents of api" })).not.toBeInTheDocument();
    expect(row().queryByRole("status", { name: /^Subagents running/ })).not.toBeInTheDocument();
    expect(row().getByRole("button", { name: "api" })).not.toHaveAccessibleDescription(/background/);

    emitAgentsChanged({ change: "updated", sessionId: "s-a", run: { ...silent, status: { state: "running" } } });
    expect(row().getByRole("button", { name: "Map the API" })).toBeInTheDocument();
    expect(row().getByRole("status", { name: "Subagents running: 1" })).toHaveAttribute("data-alert", "false");
  });

  it("clearing the selected one gives the selection back to its session", async () => {
    const user = await renderSidebar();
    await user.click(row().getByRole("button", { name: "Map the API" }));
    expect(row().getByRole("button", { name: "Map the API" })).toHaveAttribute("aria-current", "true");

    await user.click(row().getByRole("button", { name: "Clear Map the API from the list" }));
    await settle();

    expect(row().getByRole("button", { name: "api" })).toHaveAttribute("aria-current", "true");
    expect(row().getByRole("button", { name: "Run it" })).not.toHaveAttribute("aria-current");
  });
});

describe("pull requests and waiting requests on the rows (M12)", () => {
  it("badges the session and subagent rows on a branch with a pull request; the default branch shows none", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
    vi.mocked(agentsApi.listSessionAgents).mockImplementation((id) =>
      Promise.resolve(
        id === "s-a" ? [agentRun({ id: "x", sessionId: "s-a", description: "Map the hooks", activeWorktree: FIX })] : [],
      ),
    );
    vi.mocked(pullsApi.pullRequestFor).mockImplementation((path) =>
      Promise.resolve(
        path === FEAT
          ? pullRequest({ branch: "feat", worktrees: [FEAT], status: pullStatus({ number: 12 }) })
          : path === FIX
            ? pullRequest({ branch: "fix", worktrees: [FIX], status: pullStatus({ number: 13, reviewDecision: "approved" }) })
            : null,
      ),
    );
    await renderSidebar({
      sessions: [session("s-a", { activeWorktree: FEAT }), session("s-b", { name: "docs", tabOrder: 1, activeWorktree: ROOT })],
    });

    expect(sideItem("s-a").getByRole("img", { name: /^Pull request #12/ })).toHaveAttribute("data-checks", "passing");
    expect(sideItem("s-a").getByRole("img", { name: /^Pull request #13/ })).toHaveAttribute("data-review", "approved");
    expect(sideItem("s-b").queryByRole("img", { name: /^Pull request/ })).not.toBeInTheDocument();
    // One lookup per worktree, however many rows and panels show it.
    expect(vi.mocked(pullsApi.pullRequestFor).mock.calls.filter(([path]) => path === FEAT)).toHaveLength(1);
  });

  it("keeps the pull request of the worktree a session works in while its hooks report the main checkout", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT]);
    vi.mocked(pullsApi.pullRequestFor).mockImplementation((path) =>
      Promise.resolve(path === FEAT ? pullRequest({ branch: "feat", worktrees: [FEAT], status: pullStatus({ number: 12 }) }) : null),
    );
    // Restored at its launch folder (the main checkout), still working in feat.
    await renderSidebar({ sessions: [session("s-a", { workWorktree: FEAT })] });
    expect(sideItem("s-a").getByRole("img", { name: /^Pull request #12/ })).toBeInTheDocument();

    // Its agent goes into feat and its hooks report the main checkout again.
    for (const [cwd, branch] of [
      [FEAT, "feat"],
      [ROOT, "main"],
    ] as const) {
      emitSessionChange({ change: "locationChanged", sessionId: "s-a", cwd, branch, source: { kind: "agent", tool: null }, since: null });
      emitSessionChange({ change: "workContextChanged", sessionId: "s-a", worktreePath: cwd, workWorktree: FEAT });
      await settle();
      expect(sideItem("s-a").getByRole("img", { name: /^Pull request #12/ })).toBeInTheDocument();
    }
    // Its location is still where it is: the main checkout.
    expect(sideItem("s-a").queryByText("feat")).not.toBeInTheDocument();
  });

  it("keeps names readable: a name keeps up to 16 characters before any badge shrinks it", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
    vi.mocked(agentsApi.listSessionAgents).mockImplementation((id) =>
      Promise.resolve(
        id === "s-a"
          ? [agentRun({ id: "x", sessionId: "s-a", description: "Map every hook the app registers", activeWorktree: FIX })]
          : [],
      ),
    );
    await renderSidebar({
      sessions: [
        session("s-a", { name: "orders pagination and the cursor API", activeWorktree: FEAT }),
        session("s-b", { name: "auth", tabOrder: 1 }),
      ],
    });

    // The floor in characters of the row's name (`--name-chars` on its button, turned into a width by its class).
    const floorOf = (text: string) =>
      sidebar().getByText(text, { selector: "span" }).closest("button")?.style.getPropertyValue("--name-chars");
    expect(floorOf("orders pagination and the cursor API")).toBe("16");
    // A short one has no floor: the row never shrinks it at all.
    expect(floorOf("auth")).toBe("");
    expect(floorOf("Map every hook the app registers")).toBe("16");
  });

  it("a row waiting on the user shows its waiting count before its pull request; when they do not fit by the name they go whole to a line below it", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
    vi.mocked(agentsApi.listSessionAgents).mockImplementation((id) =>
      Promise.resolve(
        id === "s-a" ? [agentRun({ id: "x", sessionId: "s-a", description: "Map the hooks", activeWorktree: FIX })] : [],
      ),
    );
    vi.mocked(pullsApi.pullRequestFor).mockImplementation((path) =>
      Promise.resolve(
        path === FEAT
          ? pullRequest({ branch: "feat", worktrees: [FEAT], status: pullStatus({ number: 12 }) })
          : path === FIX
            ? pullRequest({ branch: "fix", worktrees: [FIX], status: pullStatus({ number: 13 }) })
            : null,
      ),
    );
    vi.mocked(inboxApi.listPendingRequests).mockResolvedValue([
      pendingRequest({ id: "r1", sessionId: "s-a", cwd: FEAT }),
      pendingRequest({ id: "r2", sessionId: "s-a", agentId: "x", agentType: "Explore", cwd: FIX }),
    ]);
    await renderSidebar({ sessions: [session("s-a", { name: "orders pagination and the cursor API", activeWorktree: FEAT })] });

    const item = screen
      .getByRole("complementary", { name: "Projects and sessions" })
      .querySelector<HTMLElement>('[data-session-id="s-a"]');
    const sessionRow = item?.querySelector<HTMLElement>(":scope > div");
    const subagentRow = item?.querySelector<HTMLElement>('[data-agent-id="x"]');
    if (!sessionRow || !subagentRow) throw new Error("no session or subagent row for s-a");
    for (const [row, count, worksIn, pull] of [
      // The session counts its subagents' requests too.
      [sessionRow, /^2 requests waiting/, "Works in feat", /^Pull request #12/],
      [subagentRow, /^1 request waiting/, "Works in fix", /^Pull request #13/],
    ] as const) {
      const waiting = within(row).getByRole("button", { name: count });
      const details = within(row).getByLabelText(worksIn).closest("[data-row-details]");
      const badge = within(row).getByRole("img", { name: pull });
      // The waiting count sits right after the name, before the pull request.
      expect(waiting.compareDocumentPosition(badge) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
      // The row wraps: the number is never cut, only the worktree's label is.
      expect(row).toHaveClass("flex-wrap");
      expect(details).toContainElement(badge);
      expect(badge).toHaveClass("shrink-0");
      expect(badge).toHaveTextContent(/#1[23]/);
    }
  });

  it("updates every row on the branch when the backend has news", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT]);
    let announce: (change: PullRequestChange) => void = () => undefined;
    vi.mocked(pullsApi.onPullRequestChanged).mockImplementation((listener) => {
      announce = (change) => {
        act(() => {
          listener(change);
        });
      };
      return Promise.resolve(() => undefined);
    });
    vi.mocked(pullsApi.pullRequestFor).mockImplementation((path) =>
      Promise.resolve(path === FEAT ? pullRequest({ branch: "feat", worktrees: [FEAT], status: null }) : null),
    );
    await renderSidebar({ sessions: [session("s-a", { activeWorktree: FEAT })] });
    expect(sideItem("s-a").queryByRole("img", { name: /^Pull request/ })).not.toBeInTheDocument();

    announce(
      pullRequest({
        branch: "feat",
        worktrees: [FEAT],
        status: pullStatus({ number: 77, checks: [], reviewDecision: "changesRequested" }),
      }),
    );

    const badge = sideItem("s-a").getByRole("img", { name: /^Pull request #77/ });
    expect(badge).toHaveAttribute("data-review", "changesRequested");
    expect(badge).toHaveAttribute("data-checks", "none");
  });
});

describe("context selector in the Files header (the tree follows it)", () => {
  it("never lists a worktree twice, even if git reports it twice", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FEAT_WT, { ...MAIN_WT }]);
    const user = await renderSidebar();

    await user.click(filesContext());
    const options = await screen.findAllByRole("option");
    expect(options.map((o) => o.textContent)).toEqual(["Auto", "mainactive", "feat"]);
  });

  it("follows worktrees added or removed outside the app", async () => {
    const user = await renderSidebar();
    expect(worktreesApi.listProjectWorktrees).toHaveBeenCalledWith(alpha.id);

    emitWorktreesChanged({ projectId: alpha.id, worktrees: [MAIN_WT, FIX_WT] });
    await user.click(filesContext());
    const options = await screen.findAllByRole("option");
    expect(options.map((o) => o.textContent)).toEqual(["Auto", "mainactive", "fix"]);
  });

  it("while pinned, Back to the session goes back to Auto", async () => {
    const user = await renderSidebar();
    await pickContext(user, /^feat/);
    const back = () => sidebar().queryByRole("button", { name: "Back to api" });
    expect(back()).toBeInTheDocument();

    await user.click(sidebar().getByRole("button", { name: "Back to api" }));
    await settle();

    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(ROOT, ROOT, expect.anything());
    expect(filesContext()).toHaveAccessibleName("Context: Auto (main)");
    expect(back()).not.toBeInTheDocument();
  });

  it("selecting the session again clears the pin", async () => {
    const user = await renderSidebar();
    await pickContext(user, /^feat/);
    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(FEAT, FEAT, expect.anything());

    await user.click(sideItem("s-a").getByRole("button", { name: "api" }));
    await settle();

    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(ROOT, ROOT, expect.anything());
    expect(filesContext()).toHaveAccessibleName("Context: Auto (main)");
  });

  it("is a read-only label while the session works in a linked worktree", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
    await renderSidebar({ sessions: [session("s-a", { activeWorktree: FEAT })] });

    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(FEAT, FEAT, expect.anything());
    expect(filesContextLabel()).toHaveAccessibleName("Context: feat");
    expect(filesContextLabel()).toHaveTextContent("feat");
    expect(filesContextLabel()).toHaveAttribute("title", expect.stringMatching(/^api works in feat/));
    expect(sidebar().queryByRole("combobox", { name: /^Context:/ })).not.toBeInTheDocument();
  });

  it("on Auto, follows the session's own move into another worktree", async () => {
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
    await renderSidebar();
    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(ROOT, ROOT, expect.anything());

    emitSessionChange({ change: "locationChanged", sessionId: "s-a", cwd: FIX, branch: "fix", source: { kind: "agent", tool: "EnterWorktree" }, since: null });
    emitSessionChange({ change: "workContextChanged", sessionId: "s-a", worktreePath: FIX });
    await settle();

    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(FIX, FIX, expect.anything());
    expect(filesContextLabel()).toHaveAccessibleName("Context: fix");
  });
});

describe("project settings: worktree mode and name template", () => {
  it("opens from the project's menu and saves the mode and template", async () => {
    vi.mocked(projectsApi.updateProjectSettings).mockImplementation((projectId, worktreeMode, worktreeNameTemplate) =>
      Promise.resolve({ ...alpha, id: projectId, worktreeMode, worktreeNameTemplate }),
    );
    const user = await renderSidebar();

    fireEvent.contextMenu(sidebar().getByRole("button", { name: "alpha" }));
    await user.click(await screen.findByRole("menuitem", { name: "Project settings…" }));
    await settle();
    const dialog = within(screen.getByRole("dialog", { name: "Project settings" }));
    expect(dialog.getByRole("radio", { name: "Off" })).toBeChecked();
    expect(dialog.getByRole("textbox", { name: "Worktree name" })).toHaveValue("{session}");

    await user.click(dialog.getByRole("radio", { name: "Ask each time" }));
    await user.clear(dialog.getByRole("textbox", { name: "Worktree name" }));
    await user.type(dialog.getByRole("textbox", { name: "Worktree name" }), "wt-{{provider}");
    await user.click(dialog.getByRole("button", { name: "Save" }));
    await settle();

    expect(projectsApi.updateProjectSettings).toHaveBeenCalledWith(alpha.id, "ask", "wt-{provider}");
    expect(screen.queryByRole("dialog", { name: "Project settings" })).not.toBeInTheDocument();
  });

  it("says why the backend refused (not a git repository) and stays open", async () => {
    vi.mocked(projectsApi.updateProjectSettings).mockRejectedValue({ kind: "notAGitRepository", message: "no git" });
    const user = await renderSidebar();

    fireEvent.contextMenu(sidebar().getByRole("button", { name: "alpha" }));
    await user.click(await screen.findByRole("menuitem", { name: "Project settings…" }));
    await settle();
    const dialog = within(screen.getByRole("dialog", { name: "Project settings" }));
    await user.click(dialog.getByRole("radio", { name: "Always create one" }));
    await user.click(dialog.getByRole("button", { name: "Save" }));
    await settle();

    expect(dialog.getByRole("alert")).toHaveTextContent("The folder is not a git repository, so it has no worktrees.");
  });
});

describe("the project's menu in Ask mode", () => {
  beforeEach(() => {
    vi.mocked(sessionsApi.createSession).mockImplementation((request) =>
      Promise.resolve(session("s-new", { name: request.name ?? "Claude 2", tabOrder: 5 })),
    );
  });

  it("from the project's menu in Ask mode, Claude opens the dialog instead of starting at once", async () => {
    const user = await renderSidebar({ projects: [{ ...alpha, worktreeMode: "ask" }] });

    fireEvent.contextMenu(sidebar().getByRole("button", { name: "alpha" }));
    await user.click(await screen.findByRole("menuitem", { name: "New Claude session" }));
    await settle();

    expect(sessionsApi.createSession).not.toHaveBeenCalled();
    expect(screen.getByRole("dialog", { name: "New session in alpha" })).toBeInTheDocument();
  });
});

describe("the sidebar in Spanish", () => {
  it("names the context, Back to the session and the folded subagents in the user's language", async () => {
    vi.mocked(agentsApi.listSessionAgents).mockImplementation((id) =>
      Promise.resolve(
        id === "s-a" ? [agentRun({ id: "z", sessionId: "s-a", description: "Old review", status: { state: "done" } })] : [],
      ),
    );
    vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
    const user = await renderSidebar({
      sessions: [session("s-a"), session("s-b", { name: "docs", tabOrder: 1, activeWorktree: FEAT })],
    });
    await act(async () => {
      await i18n.changeLanguage("es");
    });

    const sidebarEs = within(screen.getByRole("complementary", { name: "Proyectos y sesiones" }));
    expect(sidebarEs.getByRole("combobox", { name: "Contexto: Automático (main)" })).toBeInTheDocument();
    expect(sidebarEs.getByRole("list", { name: "Subagentes de api" })).toBeInTheDocument();
    expect(sidebarEs.getByRole("button", { name: "1 terminado" })).toBeInTheDocument();
    expect(sidebarEs.getByLabelText("Trabaja en feat")).toBeInTheDocument();

    await user.click(sidebarEs.getByRole("combobox", { name: "Contexto: Automático (main)" }));
    await user.click(await screen.findByRole("option", { name: /^fix/ }));
    await settle();
    expect(sidebarEs.getByRole("button", { name: "Volver a api" })).toBeInTheDocument();
    expect(sidebarEs.getByRole("combobox", { name: "Contexto: Fijado: fix" })).toHaveTextContent("Fijadofix");
    expect(useSessionsStore.getState().activeId).toBe("s-a");

    // A session in a linked worktree: the context is a label.
    await user.click(sidebarEs.getByRole("button", { name: "docs" }));
    await settle();
    expect(sidebarEs.getByLabelText("Contexto: feat")).toHaveAttribute("title", expect.stringMatching(/^docs trabaja en feat/));
  });
});
