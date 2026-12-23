import { act, render, screen, within } from "@testing-library/react";
import { StrictMode, type ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { useAgentsStore } from "@/features/agents";
import { agentRun } from "@/features/agents/testing";
import { useProjectsStore, useWorktreesStore, type ProjectWorktree, type WorkContext } from "@/features/projects";
import { alpha } from "@/features/projects/testing";
import { useSessionsStore } from "@/features/sessions";
import { session } from "@/features/sessions/testing";
import { i18n } from "@/shared/i18n";
import { RIGHT_PANEL_TABS } from "./rightPanelTabs";

/** Each panel shows the work context it is given, and its header slot. */
function contextText(name: string, context: WorkContext | null): string {
  return context === null ? `${name}: none` : `${name}: ${context.sessionId ?? "-"} ${context.agentId ?? "-"} ${context.cwd}`;
}
vi.mock("@/features/changes", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/changes")>()),
  ChangesPanel: ({ context, contextSelector }: { context: WorkContext | null; contextSelector?: ReactNode }) => (
    <section aria-label="Changes">
      <p>{contextText("changes", context)}</p>
      {contextSelector}
    </section>
  ),
}));
vi.mock("@/features/agents", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/agents")>()),
  SubagentsPanel: ({ context }: { context: WorkContext | null }) => <p>{contextText("subagents", context)}</p>,
}));
vi.mock("@/features/workflows", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/workflows")>()),
  ArtifactsPanel: ({ context, contextSelector }: { context: WorkContext | null; contextSelector?: ReactNode }) => (
    <section aria-label="Artifacts">
      <p>{contextText("artifacts", context)}</p>
      {contextSelector}
    </section>
  ),
}));
vi.mock("@/features/documents", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/documents")>()),
  DocumentsPanel: ({ session: shown }: { session: { id: string; root: string } | null }) => (
    <p>{shown === null ? "documents: none" : `documents: ${shown.id} ${shown.root}`}</p>
  ),
}));
vi.mock("@/features/pulls", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/pulls")>()),
  PullRequestsPanel: ({ context }: { context: WorkContext | null }) => <p>{contextText("pulls", context)}</p>,
}));
vi.mock("@/features/catalog", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/catalog")>()),
  SkillsPanel: ({ context }: { context: WorkContext | null }) => <p>{contextText("skills", context)}</p>,
}));

const ROOT = alpha.root;
const FEAT = `${ROOT}/.worktrees/feat`;
const FIX = `${ROOT}/.worktrees/fix`;
const worktree = (path: string, branch: string, isMain = false): ProjectWorktree => ({
  path,
  branch,
  head: null,
  isMain,
  locked: false,
  prunable: false,
});

function renderTabs() {
  render(
    <StrictMode>
      {RIGHT_PANEL_TABS.map((tab) => (
        <div key={tab.id}>{tab.content}</div>
      ))}
    </StrictMode>,
  );
}

const shown = (name: string) => screen.getByText(new RegExp(`^${name}: `)).textContent;

beforeEach(() => {
  useProjectsStore.setState({ projects: [alpha], activeProjectId: alpha.id });
  useWorktreesStore.setState({ byProject: { [alpha.id]: [worktree(ROOT, "main", true), worktree(FEAT, "feat"), worktree(FIX, "fix")] } });
  useSessionsStore.getState().upsert(session("a", { projectId: alpha.id, cwd: ROOT }));
  useSessionsStore.getState().upsert(session("b", { projectId: alpha.id, cwd: FEAT, tabOrder: 1 }));
  useSessionsStore.getState().activate("a");
});

describe("right panel tabs: Changes, PRs, Subagents, Artifacts, Documents and Skills follow the work context passed to them", () => {
  it("are Changes, PRs, Subagents, Artifacts, Documents and Skills, each with a name in both languages", () => {
    expect(RIGHT_PANEL_TABS.map((tab) => i18n.t(tab.labelKey))).toEqual(["Changes", "PRs", "Subagents", "Artifacts", "Documents", "Skills"]);
    for (const tab of RIGHT_PANEL_TABS) expect(i18n.exists(tab.labelKey, { lng: "es", fallbackLng: [] })).toBe(true);
  });

  it("give each panel the active session's context, and the next one's when sessions switch", () => {
    renderTabs();
    for (const name of ["changes", "pulls", "subagents", "artifacts", "skills"]) expect(shown(name)).toBe(`${name}: a - ${ROOT}`);

    act(() => {
      useSessionsStore.getState().activate("b");
    });

    for (const name of ["changes", "pulls", "subagents", "artifacts", "skills"]) expect(shown(name)).toBe(`${name}: b - ${FEAT}`);
  });

  it("move every panel to a selected subagent's worktree", () => {
    renderTabs();

    act(() => {
      useAgentsStore.setState({ runs: { a: [agentRun({ id: "x", sessionId: "a", activeWorktree: FIX })] } });
      useAgentsStore.getState().select("a", "x");
    });

    for (const name of ["changes", "pulls", "subagents", "artifacts", "skills"]) expect(shown(name)).toBe(`${name}: a x ${FIX}`);
  });

  it("keep Documents on the active session and its own folder, whatever subagent is selected", () => {
    renderTabs();
    expect(shown("documents")).toBe(`documents: a ${ROOT}`);
    act(() => {
      useAgentsStore.setState({ runs: { a: [agentRun({ id: "x", sessionId: "a", activeWorktree: FIX })] } });
      useAgentsStore.getState().select("a", "x");
    });
    expect(shown("documents")).toBe(`documents: a ${ROOT}`);

    act(() => {
      useSessionsStore.getState().activate("b");
    });
    expect(shown("documents")).toBe(`documents: b ${FEAT}`);
  });

  it("put the context selector in the Changes and Artifacts headers", () => {
    renderTabs();

    for (const name of ["Changes", "Artifacts"]) {
      expect(within(screen.getByRole("region", { name })).getByRole("combobox", { name: "Context: Auto (main)" })).toBeInTheDocument();
    }
  });

  it("give no context with no project open", () => {
    useSessionsStore.setState({ sessions: [], activeId: null });
    useProjectsStore.setState({ projects: [], activeProjectId: null });
    renderTabs();

    for (const name of ["changes", "pulls", "subagents", "artifacts", "documents", "skills"]) expect(shown(name)).toBe(`${name}: none`);
  });
});
