import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { useMemo } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/agents/adapters/agentsApi";
import type { AgentRun, AgentsChange, TranscriptPage } from "@/features/agents/domain/types";
import { agentRun, transcriptPage } from "@/features/agents/domain/agentRuns.fixtures";
import { openFile } from "@/features/files";
import { workContext } from "@/features/projects/testing";
import { useSessionsStore } from "@/features/sessions";
import { SubagentsPanel } from "./SubagentsPanel";
import type { RequestNotice } from "./requestNotice";
import { useAgents } from "../hooks/useAgents";
import { settle } from "@/shared/testing/settle";

vi.mock("@/features/agents/adapters/agentsApi");
vi.mock("@/features/files", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/files")>()),
  openFile: vi.fn(() => Promise.resolve()),
}));

const MINUTE = 60_000;
let agentsChanged: ((change: AgentsChange) => void) | undefined;
let pushPage: ((page: TranscriptPage) => void) | undefined;

/** What the workbench hands in: the inbox's notice. */
const FakeNotice: RequestNotice = ({ sessionId, agentId }) => <p role="note">{`request of ${agentId} in ${sessionId}`}</p>;

/** The Subagents tab as the app mounts it: the app-level wiring plus the panel, on the active session's context. */
function Harness() {
  useAgents();
  const activeId = useSessionsStore((s) => s.activeId);
  const context = useMemo(
    () => (activeId === null ? null : workContext({ projectId: "p-alpha", cwd: "/work/alpha", sessionId: activeId })),
    [activeId],
  );
  return <SubagentsPanel context={context} RequestNotice={FakeNotice} />;
}

async function renderPanel(sessionId: string | null = "s-1") {
  useSessionsStore.setState({ activeId: sessionId });
  const view = render(<Harness />);
  await settle();
  return view;
}

function changed(change: AgentsChange) {
  act(() => {
    agentsChanged?.(change);
  });
}

const tree = () => screen.getByRole("list", { name: "Subagents" });
const row = (name: RegExp) => screen.getByRole("button", { name });

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(10 * MINUTE);
  agentsChanged = undefined;
  pushPage = undefined;
  vi.mocked(api.onAgentsChanged).mockImplementation((listener) => {
    agentsChanged = listener;
    return Promise.resolve(() => undefined);
  });
  vi.mocked(api.listSessionAgents).mockResolvedValue([]);
  vi.mocked(api.watchAgentTranscript).mockImplementation((_session, _agent, _from, onPage) => {
    pushPage = onPage;
    return Promise.resolve();
  });
  vi.mocked(api.unwatchAgentTranscript).mockResolvedValue(undefined);
});

afterEach(() => {
  vi.useRealTimers();
});

