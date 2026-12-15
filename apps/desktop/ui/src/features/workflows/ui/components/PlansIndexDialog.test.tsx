import { act, fireEvent, render as renderRaw, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode, type ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PlanView_Serialize } from "@/bindings";
import { useEditorStore, type filesApi as FilesApi } from "@/features/files/testing";
import { provideWorkContext, useProjectsStore, useWorktreesStore } from "@/features/projects";
import { workContext } from "@/features/projects/testing";
import { useSessionLocationStore, useSessionsStore, type SessionView } from "@/features/sessions";
import { attachShortcutDispatcher, resetShortcutHandlers } from "@/shared/shortcuts";
import * as api from "@/features/workflows/adapters/workflowsApi";
import {
  installFakeBackend,
  PLAN_PATH,
  ROOT,
  sddBackend,
  type FakeWorkflowsBackend,
} from "@/features/workflows/adapters/workflowsApi.fake";
import { MAX_PLAN_DOCUMENTS } from "../stores/plansIndexStore";
import { PlansIndexDialog } from "./PlansIndexDialog";
import { settle } from "@/shared/testing/settle";
import { useToastsStore } from "@/shared/state/toasts";

vi.mock("@/features/workflows/adapters/workflowsApi", async (importOriginal) => {
  const fake = await import("@/features/workflows/adapters/workflowsApi.fake");
  return fake.mockWorkflowsApi(importOriginal);
});

// Opened documents stay loading: the test only looks at what the pane grid is asked to show.
vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof FilesApi>();
  return {
    ...actual,
    readFile: vi.fn(() => new Promise<never>(() => undefined)),
  };
});

function render(ui: ReactNode) {
  return renderRaw(<StrictMode>{ui}</StrictMode>);
}

const WORKTREE = `${ROOT}/.claude/worktrees/m7-workflows`;

function session(id: string, overrides: Partial<SessionView> = {}): SessionView {
  return {
    id,
    projectId: "p-alpha",
    provider: "claude",
    name: id,
    cwd: ROOT,
    providerSessionId: null,
    status: { state: "running" },
    tabOrder: 0,
    terminalId: `t-${id}`,
    launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
    dangerous: false,
    ...overrides,
  };
}

const ownedPlan: PlanView_Serialize = {
  artifactId: "plan",
  label: "Plan",
  path: PLAN_PATH,
  worktreePath: WORKTREE,
  branch: "m7-workflows",
  isMainWorktree: false,
  owned: true,
  ticket: "m7-workflows",
  progress: { done: 1, total: 2, blocked: 0, current: "T2 Build the panel" },
};

const inheritedPlan: PlanView_Serialize = {
  artifactId: "plan",
  label: "Plan",
  path: ".CHANGELOG/m1-sessions/PLAN.md",
  worktreePath: ROOT,
  branch: "main",
  isMainWorktree: true,
  owned: false,
  ticket: "m1-sessions",
  progress: { done: 5, total: 5, blocked: 0, current: null },
};

let backend: FakeWorkflowsBackend;
let detach: (() => void) | undefined;

const ctrlShiftL = () =>
  new KeyboardEvent("keydown", { key: "L", ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true });

function pressCtrlShiftL(target: EventTarget = window) {
  act(() => {
    target.dispatchEvent(ctrlShiftL());
  });
}

beforeEach(() => {
  resetShortcutHandlers();
  backend = sddBackend();
  backend.plans = [ownedPlan, inheritedPlan];
  installFakeBackend(api, backend);
  useProjectsStore.setState({
    loaded: true,
    projects: [{ id: "p-alpha", name: "alpha", root: ROOT, worktreeMode: "off", worktreeNameTemplate: "{session}", trusted: true }],
    activeProjectId: "p-alpha",
  });
  // The work context as the workbench provides it: here always the active project's root.
  const current = () => {
    const { projects, activeProjectId } = useProjectsStore.getState();
    const project = projects.find((p) => p.id === activeProjectId);
    return project ? workContext({ projectId: project.id, cwd: project.root }) : null;
  };
  provideWorkContext({ current, use: current });
  detach = attachShortcutDispatcher();
});

