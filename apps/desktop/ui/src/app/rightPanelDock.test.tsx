import { act, render, screen } from "@testing-library/react";
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { agentRun } from "@/features/agents/testing";
import { useAgentsStore } from "@/features/agents";
import { changeSet } from "@/features/changes/testing";
import { useProjectsStore } from "@/features/projects";
import { useSessionsStore } from "@/features/sessions";
import { RightPanel, useRightPanelStore, type RightPanelTab } from "@/features/layout";
import { installFakeBackend, sddBackend } from "@/features/workflows/testing";
import { settle } from "@/shared/testing/settle";
import { RIGHT_PANEL_TABS } from "@/features/workbench";

vi.mock("@/bindings", async () =>
  (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
);
vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof changesApi>();
  return {
    ...actual,
    listChanges: vi.fn(),
    listWorktreeChanges: vi.fn(),
    readFileAtRevision: vi.fn(),
    onChangesUpdated: vi.fn(),
  };
});
vi.mock("@/features/workflows/adapters/workflowsApi", async (importOriginal) => {
  const fake = await import("@/features/workflows/adapters/workflowsApi.fake");
  return fake.mockWorkflowsApi(importOriginal);
});

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
const workflowsApi = await vi.importMock<typeof import("@/features/workflows/adapters/workflowsApi")>("@/features/workflows/adapters/workflowsApi");

const ROOT = "/work/alpha";
/** The workbench's four tabs, two of them filled (Changes and Artifacts, as the workbench passes them the context). */
const TABS: readonly RightPanelTab[] = RIGHT_PANEL_TABS.map((tab) => {
  if (tab.id === "changes" || tab.id === "artifacts") return tab;
  return { id: tab.id, labelKey: tab.labelKey, icon: tab.icon };
});
/** `changes-updated` listeners registered and not stopped. */
let listening = 0;
const WORKTREE = "/work/alpha-wt/fix-login";

beforeEach(() => {
  localStorage.clear();
  installFakeBackend(workflowsApi, sddBackend());
  listening = 0;
  vi.mocked(changesApi.onChangesUpdated).mockImplementation(() => {
    listening += 1;
    return Promise.resolve(() => {
      listening -= 1;
    });
  });
  vi.mocked(changesApi.listChanges).mockImplementation((directory) => Promise.resolve(changeSet({ root: directory })));
  useProjectsStore.setState({
    loaded: true,
    projects: [{ id: "p-alpha", name: "alpha", root: ROOT, worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true }],
    activeProjectId: "p-alpha",
  });
  useSessionsStore.setState({
    loaded: true,
    sessions: [{ id: "s-1", projectId: "p-alpha", name: "api", cwd: ROOT, provider: "claude", status: { state: "idle" } }] as never,
    activeId: "s-1",
  });
  useAgentsStore.setState({
    runs: { "s-1": [agentRun({ id: "a-1", sessionId: "s-1", activeWorktree: WORKTREE })] },
    loadStates: { "s-1": "ready" } as never,
  });
});

describe("right panel dock: every group follows the same context", () => {
  it("updates Changes (top group) and Artifacts (bottom group) together when a subagent is selected, fetching once each", async () => {
    render(
      <StrictMode>
        <RightPanel layoutKey={ROOT} tabs={TABS} />
      </StrictMode>,
    );
    const top = useRightPanelStore.getState().layout.groups[0]?.id ?? "";
    act(() => {
      useRightPanelStore.getState().move("artifacts", { kind: "split", groupId: top, where: "below" });
    });
    await settle();
    expect(screen.getAllByRole("tablist")).toHaveLength(2);
    expect(screen.getByRole("region", { name: "Workflow artifacts" })).toBeInTheDocument();
    expect(changesApi.listChanges).toHaveBeenLastCalledWith(ROOT);

    vi.mocked(changesApi.listChanges).mockClear();
    vi.mocked(workflowsApi.resolveWorkflow).mockClear();
    act(() => {
      useAgentsStore.getState().select("s-1", "a-1");
    });
    await settle();

    // One read each, for the subagent's worktree, though both panels show at once.
    expect(vi.mocked(changesApi.listChanges).mock.calls).toEqual([[WORKTREE]]);
    expect(vi.mocked(workflowsApi.resolveWorkflow).mock.calls.map(([query]) => query.root)).toEqual([WORKTREE]);
    expect(listening).toBe(1);
  });
});