describe("Subagents tab: tree", () => {
  it("asks for a session when none is active", async () => {
    await renderPanel(null);

    expect(screen.getByText("Select a session to see its subagents")).toBeInTheDocument();
    expect(api.listSessionAgents).not.toHaveBeenCalled();
  });

  it("says so when the session has no subagents", async () => {
    await renderPanel();

    expect(api.listSessionAgents).toHaveBeenCalledWith("s-1");
    expect(screen.getByText("No subagents yet")).toBeInTheDocument();
  });

  it("shows the tree with type, description, current tool, tool count and elapsed", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([
      agentRun({
        id: "a",
        agentType: "Explore",
        description: "Find the hook listener",
        startedAt: 7 * MINUTE,
        toolCount: 4,
        currentTool: { name: "Bash", summary: "pnpm test", since: 10 * MINUTE - 12_000 },
      }),
      agentRun({
        id: "a1",
        parentId: "a",
        agentType: "general-purpose",
        description: "Read the docs",
        startedAt: 9 * MINUTE,
      }),
      agentRun({ id: "b", agentType: null, description: null, startedAt: 9 * MINUTE }),
      agentRun({ id: "c", agentType: "", description: "", startedAt: 9 * MINUTE }),
    ]);
    await renderPanel();

    const explore = row(/Explore/);
    expect(explore).toHaveTextContent("Find the hook listener");
    expect(explore).toHaveTextContent("Bash: pnpm test for 12s");
    expect(explore).toHaveTextContent("Tools: 4");
    expect(explore).toHaveTextContent("Time: 3m 00s");
    expect(row(/Read the docs/)).toHaveTextContent("Running");
    // Nameless (or blank-named) ones are still named.
    expect(screen.getAllByRole("button", { name: /^SubagentTime/ })).toHaveLength(2);

    const children = within(tree()).getByRole("list", { name: "Find the hook listener" });
    expect(within(children).getByRole("button", { name: /Read the docs/ })).toBeInTheDocument();
    // Rows are striped, nested lists too.
    expect(tree()).toHaveAttribute("data-zebra");
    expect(children).toHaveAttribute("data-zebra");
  });

  it("updates live from agents-changed events", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([agentRun({ id: "a", agentType: "Explore" })]);
    await renderPanel();

    changed({
      change: "started",
      sessionId: "s-1",
      run: agentRun({ id: "b", agentType: "Plan", description: "Plan the task", startedAt: 10 * MINUTE }),
    });
    changed({
      change: "updated",
      sessionId: "s-1",
      run: agentRun({
        id: "a",
        agentType: "Explore",
        toolCount: 1,
        currentTool: { name: "Grep", summary: "TODO in src", since: 10 * MINUTE },
      }),
    });
    changed({ change: "started", sessionId: "s-2", run: agentRun({ id: "z", sessionId: "s-2", agentType: "Other" }) });

    expect(row(/Explore/)).toHaveTextContent("Grep: TODO in src for 0s");
    expect(row(/Plan the task/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Other/ })).not.toBeInTheDocument();
  });

  it("ticks the elapsed times live", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([
      agentRun({
        id: "a",
        agentType: "Explore",
        startedAt: 10 * MINUTE - 5_000,
        currentTool: { name: "Read", summary: "/work/a.ts", since: 10 * MINUTE - 2_000 },
      }),
    ]);
    await renderPanel();
    expect(row(/Explore/)).toHaveTextContent("Read: /work/a.ts for 2s");

    act(() => {
      vi.advanceTimersByTime(3_000);
    });

    expect(row(/Explore/)).toHaveTextContent("Read: /work/a.ts for 5s");
    expect(row(/Explore/)).toHaveTextContent("Time: 8s");
  });

  it("flags stalled and silent subagents", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([
      agentRun({
        id: "st",
        agentType: "Stuck",
        status: { state: "stalled", tool: { name: "Bash", summary: "sleep 999" }, since: 4 * MINUTE },
      }),
      agentRun({ id: "si", agentType: "Quiet", status: { state: "silent", since: 6 * MINUTE } }),
      agentRun({ id: "ok", agentType: "Fine" }),
    ]);
    await renderPanel();

    expect(row(/^Stuck/)).toHaveTextContent("Stalled for 6m 00s in Bash: sleep 999");
    expect(row(/^Stuck/)).toHaveAttribute("data-status", "stalled");
    expect(row(/^Stuck/)).toHaveAttribute("data-alert", "true");
    expect(row(/^Quiet/)).toHaveTextContent("No activity for 4m 00s");
    expect(row(/^Quiet/)).toHaveAttribute("data-status", "silent");
    expect(row(/^Quiet/)).toHaveAttribute("data-alert", "true");
    expect(row(/Fine/)).toHaveAttribute("data-alert", "false");
  });

  it("one that waits for the user comes first and shows its request, never a stall warning", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([
      agentRun({ id: "ok", agentType: "Fine" }),
      agentRun({ id: "wa", agentType: "Asking", status: { state: "waiting", since: 9 * MINUTE } }),
    ]);
    vi.mocked(api.readAgentTranscript).mockResolvedValue(transcriptPage([]));
    await renderPanel();

    const rows = within(tree()).getAllByRole("button");
    expect(rows[0]).toHaveTextContent("Asking");
    expect(row(/Asking/)).toHaveTextContent("Waiting for you for 1m 00s");
    expect(row(/Asking/)).toHaveAttribute("data-alert", "false");
    expect(screen.getAllByRole("note").map((note) => note.textContent)).toEqual(["request of wa in s-1"]);

    fireEvent.click(row(/Asking/));
    await settle();

    expect(screen.getByRole("note")).toHaveTextContent("request of wa in s-1");
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("shows how finished subagents ended, with their total time", async () => {
    vi.mocked(api.listSessionAgents).mockResolvedValue([
      agentRun({ id: "d", agentType: "Done one", startedAt: 0, finishedAt: 65_000, status: { state: "done" } }),
      agentRun({ id: "f", agentType: "Broken", status: { state: "failed", reason: "session ended" } }),
    ]);
    await renderPanel();

    expect(row(/^Done one/)).toHaveTextContent("Done");
    expect(row(/^Done one/)).toHaveTextContent("Time: 1m 05s");
    expect(row(/^Broken/)).toHaveTextContent("Failed: session ended");
  });
});