afterEach(() => {
  detach?.();
  provideWorkContext(null);
});

describe("plans index", () => {
  it("opens with Ctrl+Shift+L and lists every plan across worktrees with its progress", async () => {
    render(<PlansIndexDialog />);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();

    pressCtrlShiftL();

    const dialog = await screen.findByRole("dialog", { name: "Plans index" });
    const list = await within(dialog).findByRole("list", { name: "Plans" });
    const [first, second] = within(list).getAllByRole("listitem");
    if (!first || !second) throw new Error("expected two plans");
    expect(api.listPlans).toHaveBeenCalledWith(ROOT);

    expect(first).toHaveTextContent("m7-workflows");
    expect(within(first).getByText("1/2")).toBeInTheDocument();
    expect(within(first).getByRole("progressbar")).toHaveAttribute("aria-valuenow", "1");
    expect(first).toHaveTextContent("Now: T2 Build the panel");
    expect(first).toHaveTextContent(PLAN_PATH);

    expect(second).toHaveTextContent("m1-sessions");
    expect(within(second).getByText("5/5")).toBeInTheDocument();
    expect(second).toHaveTextContent("Main checkout");
    expect(second).toHaveTextContent("Copy from another branch");
  });

  it("opens from a focused terminal and gives the focus back when it closes with Esc", async () => {
    render(
      <>
        <textarea aria-label="terminal input" />
        <PlansIndexDialog />
      </>,
    );
    const terminal = screen.getByLabelText("terminal input");
    terminal.focus();

    pressCtrlShiftL(terminal);
    await screen.findByRole("dialog", { name: "Plans index" });
    await userEvent.keyboard("{Escape}");

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(terminal).toHaveFocus();
  });

  it("toggles closed with Ctrl+Shift+L", async () => {
    render(<PlansIndexDialog />);
    pressCtrlShiftL();
    await screen.findByRole("dialog");

    pressCtrlShiftL();

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("shows its shortcut next to the title", async () => {
    render(<PlansIndexDialog />);
    pressCtrlShiftL();

    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByLabelText("Ctrl+Shift+L")).toBeInTheDocument();
  });

  it("says when there are no plans, no project, or the index failed", async () => {
    backend.plans = [];
    render(<PlansIndexDialog />);
    pressCtrlShiftL();
    expect(await screen.findByText("No plans found.")).toBeInTheDocument();
    pressCtrlShiftL();

    backend.plans = { kind: "invalidProfile", message: "bad regex" };
    pressCtrlShiftL();
    expect(await screen.findByRole("alert")).toHaveTextContent("bad regex");
    pressCtrlShiftL();

    act(() => {
      useProjectsStore.setState({ projects: [], activeProjectId: null });
    });
    pressCtrlShiftL();
    expect(await screen.findByText("Open a project to see its plans.")).toBeInTheDocument();
  });
});

describe("a plans index with too much", () => {
  const CUT = "This repository and its worktrees have more plans than can be listed. Some are missing here.";
  const many = (count: number) =>
    Array.from({ length: count }, (_, n) => ({ ...inheritedPlan, path: `.CHANGELOG/t-${String(n)}/PLAN.md`, ticket: `t-${String(n)}` }));

  async function openIndex() {
    render(<PlansIndexDialog />);
    pressCtrlShiftL();
    return within(await screen.findByRole("dialog", { name: "Plans index" }));
  }

  it("shows an ordinary index whole, with no note", async () => {
    backend.plans = many(300);
    const dialog = await openIndex();

    expect(within(await dialog.findByRole("list", { name: "Plans" })).getAllByRole("listitem")).toHaveLength(300);
    expect(dialog.queryByRole("note")).not.toBeInTheDocument();
    expect(dialog.queryByRole("button", { name: /Show more/ })).not.toBeInTheDocument();
  });

  it("says when plans are missing", async () => {
    backend.plansCut = true;
    const dialog = await openIndex();

    expect(await dialog.findByRole("note")).toHaveTextContent(CUT);
    expect(dialog.getByRole("list", { name: "Plans" })).toBeInTheDocument();
  });

  it("does not say there are no plans when it was cut before finding any", async () => {
    backend.plans = [];
    backend.plansCut = true;
    const dialog = await openIndex();

    expect(await dialog.findByText(CUT)).toBeInTheDocument();
    expect(dialog.getByText("Nothing found in what was read.")).toBeInTheDocument();
    expect(dialog.queryByText("No plans found.")).not.toBeInTheDocument();
  });

  it("shows the first part of a long index, and more on request", async () => {
    backend.plans = many(1200);
    const dialog = await openIndex();
    const plans = () => dialog.getAllByRole("button", { name: /open its documents$/ });
    await dialog.findByRole("list", { name: "Plans" });
    expect(plans()).toHaveLength(500);

    fireEvent.click(dialog.getByRole("button", { name: "Show more plans (700 left)" }));
    expect(plans()).toHaveLength(1000);
  });

  it("opens the first documents of a plan with very many, and says so", async () => {
    const folder = ".CHANGELOG/m7-workflows";
    backend.artifacts = [
      {
        id: "other",
        label: "Other",
        kind: "doc",
        missingVariable: null,
        files: Array.from({ length: 3000 }, (_, n) => ({ path: `${folder}/${String(n)}.md`, exists: true, progress: null })),
      },
    ];
    const dialog = await openIndex();

    await userEvent.click(await dialog.findByRole("button", { name: "m7-workflows: open its documents" }));

    await waitFor(() => {
      expect(useEditorStore.getState().activePath).toBe(`${WORKTREE}/${PLAN_PATH}`);
    });
    expect(useEditorStore.getState().files).toHaveLength(MAX_PLAN_DOCUMENTS);
    expect(useToastsStore.getState().toasts.map((toast) => toast.message)).toEqual([
      "There are too many documents to open at once. Some of m7-workflows may be missing.",
    ]);
  });
});

describe("selecting a plan", () => {
  async function openIndex() {
    pressCtrlShiftL();
    const dialog = await screen.findByRole("dialog", { name: "Plans index" });
    await within(dialog).findByRole("list", { name: "Plans" });
    return dialog;
  }

  function withSessions(sessions: SessionView[], activeId: string | null) {
    useSessionsStore.setState({ sessions, activeId, loaded: true });
  }

  it("jumps to the session working in the plan's worktree on click and closes the index", async () => {
    withSessions(
      [session("main", { tabOrder: 0 }), session("api", { name: "API", tabOrder: 1, activeWorktree: WORKTREE })],
      "main",
    );
    render(<PlansIndexDialog />);
    const dialog = await openIndex();
    const before = useSessionsStore.getState().focusRequest;

    await userEvent.click(within(dialog).getByRole("button", { name: "m7-workflows: go to session API" }));

    expect(useSessionsStore.getState().activeId).toBe("api");
    expect(useSessionsStore.getState().focusRequest).toBeGreaterThan(before);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(api.listArtifacts).not.toHaveBeenCalled();
    expect(useEditorStore.getState().files).toEqual([]);
  });

  it("jumps with Enter on a focused row, following where the session works now", async () => {
    withSessions([session("main"), session("api", { name: "API", tabOrder: 1 })], "main");
    useSessionLocationStore.setState({
      locations: { api: { cwd: `${WORKTREE}/crates`, branch: "m7-workflows", source: { kind: "agent", tool: null }, since: null } },
    });
    render(<PlansIndexDialog />);
    const dialog = await openIndex();

    within(dialog).getByRole("button", { name: "m7-workflows: go to session API" }).focus();
    await userEvent.keyboard("{Enter}");

    expect(useSessionsStore.getState().activeId).toBe("api");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("prefers the active session when several work in the plan's worktree", async () => {
    withSessions(
      [
        session("first", { name: "First", activeWorktree: WORKTREE }),
        session("second", { name: "Second", tabOrder: 1, activeWorktree: WORKTREE }),
      ],
      "second",
    );
    render(<PlansIndexDialog />);
    const dialog = await openIndex();

    expect(within(dialog).getByRole("button", { name: "m7-workflows: go to session Second" })).toBeInTheDocument();
  });

  it("opens the plan's documents as panes, the plan active, when no live session works on it", async () => {
    withSessions(
      [
        session("main", { name: "Main" }),
        session("ended", { name: "Ended", tabOrder: 1, activeWorktree: WORKTREE, status: { state: "exited", code: 0 } }),
      ],
      "main",
    );
    // The main checkout contains the linked worktree's folder; a session there is not in it.
    useWorktreesStore.setState({
      byProject: {
        "p-alpha": [
          { path: ROOT, branch: "main", head: null, isMain: true, locked: false, prunable: false },
          { path: WORKTREE, branch: "m7-workflows", head: null, isMain: false, locked: false, prunable: false },
        ],
      },
    });
    render(<PlansIndexDialog />);
    const dialog = await openIndex();

    await userEvent.click(within(dialog).getByRole("button", { name: "m7-workflows: open its documents" }));

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(useSessionsStore.getState().activeId).toBe("main");
    expect(api.listArtifacts).toHaveBeenCalledWith(
      expect.objectContaining({ root: WORKTREE, branch: "m7-workflows", ticket: "m7-workflows" }),
    );
    await waitFor(() => {
      expect(useEditorStore.getState().files.map((f) => f.path)).toEqual([
        `${WORKTREE}/.CHANGELOG/m7-workflows/feature.md`,
        `${WORKTREE}/.CHANGELOG/m7-workflows/notes.md`,
        `${WORKTREE}/${PLAN_PATH}`,
      ]);
    });
    const editor = useEditorStore.getState();
    expect(editor.activePath).toBe(`${WORKTREE}/${PLAN_PATH}`);
    expect(editor.pendingFocus).toBe(`${WORKTREE}/${PLAN_PATH}`);
    expect(editor.files.every((f) => f.root === WORKTREE)).toBe(true);
  });

  it("opens an inherited plan's documents even with a session in its worktree", async () => {
    withSessions([session("main", { name: "Main" })], "main");
    render(<PlansIndexDialog />);
    const dialog = await openIndex();

    await userEvent.click(within(dialog).getByRole("button", { name: "m1-sessions: open its documents" }));

    expect(useSessionsStore.getState().activeId).toBe("main");
    await waitFor(() => {
      expect(useEditorStore.getState().activePath).toBe(`${ROOT}/.CHANGELOG/m1-sessions/PLAN.md`);
    });
  });

  it("still opens the plan itself when its documents cannot be listed", async () => {
    backend.workflow = { kind: "io", message: "disk" };
    render(<PlansIndexDialog />);
    const dialog = await openIndex();

    await userEvent.click(within(dialog).getByRole("button", { name: "m7-workflows: open its documents" }));

    await waitFor(() => {
      expect(useEditorStore.getState().files.map((f) => f.path)).toEqual([`${WORKTREE}/${PLAN_PATH}`]);
    });
  });

  it("does not give the focus back to where it was when a plan is selected", async () => {
    withSessions([session("api", { name: "API", activeWorktree: WORKTREE })], null);
    render(
      <>
        <textarea aria-label="terminal input" />
        <PlansIndexDialog />
      </>,
    );
    const terminal = screen.getByLabelText("terminal input");
    terminal.focus();
    pressCtrlShiftL(terminal);
    const dialog = await screen.findByRole("dialog", { name: "Plans index" });

    await userEvent.click(await within(dialog).findByRole("button", { name: "m7-workflows: go to session API" }));
    await settle();

    expect(terminal).not.toHaveFocus();
  });
});