describe("Subagents tab: clearing a subagent (S24)", () => {
  const HINT = /does not stop the subagent.*comes back/;
  const silent = agentRun({ id: "si", description: "Map the API", status: { state: "silent", since: 0 } });
  const runs = [
    agentRun({ id: "ok", description: "Read the docs" }),
    agentRun({ id: "wa", description: "Write the tests", status: { state: "waiting", since: 0 } }),
    agentRun({ id: "st", description: "Run it", status: { state: "stalled", tool: { name: "Bash", summary: "x" }, since: 0 } }),
    silent,
    agentRun({ id: "d", description: "Old review", status: { state: "done" } }),
    agentRun({ id: "f", description: "Broken run", status: { state: "failed", reason: "boom" } }),
  ];
  const clearButtons = () => screen.getAllByRole("button", { name: /^Clear / });

  beforeEach(() => {
    vi.mocked(api.listSessionAgents).mockResolvedValue(runs);
    vi.mocked(api.dismissAgent).mockResolvedValue(undefined);
    vi.mocked(api.readAgentTranscript).mockResolvedValue(transcriptPage([]));
  });

  it("every ended, stalled or silent row has a clear button, never inside the row's own; the others have none", async () => {
    await renderPanel();

    expect(clearButtons().map((button) => button.getAttribute("aria-label"))).toEqual([
      "Clear Run it from the list",
      "Clear Map the API from the list",
      "Clear Old review",
      "Clear Broken run",
    ]);
    expect(document.querySelector("button button")).toBeNull();
  });

  it("a stalled or silent one's is always in sight and says it does not stop it; a finished one's shows on hover or focus", async () => {
    await renderPanel();

    const [stalled, quiet, done] = clearButtons();
    for (const button of [stalled, quiet]) {
      expect(button).toHaveAccessibleDescription(HINT);
      expect(button?.className).not.toMatch(/opacity-0/);
    }
    expect(done?.className).toMatch(/opacity-0.*focus-visible:opacity-100/);
  });

  it("clears the row without selecting it", async () => {
    await renderPanel();

    fireEvent.click(screen.getByRole("button", { name: "Clear Map the API from the list" }));
    await settle();

    expect(api.dismissAgent).toHaveBeenCalledWith("s-1", "si");
    expect(screen.queryByRole("button", { name: /Map the API/ })).not.toBeInTheDocument();
    expect(tree()).toBeInTheDocument();
  });

  it("the live view of one has it too, and goes back to the list when used", async () => {
    await renderPanel();
    fireEvent.click(row(/^general-purpose.*Map the API/));
    await settle();

    const clear = screen.getByRole("button", { name: "Clear Map the API from the list" });
    // In words: an × alone would read as closing the view.
    expect(clear).toHaveTextContent("Clear");
    fireEvent.click(clear);
    await settle();

    expect(api.dismissAgent).toHaveBeenCalledWith("s-1", "si");
    expect(screen.queryByRole("list", { name: /^Timeline of/ })).not.toBeInTheDocument();
    expect(tree()).toBeInTheDocument();
  });

  it("the live view of one at work has none, until it goes silent", async () => {
    await renderPanel();
    fireEvent.click(row(/Read the docs/));
    await settle();
    expect(screen.queryByRole("button", { name: /^Clear / })).not.toBeInTheDocument();

    changed({ change: "stalled", sessionId: "s-1", run: agentRun({ id: "ok", description: "Read the docs", status: { state: "silent", since: 0 } }) });

    expect(clearButtons()).toHaveLength(1);
  });
});

describe("Subagents tab: the selected subagent's live view", () => {
  const explore = agentRun({ id: "a", agentType: "Explore", description: "Find the listener" });

  async function openView() {
    vi.mocked(api.listSessionAgents).mockResolvedValue([explore]);
    await renderPanel();
    fireEvent.click(row(/Explore/));
    await settle();
    return screen.getByRole("list", { name: "Timeline of Find the listener" });
  }

  beforeEach(() => {
    vi.mocked(api.readAgentTranscript).mockResolvedValue(
      transcriptPage([
        { kind: "userText", line: 10, text: "Find where hooks are read" },
        { kind: "toolUse", line: 11, toolUseId: "t1", name: "Grep", summary: "HookListener in crates" },
      ]),
    );
  });

  it("opens the selected subagent's timeline, live from where its last page ends", async () => {
    const timeline = await openView();

    expect(api.readAgentTranscript).toHaveBeenCalledWith("s-1", "a");
    expect(api.watchAgentTranscript).toHaveBeenCalledWith("s-1", "a", 12, expect.any(Function));
    expect(within(timeline).getAllByRole("listitem").map((e) => e.getAttribute("data-kind"))).toEqual(["prompt", "tool"]);

    act(() => {
      pushPage?.(transcriptPage([{ kind: "assistantText", line: 12, text: "Found it." }]));
    });
    expect(timeline).toHaveTextContent("Found it.");
  });

  it("goes back to the tree, and stops watching", async () => {
    await openView();

    fireEvent.click(screen.getByRole("button", { name: "Back to subagents" }));
    await settle();

    expect(api.unwatchAgentTranscript).toHaveBeenCalledWith("s-1", "a");
    expect(row(/Explore/)).toBeInTheDocument();
  });

  it("closes when the active session changes", async () => {
    await openView();

    act(() => {
      useSessionsStore.setState({ activeId: "s-2" });
    });
    await settle();

    expect(api.unwatchAgentTranscript).toHaveBeenCalledWith("s-1", "a");
    expect(screen.queryByRole("list", { name: /^Timeline of/ })).not.toBeInTheDocument();
  });
});

describe("Subagents tab: file links in a subagent's messages", () => {
  async function openMessage(run: AgentRun) {
    vi.mocked(api.listSessionAgents).mockResolvedValue([run]);
    vi.mocked(api.readAgentTranscript).mockResolvedValue(
      transcriptPage([{ kind: "assistantText", line: 1, text: "See [the readme](README.md) and [passwd](/etc/passwd)." }]),
    );
    await renderPanel();
    fireEvent.click(row(/Explore/));
    await settle();
    return screen.getByRole("list", { name: /^Timeline of/ });
  }

  it("opens a file under the subagent's worktree", async () => {
    const timeline = await openMessage(agentRun({ id: "a", agentType: "Explore", activeWorktree: "/work/alpha" }));

    fireEvent.click(within(timeline).getByRole("link", { name: "the readme" }));

    expect(openFile).toHaveBeenCalledWith("/work/alpha", "/work/alpha/README.md", { focus: true });
  });

  it("opens nothing when the session's folder is unknown (never resolves against /)", async () => {
    // The active session is not (yet) in the sessions store and the subagent names no worktree.
    const timeline = await openMessage(agentRun({ id: "a", agentType: "Explore" }));

    fireEvent.click(within(timeline).getByRole("link", { name: "the readme" }));
    fireEvent.click(within(timeline).getByRole("link", { name: "passwd" }));

    expect(openFile).not.toHaveBeenCalled();
  });
});
