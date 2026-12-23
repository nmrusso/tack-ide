import { resetAppBackend } from "@/app/testing/appBackend";
import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { agentRun, emitAgentsChanged } from "@/features/agents/testing";
import { catalogBackend, installFakeCatalog } from "@/features/catalog/testing";
import type { ProjectView } from "@/bindings";
import { changeSet, fakeDiffEditors, fileChange } from "@/features/changes/testing";
import { directoryEntry, resetEditorViews, textFile, useEditorStore } from "@/features/files/testing";
import { openFile } from "@/features/files";
import { pendingRequest } from "@/features/inbox/testing";
import * as language from "@/features/language";
import { useLanguageNoticeStore } from "@/features/language";
import type { ProjectWorktree } from "@/features/projects";
import { alpha, beta, emitWorktreesChanged, seedOpenProjects } from "@/features/projects/testing";
import { pullRequest, pullStatus } from "@/features/pulls/testing";
import { fakePreviewHost, fakeRunsEvents, runConfiguration, runView } from "@/features/runs/testing";
import { useSessionLocationStore, useSessionsStore, type SessionView } from "@/features/sessions";
import { paneContents, resetPaneGrids } from "@/features/workbench/testing";
import { emitFocusSession as focusSession } from "@/features/session-status/testing";
import {
  CLAUDE,
  CODEX_MISSING,
  emitSessionChange as emitSession,
  seedOpenSessions,
  session as aSession,
  type LocationSource,
} from "@/features/sessions/testing";
import { formatClockTime } from "@/shared/lib/relativeTime";
import { resetShortcutHandlers } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { renderApp as renderRoot } from "@/shared/testing/renderApp";
import { flushPromises, press, settle } from "@/shared/testing/settle";
import { fakeXterms, resetTerminalPool, type FakeXterm } from "@/features/terminals/testing";
import { installFakeBackend, PLAN_TASKS, progressOf, sddBackend } from "@/features/workflows/testing";
import { App } from "./App";

/**
 * The merged modules wired together (integration plan, W1): every panel follows the active session,
 * the sidebar shows live status, restored sessions come back in panes, and editors, Markdown and
 * diffs are panes of the grid. StrictMode, as main.tsx renders the app.
 */

// No language server: editors get no language extensions; the file opener App hands over is kept.
vi.mock("@/features/language", async (importOriginal) => {
  const none: never[] = [];
  return {
    ...(await importOriginal<typeof import("@/features/language")>()),
    useLanguageExtensions: vi.fn(() => none),
    setLanguageFileOpener: vi.fn(),
  };
});
vi.mock("@/features/changes/adapters/diffEditorFactory", async () => (await import("@/features/changes/adapters/diffEditorFactory.fake")).mockDiffEditorFactory());
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const catalogApi = await vi.importMock<typeof import("@/features/catalog/adapters/catalogApi")>("@/features/catalog/adapters/catalogApi");
const agentsApi = await vi.importMock<typeof import("@/features/agents/adapters/agentsApi")>("@/features/agents/adapters/agentsApi");
const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
const filesApi = await vi.importMock<typeof import("@/features/files/adapters/filesApi")>("@/features/files/adapters/filesApi");
const inboxApi = await vi.importMock<typeof import("@/features/inbox/adapters/inboxApi")>("@/features/inbox/adapters/inboxApi");
const projectsApi = await vi.importMock<typeof import("@/features/projects/adapters/projectsApi")>("@/features/projects/adapters/projectsApi");
const pullsApi = await vi.importMock<typeof import("@/features/pulls/adapters/pullsApi")>("@/features/pulls/adapters/pullsApi");
const providersApi = await vi.importMock<typeof import("@/features/providers/adapters/providersApi")>("@/features/providers/adapters/providersApi");
const runsApi = await vi.importMock<typeof import("@/features/runs/adapters/runsApi")>("@/features/runs/adapters/runsApi");
const restoreApi = await vi.importMock<typeof import("@/features/sessions/adapters/restoreApi")>("@/features/sessions/adapters/restoreApi");
const sessionsApi = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");
const sessionSetsApi = await vi.importMock<typeof import("@/features/session-sets/adapters/sessionSetsApi")>("@/features/session-sets/adapters/sessionSetsApi");
const statusApi = await vi.importMock<typeof import("@/features/session-status/adapters/sessionStatusApi")>(
  "@/features/session-status/adapters/sessionStatusApi",
);
const settingsApi = await vi.importMock<typeof import("@/features/settings/adapters/settingsApi")>("@/features/settings/adapters/settingsApi");
const terminalsApi = await vi.importMock<typeof import("@/features/terminals/adapters/terminalsApi")>("@/features/terminals/adapters/terminalsApi");
const workflowsApi = await vi.importMock<typeof import("@/features/workflows/adapters/workflowsApi")>("@/features/workflows/adapters/workflowsApi");
const worktreesApi = await vi.importMock<typeof import("@/features/projects/adapters/worktreesApi")>("@/features/projects/adapters/worktreesApi");

type RunView = ReturnType<typeof runView>;

const WORKTREE = "/work/alpha/.worktrees/feat";

/** A session as the backend reports it, unnamed unless `overrides` names it. */
function session(id: string, overrides: Partial<SessionView> = {}): SessionView {
  return aSession(id, { name: null, ...overrides });
}

/** "api" waits for a permission in alpha; "docs" works in beta. */
const apiSession = session("s-a", { name: "api", status: { state: "waiting", reason: "permission" } });
const docsSession = session("s-b", { name: "docs", projectId: beta.id, cwd: beta.root, tabOrder: 1 });

const entry = directoryEntry;

const text = textFile;

async function renderApp(open: { projects?: ProjectView[]; sessions?: SessionView[] } = {}) {
  seedOpenProjects(open.projects ?? [alpha, beta]);
  seedOpenSessions(open.sessions ?? [apiSession, docsSession]);
  return (await renderRoot(App)).user;
}

const sidebar = () => screen.getByRole("complementary", { name: "Projects and sessions" });
const sideItem = (id: string) => {
  const item = sidebar().querySelector<HTMLElement>(`[data-session-id="${id}"]`);
  if (!item) throw new Error(`no sidebar item for ${id}`);
  return item;
};
const statusBar = () => screen.getByRole("contentinfo", { name: "Status bar" });
const sidePanel = () => within(screen.getByRole("complementary", { name: "Side panel" }));
const main = () => screen.getByRole("main");
/** The panes, in order (also while a dialog hides the rest of the window from assistive tech). */
const regions = () =>
  within(main()).queryAllByRole("region", { hidden: true }).map((pane) => pane.getAttribute("aria-label"));

function xtermOf(sessionId: string): FakeXterm {
  const found = fakeXterms.find((x) => x.parent?.dataset.terminalKey === sessionId);
  if (!found) throw new Error(`no xterm shown for ${sessionId}`);
  return found;
}

async function activate(sessionId: string) {
  act(() => {
    useSessionsStore.getState().activate(sessionId);
  });
  await settle();
}

beforeEach(() => {
  resetAppBackend();
  installFakeResizeObserver();
  fakeXterms.length = 0;
  fakeDiffEditors.length = 0;
  for (const reset of [
    resetPaneGrids,
    resetTerminalPool,
    resetShortcutHandlers,
    resetEditorViews,
  ]) {
    reset();
  }

  vi.mocked(agentsApi.listSessionAgents).mockImplementation((id) =>
    Promise.resolve(id === "s-a" ? [agentRun({ id: "x", description: "Explore the API" })] : []),
  );
  vi.mocked(changesApi.listChanges).mockImplementation((root) =>
    Promise.resolve(changeSet({ root, uncommitted: [fileChange("src/app.ts", "modified")] })),
  );
  vi.mocked(sessionsApi.sessionLocation).mockImplementation((id) =>
    Promise.resolve(id === "s-b" ? { cwd: beta.root, branch: "main", source: { kind: "launched" }, since: null } : { cwd: alpha.root, branch: "m7-workflows", source: { kind: "launched" }, since: null }),
  );
  vi.mocked(filesApi.listDirectory).mockImplementation((_root, path) =>
    Promise.resolve(path.endsWith("/src") ? [entry(`${path}/app.ts`, "file")] : [entry(`${path}/src`, "directory"), entry(`${path}/README.md`, "file")]),
  );
  vi.mocked(filesApi.readFile).mockImplementation((_root, path) =>
    Promise.resolve(text(path.endsWith(".md") ? "# Readme\n\nSee [the app](src/app.ts).\n" : "const app = 1;\n")),
  );
  installFakeBackend(workflowsApi, sddBackend());
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("sidebar session rows (status seeded at startup)", () => {
  it("shows each session's status dot with the reason as tooltip, its active subagents and its plan progress", async () => {
    await renderApp();

    const row = within(sideItem("s-a"));
    const dot = sideItem("s-a").querySelector<HTMLElement>("[data-tone]");
    expect(dot).toHaveAttribute("data-tone", "waiting");
    expect(dot).toHaveAttribute("title", "Waiting for your permission");
    expect(row.getByRole("button", { name: "api" })).toHaveAccessibleDescription("Waiting for your permission");
    expect(row.getByRole("status", { name: "Subagents running: 1" })).toBeInTheDocument();
    const { done, total } = progressOf(PLAN_TASKS);
    expect(row.getByLabelText(`${done} of ${total} tasks done`)).toHaveTextContent(`${done}/${total}`);
  });

  it("follows status changes from the backend (one store: the sessions store)", async () => {
    await renderApp();

    emitSession({ change: "statusChanged", sessionId: "s-b", status: { state: "working" } });

    expect(sideItem("s-b").querySelector("[data-tone]")).toHaveAttribute("data-tone", "working");
  });
});

describe("the active session", () => {
  it("is reported to the backend at startup and whenever the focused pane's session changes", async () => {
    const user = await renderApp();
    expect(statusApi.setActiveSession).toHaveBeenLastCalledWith("s-a");

    await user.click(within(sideItem("s-b")).getByRole("button", { name: "docs" }));
    await settle();

    expect(statusApi.setActiveSession).toHaveBeenLastCalledWith("s-b");
  });

  it("a click on its OS notification shows it in a pane and focuses its terminal", async () => {
    await renderApp();

    focusSession("s-b");
    await settle();

    expect(paneContents(beta.id).map((p) => p.sessionId)).toEqual(["s-b"]);
    expect(xtermOf("s-b").focus).toHaveBeenCalled();
    expect(statusApi.setActiveSession).toHaveBeenLastCalledWith("s-b");
  });

  it("the status bar shows its provider, name, status, branch and folder", async () => {
    await renderApp();

    const bar = within(statusBar());
    expect(bar.getByLabelText("Claude session api")).toBeInTheDocument();
    expect(bar.getByRole("img", { name: "Waiting for your permission" })).toBeInTheDocument();
    expect(bar.getByLabelText("Branch: m7-workflows")).toBeInTheDocument();
    expect(bar.getByLabelText(`Folder: ${alpha.root}`)).toBeInTheDocument();
  });
});

describe("every panel follows the active session's folder", () => {
  it("files, changes, agents, artifacts and the status bar switch with the session", async () => {
    const user = await renderApp();
    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(alpha.root, alpha.root, expect.anything());
    expect(changesApi.listChanges).toHaveBeenLastCalledWith(alpha.root);

    await activate("s-b");

    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(beta.root, beta.root, expect.anything());
    expect(changesApi.listChanges).toHaveBeenLastCalledWith(beta.root);
    expect(within(statusBar()).getByLabelText(`Folder: ${beta.root}`)).toBeInTheDocument();

    await user.click(sidePanel().getByRole("tab", { name: "Artifacts" }));
    await settle();
    expect(workflowsApi.resolveWorkflow).toHaveBeenLastCalledWith({ root: beta.root, branch: "main", sessionName: "docs" });

    await user.click(sidePanel().getByRole("tab", { name: "Subagents" }));
    expect(sidePanel().queryByText(/Explore the API/)).not.toBeInTheDocument();
    await activate("s-a");
    expect(sidePanel().getByRole("button", { name: /Explore the API/ })).toBeInTheDocument();
  });

  it("uses where the session works now (a worktree it moved to), as the backend says", async () => {
    vi.mocked(sessionsApi.sessionLocation).mockResolvedValue({ cwd: WORKTREE, branch: "feat", source: { kind: "agent", tool: "EnterWorktree" }, since: null });
    await renderApp({ projects: [alpha], sessions: [apiSession] });

    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(WORKTREE, WORKTREE, expect.anything());
    expect(changesApi.listChanges).toHaveBeenLastCalledWith(WORKTREE);
    expect(within(statusBar()).getByLabelText("Branch: feat")).toBeInTheDocument();
  });

  it("asks again where a session works when it finishes a turn", async () => {
    await renderApp();
    vi.mocked(sessionsApi.sessionLocation).mockClear();

    emitSession({ change: "statusChanged", sessionId: "s-a", status: { state: "working" } });
    emitSession({ change: "statusChanged", sessionId: "s-a", status: { state: "idle" } });
    await settle();

    expect(sessionsApi.sessionLocation).toHaveBeenCalledWith("s-a");
  });

  it("remembers each session's expanded folders", async () => {
    // jsdom lays nothing out: give the tree's scroll box a height so the virtualizer renders rows.
    const height = vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(600);
    const user = await renderApp();
    const tree = () => within(screen.getByRole("tree", { name: "Files" }));
    await user.click(await tree().findByRole("treeitem", { name: "src" }));
    expect(await tree().findByRole("treeitem", { name: "app.ts" })).toBeInTheDocument();

    await activate("s-b");
    expect(tree().queryByRole("treeitem", { name: "app.ts" })).not.toBeInTheDocument();
    await activate("s-a");

    expect(tree().getByRole("treeitem", { name: "src" })).toHaveAttribute("aria-expanded", "true");
    expect(tree().getByRole("treeitem", { name: "app.ts" })).toBeInTheDocument();
    height.mockRestore();
  });
});

describe("restore", () => {
  it("restored sessions show in a pane with their output, accept input, and the first one is focused", async () => {
    vi.mocked(restoreApi.listRestorableSessions).mockResolvedValue([
      {
        id: "s-r",
        name: "fix login",
        provider: "claude",
        projectId: alpha.id,
        projectName: alpha.name,
        projectRoot: alpha.root,
        projectOpen: true,
        cwd: alpha.root,
        status: { state: "interrupted" },
        lastActiveAt: Date.now(),
        restorable: true,
        notRestorableReason: null,
      },
    ]);
    vi.mocked(restoreApi.restoreSession).mockImplementation((request, onOutput) => {
      onOutput(new TextEncoder().encode("welcome back"), () => undefined);
      return Promise.resolve(session(request.sessionId, { name: "fix login", terminalId: "t-r", tabOrder: 2 }));
    });
    const user = await renderApp({ projects: [alpha], sessions: [apiSession] });

    await user.click(within(screen.getByRole("dialog", { name: "Restore your sessions" })).getByRole("button", { name: "Restore selected" }));
    await settle();

    expect(paneContents(alpha.id).map((p) => p.sessionId)).toEqual(["s-r"]);
    const terminal = xtermOf("s-r");
    expect(terminal.written()).toContain("welcome back");
    expect(terminal.focus).toHaveBeenCalled();
    act(() => {
      terminal.type("y");
    });
    await settle();
    expect(terminalsApi.writeTerminal).toHaveBeenCalledWith("t-r", "y");
  });
});

describe("editors, Markdown and diffs are panes of the grid", () => {
  it("a file opens in a pane beside the terminal (which stays mounted), once per file", async () => {
    await renderApp({ projects: [alpha], sessions: [apiSession] });
    const terminal = xtermOf("s-a");

    await act(() => openFile(alpha.root, `${alpha.root}/src/app.ts`, { focus: true }));
    await settle();
    await act(() => openFile(alpha.root, `${alpha.root}/src/app.ts`, { focus: true }));
    await settle();

    expect(regions()).toEqual(["api", "app.ts"]);
    expect(terminal.dispose).not.toHaveBeenCalled();
    expect(within(main()).getByRole("textbox", { name: "Editor" })).toBeInTheDocument();
    expect(language.useLanguageExtensions).toHaveBeenCalledWith(alpha.root, `${alpha.root}/src/app.ts`);
  });

  it("another file reuses the document pane; the terminal pane is kept", async () => {
    await renderApp({ projects: [alpha], sessions: [apiSession] });

    await act(() => openFile(alpha.root, `${alpha.root}/src/app.ts`));
    await settle();
    await act(() => openFile(alpha.root, `${alpha.root}/README.md`));
    await settle();

    expect(regions()).toEqual(["api", "README.md"]);
    expect(useEditorStore.getState().files.map((f) => f.name)).toEqual(["README.md"]);
  });

  it("an unsaved file shows a dot in its pane header, and closing it asks first", async () => {
    const user = await renderApp({ projects: [alpha], sessions: [apiSession] });
    const path = `${alpha.root}/src/app.ts`;
    await act(() => openFile(alpha.root, path, { focus: true }));
    await settle();

    act(() => {
      useEditorStore.getState().edit(path, "const app = 2;\n");
    });
    expect(within(main()).getByRole("img", { name: "Unsaved changes" })).toBeInTheDocument();

    await user.click(within(main()).getByRole("button", { name: "Close app.ts" }));
    const dialog = await screen.findByRole("alertdialog", { name: "Close “app.ts” without saving?" });
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(regions()).toEqual(["api", "app.ts"]);

    await user.click(within(main()).getByRole("button", { name: "Close app.ts" }));
    await user.click(await screen.findByRole("button", { name: "Close without saving" }));
    await settle();

    expect(regions()).toEqual(["api"]);
    expect(xtermOf("s-a").focus).toHaveBeenCalled();
  });

  it("Ctrl+Shift+X on an unsaved file's pane asks too", async () => {
    await renderApp({ projects: [alpha], sessions: [apiSession] });
    const path = `${alpha.root}/src/app.ts`;
    await act(() => openFile(alpha.root, path, { focus: true }));
    await settle();
    act(() => {
      useEditorStore.getState().edit(path, "changed\n");
    });

    await act(async () => {
      document.body.dispatchEvent(
        new KeyboardEvent("keydown", { key: "X", code: "KeyX", ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true }),
      );
      await Promise.resolve();
    });

    expect(await screen.findByRole("alertdialog")).toBeInTheDocument();
    expect(regions()).toEqual(["api", "app.ts"]);
  });

  it("shows the missing language server notice in the editor pane", async () => {
    await renderApp({ projects: [alpha], sessions: [apiSession] });
    act(() => {
      useLanguageNoticeStore.getState().report(alpha.root, {
        status: "notInstalled",
        languageId: "typescript",
        program: "typescript-language-server",
        installCommand: "npm i -g typescript-language-server",
      });
    });

    await act(() => openFile(alpha.root, `${alpha.root}/src/app.ts`));
    await settle();

    expect(within(main()).getByRole("status", { name: "Missing language server" })).toHaveTextContent(
      "typescript-language-server is not installed",
    );
  });

  it("go to definition opens the other file in a pane and hands its editor to the language client", async () => {
    await renderApp({ projects: [alpha], sessions: [apiSession] });
    const opener = vi.mocked(language.setLanguageFileOpener).mock.calls.map(([fn]) => fn).findLast((fn) => fn !== null);
    if (!opener) throw new Error("no file opener set");

    // The opener resolves once the editor shows, which takes renders: let them happen meanwhile.
    const pending = opener(`${alpha.root}/src/app.ts`);
    await settle();
    await settle();
    const view = await pending;

    expect(regions()).toEqual(["api", "app.ts"]);
    expect(view).not.toBeNull();
    await expect(opener("/elsewhere/lib.d.ts")).resolves.toBeNull();
  });

  it("a diff from the Changes tab opens as a pane; closing it gives the keyboard back to the terminal", async () => {
    const user = await renderApp({ projects: [alpha], sessions: [apiSession] });
    await user.click(sidePanel().getByRole("button", { name: "Show the diff of src/app.ts" }));
    await settle();

    expect(regions()).toEqual(["api", "Diff of src/app.ts"]);
    const focusBefore = xtermOf("s-a").focus.mock.calls.length;

    await user.click(within(main()).getByRole("button", { name: "Close the diff" }));
    await settle();

    expect(regions()).toEqual(["api"]);
    expect(xtermOf("s-a").focus.mock.calls.length).toBeGreaterThan(focusBefore);
  });

  it("Markdown opens rendered in its pane; a relative link opens that file in the same pane", async () => {
    const user = await renderApp({ projects: [alpha], sessions: [apiSession] });
    await act(() => openFile(alpha.root, `${alpha.root}/README.md`, { focus: true }));
    await settle();

    expect(within(main()).getByRole("heading", { name: "Readme" })).toBeInTheDocument();
    await user.click(within(main()).getByRole("link", { name: "the app" }));
    await settle();

    expect(regions()).toEqual(["api", "app.ts"]);
  });
});

describe("one Markdown renderer", () => {
  it("workflow documents render with the Files viewer's renderer", async () => {
    const user = await renderApp({ projects: [alpha], sessions: [apiSession] });
    await user.click(sidePanel().getByRole("tab", { name: "Artifacts" }));
    await settle();

    await user.click(await sidePanel().findByRole("button", { name: /Feature/ }));
    await settle();

    const rendered = sidePanel().getByRole("table");
    expect(rendered.closest(".markdown-body")).not.toBeNull();
  });
});

describe("language picker in the status bar", () => {
  it("switches the interface language and saves it", async () => {
    const user = await renderApp({ projects: [alpha], sessions: [apiSession] });

    await user.click(within(statusBar()).getByRole("combobox", { name: "Interface language" }));
    await user.click(await screen.findByRole("option", { name: "Español" }));
    await settle();

    expect(settingsApi.updateSettings).toHaveBeenCalledWith({ general: { uiLanguage: "es" } });
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Sesiones" })).toBeInTheDocument();
    });
  });
});

describe("sidebar: new sessions from a project, and the menus", () => {
  const projectHeader = (name: string) => within(within(sidebar()).getByRole("listitem", { name })).getByRole("button", { name });
  const menu = () => screen.getByRole("menu");

  beforeEach(() => {
    vi.mocked(providersApi.listProviders).mockResolvedValue([CLAUDE, CODEX_MISSING]);
    vi.mocked(sessionsApi.createSession).mockImplementation((request) =>
      Promise.resolve(
        session("s-new", { projectId: request.projectId, provider: request.provider, cwd: beta.root, terminalId: "t-new", tabOrder: 5 }),
      ),
    );
  });

  it("a project's \"+\" opens the new-session dialog for that project", async () => {
    const user = await renderApp();

    await user.click(within(sidebar()).getByRole("button", { name: "New session in beta" }));

    const dialog = await screen.findByRole("dialog", { name: "New session in beta" });
    expect(within(dialog).queryByRole("combobox", { name: "Project" })).not.toBeInTheDocument();
  });

  it("the project's menu starts a Claude session there at once, its terminal focused", async () => {
    const user = await renderApp();

    fireEvent.contextMenu(projectHeader("beta"));
    await settle();
    expect(within(menu()).getByRole("menuitem", { name: "New Codex session" })).toHaveAttribute("data-disabled");
    await user.click(within(menu()).getByRole("menuitem", { name: "New Claude session" }));
    await settle();

    expect(sessionsApi.createSession).toHaveBeenCalledWith(
      expect.objectContaining({ projectId: beta.id, provider: "claude", name: null }),
      expect.any(Function),
    );
    expect(useSessionsStore.getState().activeId).toBe("s-new");
    expect(xtermOf("s-new").focus).toHaveBeenCalled();
  });

  it("the project's menu opens the dialog for that project, or closes the project", async () => {
    const user = await renderApp();

    fireEvent.contextMenu(projectHeader("beta"));
    await user.click(within(menu()).getByRole("menuitem", { name: "New session…" }));
    const dialog = await screen.findByRole("dialog", { name: "New session in beta" });
    expect(within(dialog).queryByRole("combobox", { name: "Project" })).not.toBeInTheDocument();
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));

    fireEvent.contextMenu(projectHeader("beta"));
    await user.click(within(menu()).getByRole("menuitem", { name: "Close project" }));
    await settle();
    expect(projectsApi.closeProject).toHaveBeenCalledWith(beta.id);
  });

  it("a session's menu renames, restarts and closes it", async () => {
    vi.mocked(sessionsApi.restartSession).mockImplementation((request) =>
      Promise.resolve(session(request.sessionId, { name: "docs", projectId: beta.id, cwd: beta.root, tabOrder: 1 })),
    );
    vi.mocked(sessionsApi.closeSession).mockResolvedValue(undefined);
    const user = await renderApp();

    fireEvent.contextMenu(within(sideItem("s-b")).getByRole("button", { name: "docs" }));
    await user.click(within(menu()).getByRole("menuitem", { name: "Rename" }));
    expect(within(sideItem("s-b")).getByRole("textbox", { name: "New name for docs" })).toHaveFocus();
    await user.keyboard("{Escape}");

    fireEvent.contextMenu(within(sideItem("s-b")).getByRole("button", { name: "docs" }));
    await user.click(within(menu()).getByRole("menuitem", { name: "Restart" }));
    await settle();
    expect(sessionsApi.restartSession).toHaveBeenCalledWith({ sessionId: "s-b", cols: 80, rows: 24 }, expect.any(Function));

    fireEvent.contextMenu(within(sideItem("s-b")).getByRole("button", { name: "docs" }));
    await user.click(within(menu()).getByRole("menuitem", { name: "Close" }));
    await settle();
    expect(sessionsApi.closeSession).toHaveBeenCalledWith("s-b");
    expect(sidebar().querySelector('[data-session-id="s-b"]')).toBeNull();
  });
});

describe("the file tree follows the active session (reported bug)", () => {
  it("shows the active session's folder, never the empty placeholder, from startup and on every switch", async () => {
    await renderApp();

    expect(screen.queryByText("Pick a session to browse its files.")).not.toBeInTheDocument();
    expect(screen.getByRole("tree", { name: "Files" })).toBeInTheDocument();
    expect(filesApi.watchRoot).toHaveBeenLastCalledWith(alpha.root);

    await activate("s-b");
    expect(screen.queryByText("Pick a session to browse its files.")).not.toBeInTheDocument();
    expect(filesApi.watchRoot).toHaveBeenLastCalledWith(beta.root);
  });

  it("uses the session's own folder when the backend cannot say where it works", async () => {
    vi.mocked(sessionsApi.sessionLocation).mockRejectedValue({ kind: "notFound", message: "gone" });
    await renderApp({ projects: [alpha], sessions: [apiSession] });

    expect(screen.getByRole("tree", { name: "Files" })).toBeInTheDocument();
    expect(filesApi.listDirectory).toHaveBeenLastCalledWith(alpha.root, alpha.root, expect.anything());
  });
});

describe("the inbox", () => {
  it("counts a session's waiting request on its row and in the status bar; Ctrl+Shift+A from the terminal opens it, Enter goes to its terminal", async () => {
    vi.mocked(inboxApi.listPendingRequests).mockResolvedValue([pendingRequest({ id: "r1", sessionId: "s-b", cwd: beta.root })]);
    const user = await renderApp();

    expect(within(sideItem("s-b")).getByRole("button", { name: "1 request waiting: open the inbox" })).toBeInTheDocument();
    expect(within(statusBar()).getByRole("button", { name: "Inbox: 1 request waiting" })).toBeInTheDocument();
    expect(xtermOf("s-a").focus).toHaveBeenCalled();

    await user.keyboard("{Control>}{Shift>}A{/Shift}{/Control}");
    const inbox = screen.getByRole("dialog", { name: "Inbox" });
    expect(within(inbox).getByRole("listitem", { name: "Bash: pnpm test" })).toBeInTheDocument();

    // The list that just opened takes no key for a moment.
    await waitFor(() => {
      expect(within(inbox).getByRole("group", { name: "Pending requests" })).not.toHaveAttribute("data-settling");
    });
    await user.keyboard("{Enter}");
    await settle();

    expect(screen.queryByRole("dialog", { name: "Inbox" })).not.toBeInTheDocument();
    expect(paneContents(beta.id).map((p) => p.sessionId)).toEqual(["s-b"]);
    expect(xtermOf("s-b").focus).toHaveBeenCalled();
  });
});

/**
 * T102 (R4-35): whole-App scenarios moved here from `features/runs/ui/components/runs.test.tsx`,
 * `app/worktrees.test.tsx` and `app/App.test.tsx`; each of those files now tests its feature at its own
 * boundary. What stays here is what only the composed app shows: a feature's part where the
 * composition root puts it, and the panels, sidebar and status bar following one context together.
 */
describe("T102: scenarios of the runs, worktrees and App test files that need the whole app", () => {
  describe("runs, where the composition root puts them", () => {
    const runConfigurations = [
      runConfiguration({ key: "package:dev", name: "dev", port: { var: "PORT", defaultPort: 5173 } }),
      runConfiguration({ key: "package@apps/web:dev", name: "web: dev", cwd: "apps/web" }),
    ];

    /** The backend's list of runs changes (`runs-changed`). */
    async function runsAre(runs: RunView[]) {
      act(() => {
        fakeRunsEvents.runsChanged(runs);
      });
      await settle();
    }

    beforeEach(() => {
      vi.mocked(runsApi.listRunConfigurations).mockResolvedValue(runConfigurations);
      vi.mocked(runsApi.startRun).mockImplementation((request) =>
        Promise.resolve(
          runView({
            id: "r-new",
            configurationKey: request.configurationKey,
            name: runConfigurations.find((c) => c.key === request.configurationKey)?.name ?? "?",
            worktree: request.worktree,
            sessionId: request.sessionId,
            subagentId: request.subagentId ?? null,
            url: null,
          }),
        ),
      );
    });

    it("the session pane's header has the Run control: a run opens below the session, whose terminal keeps the keyboard", async () => {
      const user = await renderApp({ projects: [alpha], sessions: [apiSession] });
      const sessionTerminal = xtermOf("s-a");
      sessionTerminal.focus.mockClear();

      const control = within(main()).getByRole("group", { name: "Run" });
      await user.click(within(control).getByRole("button", { name: "Choose what to run" }));
      await user.click(screen.getByRole("menuitem", { name: /^web: dev/ }));
      await settle();

      expect(runsApi.startRun).toHaveBeenCalledWith(
        expect.objectContaining({ configurationKey: "package@apps/web:dev", worktree: alpha.root, sessionId: "s-a" }),
      );
      expect(paneContents(alpha.id)).toHaveLength(2);
      expect(within(main()).getByRole("toolbar", { name: "Run web: dev" })).toBeInTheDocument();
      expect(xtermOf("run:r-new").focus).not.toHaveBeenCalled();
      expect(sessionTerminal.focus).toHaveBeenCalled();
    });

    it("Edit configurations… opens Project settings on its Run page, which lists the context's configurations", async () => {
      const user = await renderApp({ projects: [alpha], sessions: [apiSession] });

      await user.click(within(main()).getByRole("button", { name: "Choose what to run" }));
      await user.click(screen.getByRole("menuitem", { name: "Edit configurations…" }));
      const dialog = await screen.findByRole("dialog", { name: "Project settings" });

      expect(within(dialog).getByRole("tab", { name: "Run", selected: true })).toBeInTheDocument();
      const list = within(dialog).getByRole("list", { name: "Run configurations" });
      expect(within(list).getAllByRole("listitem")).toHaveLength(2);
    });

    it("the sidebar lists every live run and marks the rows that run; a click on one shows its session and gives its terminal the keyboard", async () => {
      const user = await renderApp();
      await runsAre([runView({ id: "r1", projectId: beta.id, worktree: beta.root, sessionId: "s-b" })]);

      const section = within(sidebar()).getByRole("region", { name: "Running programs" });
      expect(within(section).getByLabelText("1 running")).toBeInTheDocument();
      expect(within(sideItem("s-b")).getByRole("img", { name: "1 program running: dev" })).toBeInTheDocument();
      expect(within(sideItem("s-a")).queryByRole("img", { name: /running/ })).not.toBeInTheDocument();

      await user.click(within(section).getByRole("button", { name: "dev for docs, Running" }));
      await settle();

      expect(within(sideItem("s-b")).getByRole("button", { name: "docs" })).toHaveAttribute("aria-current", "true");
      expect(xtermOf("run:r1").focus).toHaveBeenCalled();
    });

    it("the palette drawn over the preview hides its page until it closes", async () => {
      // jsdom lays nothing out: the preview's slot and the grid get boxes, so its native page opens over the slot.
      const slot = { left: 600, top: 60, width: 700, height: 500 };
      const grid = { left: 256, top: 0, width: 1400, height: 900 };
      const zero = { left: 0, top: 0, width: 0, height: 0 };
      vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
        const box =
          this.hasAttribute("data-preview-slot") || this.hasAttribute("data-preview-frame")
            ? slot
            : this.hasAttribute("data-project-grid")
              ? grid
              : zero;
        return { ...box, x: box.left, y: box.top, right: box.left + box.width, bottom: box.top + box.height, toJSON: () => box };
      });
      const user = await renderApp({ projects: [alpha], sessions: [apiSession] });
      await runsAre([runView({ id: "r1" })]);
      await press("R", { ctrlKey: true, shiftKey: true, code: "KeyR" });
      const id = fakePreviewHost().previewOf("r1") ?? "";
      expect(fakePreviewHost().shows(id)).toBe(true);

      await press("K", { ctrlKey: true, shiftKey: true, code: "KeyK" });
      expect(fakePreviewHost().shows(id)).toBe(false);
      await user.keyboard("{Escape}");
      await settle();
      expect(fakePreviewHost().shows(id)).toBe(true);
    });
  });

  describe("worktrees across the panels (M4)", () => {
    const ROOT = alpha.root;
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
    const BRANCHES: Readonly<Record<string, string>> = { [ROOT]: "main", [FEAT]: "feat", [FIX]: "fix" };

    /** A session as the backend reports it, "api" unless `overrides` names it. */
    function wtSession(id: string, overrides: Partial<SessionView> = {}): SessionView {
      return aSession(id, { name: "api", ...overrides });
    }

    /** alpha open with `sessions` ("api" alone by default); each works where its active worktree says. */
    async function openWorktreesApp(open: { projects?: ProjectView[]; sessions?: SessionView[] } = {}) {
      const sessions = open.sessions ?? [wtSession("s-a")];
      seedOpenProjects(open.projects ?? [alpha]);
      seedOpenSessions(sessions);
      // A session with an active worktree is one whose main agent moved there: the backend says so.
      vi.mocked(sessionsApi.sessionLocation).mockImplementation((id) => {
        const listed = sessions.find((s) => s.id === id);
        const cwd = listed?.activeWorktree ?? listed?.cwd ?? ROOT;
        return Promise.resolve({ cwd, branch: BRANCHES[cwd] ?? null, source: { kind: "launched" }, since: null });
      });
      return (await renderRoot(App)).user;
    }

    const wtSidebar = () => within(sidebar());
    const wtSideItem = (id: string) => within(sideItem(id));
    const wtStatusBar = () => within(statusBar());
    const changesContext = () => sidePanel().getByRole("combobox", { name: /^Context:/ });
    /** The context in the Changes header: the selector, or its read-only label. */
    const changesContextLabel = () => sidePanel().getByLabelText(/^Context:/);

    async function pickContext(user: ReturnType<typeof userEvent.setup>, option: RegExp) {
      await user.click(changesContext());
      await user.click(await screen.findByRole("option", { name: option }));
      await settle();
    }

    beforeEach(() => {
      vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([]);
      vi.mocked(providersApi.listProviders).mockResolvedValue([CLAUDE]);
      vi.mocked(filesApi.listDirectory).mockImplementation((_root, path) => Promise.resolve([entry(`${path}/src`, "directory")]));
      vi.mocked(filesApi.readFile).mockImplementation((_root, path) => Promise.resolve(textFile(`// ${path}\n`, `// ${path}\n`)));
      vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT]);
    });

    describe("sidebar: project → sessions → subagents", () => {
      it("a click on a subagent selects it: the context moves to its worktree and the Subagents tab opens its live view", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
        vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([
          agentRun({ id: "x", sessionId: "s-a", agentType: "Explore", description: "Map the hooks", activeWorktree: FIX }),
        ]);
        vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue({ fromLine: 0, nextLine: 0, entries: [] });
        const user = await openWorktreesApp({ sessions: [wtSession("s-a", { activeWorktree: FEAT })] });
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(FEAT);

        await user.click(wtSidebar().getByRole("button", { name: /Map the hooks/ }));
        await settle();

        expect(sidePanel().getByRole("tab", { name: "Subagents" })).toHaveAttribute("aria-selected", "true");
        expect(sidePanel().getByRole("list", { name: "Timeline of Map the hooks" })).toBeInTheDocument();
        expect(sidePanel().getByRole("heading", { name: "Explore" })).toBeInTheDocument();
        expect(wtSidebar().getByRole("button", { name: /Map the hooks/ })).toHaveAttribute("aria-current", "true");
        // The center keeps showing the session's terminal.
        expect(within(screen.getByRole("main")).queryAllByRole("region").map((r) => r.getAttribute("aria-label"))).toEqual(["api"]);
        expect(filesApi.listDirectory).toHaveBeenLastCalledWith(FIX, FIX, expect.anything());
        await user.click(sidePanel().getByRole("tab", { name: "Changes" }));
        await settle();
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(FIX);
        // A linked worktree: the context is a label, not a choice.
        expect(changesContextLabel()).toHaveAccessibleName("Context: fix");
        expect(sidePanel().queryByRole("combobox", { name: /^Context:/ })).not.toBeInTheDocument();

        // The session's own row clears the subagent: back to where the session works.
        await user.click(wtSideItem("s-a").getByRole("button", { name: "api" }));
        await settle();
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(FEAT);
        expect(wtSidebar().getByRole("button", { name: /Map the hooks/ })).not.toHaveAttribute("aria-current");
      });

      it("a click on another session's subagent shows that session too", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
        vi.mocked(agentsApi.listSessionAgents).mockImplementation((id) =>
          Promise.resolve(id === "s-b" ? [agentRun({ id: "q", sessionId: "s-b", description: "Write docs", activeWorktree: FIX })] : []),
        );
        vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue({ fromLine: 0, nextLine: 0, entries: [] });
        const user = await openWorktreesApp({ sessions: [wtSession("s-a"), wtSession("s-b", { name: "docs", tabOrder: 1 })] });

        await user.click(wtSidebar().getByRole("button", { name: /Write docs/ }));
        await settle();

        expect(useSessionsStore.getState().activeId).toBe("s-b");
        expect(filesApi.listDirectory).toHaveBeenLastCalledWith(FIX, FIX, expect.anything());
        expect(sidePanel().getByRole("list", { name: /^Timeline of/ })).toBeInTheDocument();
      });
    });

    describe("sidebar: clearing finished subagents", () => {
      const running = agentRun({ id: "x", sessionId: "s-a", agentType: "Explore", description: "Map the hooks" });
      const review = agentRun({ id: "z", sessionId: "s-a", description: "Old review", status: { state: "done" }, finishedAt: 10 });
      const broken = agentRun({ id: "w", sessionId: "s-a", description: "Broken run", status: { state: "failed", reason: "boom" }, finishedAt: 12 });
      const subagents = () => within(wtSidebar().getByRole("list", { name: "Subagents of api" }));

      beforeEach(() => {
        vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue({ fromLine: 0, nextLine: 0, entries: [] });
        vi.mocked(agentsApi.dismissAgent).mockResolvedValue(undefined);
      });

      it("clearing the selected subagent gives the context back to its session", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
        vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([running, { ...review, activeWorktree: FIX }, broken]);
        const user = await openWorktreesApp({ sessions: [wtSession("s-a", { activeWorktree: FEAT })] });
        await user.click(subagents().getByRole("button", { name: "2 finished" }));
        await user.click(subagents().getByRole("button", { name: /^Old review/ }));
        await settle();
        expect(sidePanel().getByRole("list", { name: "Timeline of Old review" })).toBeInTheDocument();
        expect(filesApi.listDirectory).toHaveBeenLastCalledWith(FIX, FIX, expect.anything());

        await user.click(subagents().getByRole("button", { name: "Clear Old review" }));
        await settle();

        expect(sidePanel().queryByRole("list", { name: "Timeline of Old review" })).not.toBeInTheDocument();
        expect(wtSideItem("s-a").getByRole("button", { name: "api" })).toHaveAttribute("aria-current", "true");
        expect(filesApi.listDirectory).toHaveBeenLastCalledWith(FEAT, FEAT, expect.anything());
      });
    });

    describe("pull requests on the rows, in Changes and in the PRs tab (M12)", () => {
      it("a click on the row focuses the terminal and shows its pull request in one line of Changes, which opens it in the PRs tab", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
        vi.mocked(pullsApi.pullRequestFor).mockImplementation((path) =>
          Promise.resolve(path === FEAT ? pullRequest({ branch: "feat", worktrees: [FEAT], status: pullStatus({ number: 12 }) }) : null),
        );
        const user = await openWorktreesApp({
          sessions: [wtSession("s-a"), wtSession("s-b", { name: "docs", tabOrder: 1, activeWorktree: FEAT })],
        });

        await user.click(wtSideItem("s-b").getByRole("button", { name: "docs" }));
        await settle();

        expect(useSessionsStore.getState().activeId).toBe("s-b");
        expect(xtermOf("s-b").focus).toHaveBeenCalled();
        await user.click(sidePanel().getByRole("button", { name: /^Show pull request #12 / }));
        await settle();
        expect(sidePanel().getByRole("tab", { name: "PRs" })).toHaveAttribute("aria-selected", "true");
        const detail = sidePanel().getByRole("article", { name: "Pull request #12" });
        expect(within(detail).getByRole("link", { name: /^#12 / })).toBeInTheDocument();
      });
    });

    describe("the session's context: only a click moves it", () => {
      it("a subagent working in a worktree leaves Files, Changes and the status bar on the session's folder until it is clicked", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT]);
        vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue({ fromLine: 0, nextLine: 0, entries: [] });
        const user = await openWorktreesApp();
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(ROOT);

        // A background subagent starts, its worktree appears, and it works there.
        emitAgentsChanged({
          change: "started",
          sessionId: "s-a",
          run: agentRun({ id: "x", sessionId: "s-a", description: "Ship ABC-1", activeWorktree: null }),
        });
        emitWorktreesChanged({ projectId: alpha.id, worktrees: [MAIN_WT, FEAT_WT, FIX_WT] });
        emitAgentsChanged({
          change: "updated",
          sessionId: "s-a",
          run: agentRun({ id: "x", sessionId: "s-a", description: "Ship ABC-1", activeWorktree: FIX }),
        });
        await settle();

        expect(changesApi.listChanges).toHaveBeenLastCalledWith(ROOT);
        expect(filesApi.listDirectory).toHaveBeenLastCalledWith(ROOT, ROOT, expect.anything());
        expect(changesContext()).toHaveAccessibleName("Context: Auto (main)");
        expect(wtStatusBar().getByLabelText("Branch: main")).toBeInTheDocument();
        expect(wtStatusBar().getByLabelText(`Folder: ${ROOT}`)).toBeInTheDocument();
        // Only the subagent's row says it works in fix, not the session's.
        expect(wtSideItem("s-a").getAllByLabelText(/^Works in/)).toHaveLength(1);
        expect(within(wtSidebar().getByRole("list", { name: "Subagents of api" })).getByLabelText("Works in fix")).toBeInTheDocument();

        await user.click(wtSidebar().getByRole("button", { name: /Ship ABC-1\b/ }));
        await settle();
        await user.click(sidePanel().getByRole("tab", { name: "Changes" }));
        await settle();
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(FIX);
        expect(filesApi.listDirectory).toHaveBeenLastCalledWith(FIX, FIX, expect.anything());
        expect(wtStatusBar().getByLabelText("Branch: fix")).toBeInTheDocument();
        expect(wtStatusBar().getByLabelText(`Folder: ${FIX}`)).toBeInTheDocument();

        await user.click(wtSideItem("s-a").getByRole("button", { name: "api" }));
        await settle();
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(ROOT);
        expect(wtStatusBar().getByLabelText("Branch: main")).toBeInTheDocument();
      });
    });

    describe("the session's location says why it is there (W13)", () => {
      const SINCE = Date.UTC(2026, 11, 14, 13, 42);
      const at = (why: string) => `${why} · ${formatClockTime(SINCE, "en")}`;
      /** The backend says the session is at its launch folder, placed there by `source`. */
      const locate = async (source: LocationSource) => {
        vi.mocked(sessionsApi.sessionLocation).mockResolvedValue({ cwd: ROOT, branch: "main", source, since: SINCE });
        await act(() => useSessionLocationStore.getState().refresh("s-a"));
        await settle();
      };
      const folderTitle = () => wtStatusBar().getByLabelText(/^Folder:/).getAttribute("title") ?? "";

      it("with the session selected, a fork working in a worktree leaves the panels on its launch folder, and the tooltips say so", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT]);
        await openWorktreesApp();
        await locate({ kind: "launched" });

        emitAgentsChanged({
          change: "started",
          sessionId: "s-a",
          run: agentRun({ id: "f", sessionId: "s-a", agentType: "fork", description: "Ship ABC-123", activeWorktree: FEAT }),
        });
        await settle();

        expect(changesApi.listChanges).toHaveBeenLastCalledWith(ROOT);
        expect(filesApi.listDirectory).toHaveBeenLastCalledWith(ROOT, ROOT, expect.anything());
        expect(wtStatusBar().getByLabelText(`Folder: ${ROOT}`)).toBeInTheDocument();
        expect(folderTitle()).toBe(`${ROOT}\n${at("Where the session was launched")}`);
        expect(changesContext()).toHaveAttribute("title", expect.stringContaining(at("Where the session was launched")));
      });

      it("its own agent cd-ing into a worktree moves it, and the tooltips say what moved it and when", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT]);
        await openWorktreesApp();

        emitSession({
          change: "locationChanged",
          sessionId: "s-a",
          cwd: FEAT,
          branch: "feat",
          source: { kind: "agent", tool: "Bash" },
          since: SINCE,
        });
        await settle();

        expect(wtStatusBar().getByLabelText(`Folder: ${FEAT}`)).toBeInTheDocument();
        expect(folderTitle()).toBe(`${FEAT}\n${at("Moved by the session's agent: cd into feat")}`);
        expect(changesContextLabel()).toHaveAttribute(
          "title",
          expect.stringContaining(at("Moved by the session's agent: cd into feat")),
        );
      });

      it("a restored session says its location was restored; a selected subagent's worktree says nothing about the session", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT]);
        vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue({ fromLine: 0, nextLine: 0, entries: [] });
        const user = await openWorktreesApp();
        await locate({ kind: "restored" });
        expect(folderTitle()).toBe(`${ROOT}\n${at("Restored location: where the session was launched")}`);

        emitAgentsChanged({
          change: "started",
          sessionId: "s-a",
          run: agentRun({ id: "x", sessionId: "s-a", description: "Ship ABC-1", activeWorktree: FEAT }),
        });
        await settle();
        await user.click(wtSidebar().getByRole("button", { name: /Ship ABC-1\b/ }));
        await settle();

        expect(wtStatusBar().getByLabelText(`Folder: ${FEAT}`)).toBeInTheDocument();
        expect(folderTitle()).toBe(FEAT);
      });
    });

    describe("palette: subagents under their session", () => {
      it("lists each session's subagents right after it; Enter selects one as the sidebar does", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
        vi.mocked(agentsApi.listSessionAgents).mockImplementation((id) =>
          Promise.resolve(id === "s-a" ? [agentRun({ id: "x", sessionId: "s-a", agentType: "Explore", description: "Map the hooks", activeWorktree: FIX })] : []),
        );
        vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue({ fromLine: 0, nextLine: 0, entries: [] });
        const user = await openWorktreesApp({ sessions: [wtSession("s-a", { activeWorktree: FEAT }), wtSession("s-b", { name: "docs", tabOrder: 1 })] });

        await act(async () => {
          document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "K", ctrlKey: true, shiftKey: true, bubbles: true }));
          await Promise.resolve();
        });
        const options = within(await screen.findByRole("listbox"))
          .getAllByRole("option")
          .map((option) => option.textContent);
        const at = options.findIndex((text) => text.startsWith("api"));
        expect(options[at + 1]).toMatch(/^Map the hooks/);
        expect(options[at + 2]).toMatch(/^docs/);

        await user.keyboard("Map the hooks{Enter}");
        await settle();

        expect(sidePanel().getByRole("list", { name: "Timeline of Map the hooks" })).toBeInTheDocument();
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(FIX);
        expect(useSessionsStore.getState().activeId).toBe("s-a");
      });
    });

    describe("context selector (Files, Changes, Artifacts headers)", () => {
      it("in the main checkout, lists Auto, main and every worktree once with the active ones marked; picking one pins it until Auto", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
        vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([agentRun({ id: "x", sessionId: "s-a", activeWorktree: FEAT })]);
        const user = await openWorktreesApp();
        // Auto: the session's own folder.
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(ROOT);
        expect(changesContext()).toHaveAccessibleName("Context: Auto (main)");
        expect(changesContext()).toHaveAttribute("title", expect.stringMatching(/^Auto: where the selected session/));

        await user.click(changesContext());
        const options = await screen.findAllByRole("option");
        expect(options.map((o) => o.textContent)).toEqual(["Auto", "mainactive", "featactive", "fix"]);
        await user.click(screen.getByRole("option", { name: /^fix/ }));
        await settle();

        expect(changesApi.listChanges).toHaveBeenLastCalledWith(FIX);
        expect(filesApi.listDirectory).toHaveBeenLastCalledWith(FIX, FIX, expect.anything());
        expect(wtStatusBar().getByLabelText("Pinned context")).toBeInTheDocument();
        expect(wtStatusBar().getByLabelText("Branch: fix")).toBeInTheDocument();
        expect(changesContext()).toHaveAccessibleName("Context: Pinned: fix");
        expect(changesContext()).toHaveTextContent("Pinnedfix");
        expect(changesContext()).toHaveAttribute("title", expect.stringMatching(/^Pinned to fix/));

        await pickContext(user, /^Auto/);
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(ROOT);
        expect(changesContext()).toHaveAccessibleName("Context: Auto (main)");
      });

      it("shows in the Files and Artifacts headers too", async () => {
        const user = await openWorktreesApp();
        expect(wtSidebar().getByRole("combobox", { name: "Context: Auto (main)" })).toBeInTheDocument();

        await user.click(sidePanel().getByRole("tab", { name: "Artifacts" }));
        await settle();
        expect(
          within(sidePanel().getByRole("region", { name: "Workflow artifacts" })).getByRole("combobox", { name: "Context: Auto (main)" }),
        ).toBeInTheDocument();
      });
    });

    describe("plan badges and artifacts are not read on every status change", () => {
      it("reads the plan once per place, not again when a session works or settles", async () => {
        await openWorktreesApp();
        const reads = vi.mocked(workflowsApi.readPlanProgress).mock.calls.length;
        expect(reads).toBeGreaterThan(0);

        emitSession({ change: "statusChanged", sessionId: "s-a", status: { state: "working" } });
        emitSession({ change: "statusChanged", sessionId: "s-a", status: { state: "idle" } });
        emitSession({ change: "statusChanged", sessionId: "s-a", status: { state: "working" } });
        await settle();

        expect(workflowsApi.readPlanProgress).toHaveBeenCalledTimes(reads);
      });
    });

    describe("Subagents tab: where each subagent works", () => {
      it("labels each subagent's worktree (no pin from here); selecting the subagent moves Auto there", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
        vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([
          agentRun({ id: "x", sessionId: "s-a", agentType: "Explore", description: "Fix the hook", activeWorktree: FIX }),
        ]);
        vi.mocked(agentsApi.readAgentTranscript).mockResolvedValue({ fromLine: 0, nextLine: 0, entries: [] });
        const user = await openWorktreesApp({ sessions: [wtSession("s-a", { activeWorktree: FEAT })] });
        await user.click(sidePanel().getByRole("tab", { name: "Subagents" }));
        await settle();

        expect(sidePanel().getByLabelText("Works in fix")).toBeInTheDocument();
        expect(sidePanel().queryByRole("button", { name: /^Show fix/ })).not.toBeInTheDocument();

        await user.click(sidePanel().getByRole("button", { name: /Explore/ }));
        await settle();
        expect(wtSidebar().getByRole("button", { name: /Fix the hook/ })).toHaveAttribute("aria-current", "true");
        await user.click(sidePanel().getByRole("tab", { name: "Changes" }));
        await settle();
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(FIX);
        expect(changesContextLabel()).toHaveAccessibleName("Context: fix");

        // Back in Subagents, the view is still open; closing it, Auto goes back to the session's work.
        await user.click(sidePanel().getByRole("tab", { name: "Subagents" }));
        await user.click(sidePanel().getByRole("button", { name: "Back to subagents" }));
        await settle();
        await user.click(sidePanel().getByRole("tab", { name: "Changes" }));
        await settle();
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(FEAT);
      });
    });

    describe("open editors follow the session when it moves", () => {
      it("remaps open files to the same relative path in the new worktree", async () => {
        await openWorktreesApp();
        await act(() => openFile(ROOT, `${ROOT}/src/app.ts`));
        await settle();

        emitSession({ change: "locationChanged", sessionId: "s-a", cwd: FEAT, branch: "feat", source: { kind: "agent", tool: "EnterWorktree" }, since: null });
        await settle();

        expect(useEditorStore.getState().files.map((f) => [f.root, f.path])).toEqual([[FEAT, `${FEAT}/src/app.ts`]]);
        expect(filesApi.readFile).toHaveBeenLastCalledWith(FEAT, `${FEAT}/src/app.ts`);
        const regions = within(screen.getByRole("main")).queryAllByRole("region").map((r) => r.getAttribute("aria-label"));
        expect(regions).toEqual(["api", "app.ts"]);
        expect(within(screen.getByRole("region", { name: "Notifications" })).queryByRole("status")).not.toBeInTheDocument();
      });

      it("an unsaved file stays on the old folder, with a warning", async () => {
        await openWorktreesApp();
        const path = `${ROOT}/src/app.ts`;
        await act(() => openFile(ROOT, path));
        act(() => {
          useEditorStore.getState().edit(path, "changed\n");
        });

        emitSession({ change: "locationChanged", sessionId: "s-a", cwd: FEAT, branch: "feat", source: { kind: "agent", tool: "EnterWorktree" }, since: null });
        await settle();

        expect(useEditorStore.getState().files.map((f) => f.path)).toEqual([path]);
        const toasts = within(screen.getByRole("region", { name: "Notifications" }));
        expect(toasts.getByRole("status")).toHaveTextContent(`app.ts has unsaved changes, so it stays open in ${ROOT}.`);
      });

      it("does not remap while the context is pinned; the move drops the pin", async () => {
        vi.mocked(worktreesApi.listProjectWorktrees).mockResolvedValue([MAIN_WT, FEAT_WT, FIX_WT]);
        const user = await openWorktreesApp();
        await pickContext(user, /^fix/);
        await act(() => openFile(FIX, `${FIX}/src/app.ts`));

        emitSession({ change: "locationChanged", sessionId: "s-a", cwd: FEAT, branch: "feat", source: { kind: "agent", tool: "EnterWorktree" }, since: null });
        await settle();

        expect(useEditorStore.getState().files.map((f) => f.path)).toEqual([`${FIX}/src/app.ts`]);
        expect(changesApi.listChanges).toHaveBeenLastCalledWith(FEAT);
        expect(changesContextLabel()).toHaveAccessibleName("Context: feat");
      });
    });
  });

  describe("the app's panels follow the active session (moved from App.test.tsx)", () => {
    const alphaSession = aSession("s-1", { name: null, terminalId: "t-1" });

    beforeEach(() => {
      vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
      vi.mocked(sessionsApi.listOpenSessions).mockResolvedValue([alphaSession]);
      // As in a backend that cannot say where the session works: its own folder, no branch.
      vi.mocked(sessionsApi.sessionLocation).mockRejectedValue({ kind: "notFound", message: "" });
      vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([]);
      vi.mocked(changesApi.listChanges).mockResolvedValue(
        changeSet({ uncommitted: [fileChange("src/app.ts", "modified", { additions: 2, deletions: 1 })] }),
      );
    });

    async function openChangesTab() {
      const panel = sidePanel();
      await userEvent.click(panel.getByRole("tab", { name: "Changes" }));
      await act(async () => {
        await flushPromises();
      });
      return panel;
    }

    it("the Changes tab lists the active project's changes", async () => {
      await renderRoot(App);
      const panel = await openChangesTab();

      expect(changesApi.listChanges).toHaveBeenCalledWith(alpha.root);
      expect(within(panel.getByRole("list", { name: "Uncommitted" })).getByRole("button", { name: "Show the diff of src/app.ts" })).toBeInTheDocument();
    });

    it("selecting a file opens the diff next to the session's terminal, which stays mounted and keeps F7", async () => {
      await renderRoot(App);
      const panel = await openChangesTab();
      const terminal = fakeXterms[0];
      if (!terminal?.keyHandler || !terminal.parent) throw new Error("terminal not mounted");

      await userEvent.click(panel.getByRole("button", { name: "Show the diff of src/app.ts" }));
      await act(async () => {
        await flushPromises();
      });

      expect(screen.getByRole("region", { name: "Diff of src/app.ts" })).toBeInTheDocument();
      expect(fakeXterms).toHaveLength(1);
      expect(terminal.dispose).not.toHaveBeenCalled();
      const diff = fakeDiffEditors.at(-1);
      expect(diff?.focus).toHaveBeenCalled();

      // F7 typed in the terminal is the terminal's: xterm keeps it and the diff does not move.
      const f7 = new KeyboardEvent("keydown", { key: "F7", bubbles: true, cancelable: true });
      expect(terminal.keyHandler(f7)).toBe(true);
      act(() => {
        terminal.parent?.dispatchEvent(f7);
      });
      expect(diff?.nextHunk).not.toHaveBeenCalled();

      const focusBefore = terminal.focus.mock.calls.length;
      await userEvent.click(screen.getByRole("button", { name: "Close the diff" }));
      expect(screen.queryByRole("region", { name: "Diff of src/app.ts" })).not.toBeInTheDocument();
      expect(fakeXterms).toHaveLength(1);
      expect(terminal.focus.mock.calls.length).toBeGreaterThan(focusBefore);
    });

    it("fills the Subagents tab with the active session's subagents", async () => {
      vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([
        agentRun({ id: "a", agentType: "Explore", description: "Find the hook listener" }),
      ]);
      vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
      vi.mocked(sessionsApi.listOpenSessions).mockResolvedValue([alphaSession]);
      await renderRoot(App);
      const panel = within(screen.getByRole("complementary", { name: "Side panel" }));

      await userEvent.click(panel.getByRole("tab", { name: "Subagents" }));

      expect(panel.getByRole("button", { name: /Find the hook listener/ })).toBeInTheDocument();
      expect(agentsApi.listSessionAgents).toHaveBeenCalledWith(alphaSession.id);
      expect(statusApi.setActiveSession).toHaveBeenCalledWith(alphaSession.id);
    });

    it("shows the active session's live status and subagent counter in the status bar", async () => {
      vi.mocked(agentsApi.listSessionAgents).mockResolvedValue([agentRun({ id: "a" })]);
      vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
      vi.mocked(sessionsApi.listOpenSessions).mockResolvedValue([alphaSession]);
      await renderRoot(App);
      const bar = within(statusBar());

      act(() => {
        emitSession({
          change: "statusChanged",
          sessionId: alphaSession.id,
          status: { state: "waiting", reason: "permission" },
        });
      });

      expect(bar.getByRole("img", { name: "Waiting for your permission" })).toBeInTheDocument();
      expect(bar.getByRole("status", { name: "Subagents running: 1" })).toBeInTheDocument();
      expect(bar.queryByText("No active session")).not.toBeInTheDocument();
    });

    it("shows the catalog of the active session's folder in the Skills tab", async () => {
    installFakeCatalog(catalogApi, catalogBackend());
      await renderRoot(App);
      const panel = within(screen.getByRole("complementary", { name: "Side panel" }));

      await userEvent.click(panel.getByRole("tab", { name: "Skills" }));

      expect(await panel.findByRole("region", { name: "Plugin slack" })).toBeInTheDocument();
      expect(catalogApi.listCatalog).toHaveBeenCalledWith(alpha.root);
      expect(catalogApi.watchCatalog).toHaveBeenCalledWith(alpha.root);
    });

    it("shows the active project's workflow in the Artifacts tab", async () => {
      await renderRoot(App);
      const panel = within(screen.getByRole("complementary", { name: "Side panel" }));

      await userEvent.click(panel.getByRole("tab", { name: "Artifacts" }));

      expect(await panel.findByRole("link", { name: "Open m7-workflows in the tracker" })).toBeInTheDocument();
      expect(workflowsApi.resolveWorkflow).toHaveBeenCalledWith({ root: alpha.root, branch: null, sessionName: null });
    });
  });
});

// Whole-window scenarios of the sessions feature: they need dialogs of other features.
const { focusAfterMenu } = await import("@/features/sessions");
const { runShortcut } = await import("@/shared/shortcuts");

describe("T101: scenarios of the sessions test files that need the whole app", () => {
  const DIALOGS: readonly [Parameters<typeof runShortcut>[0], string][] = [
    ["palette.open", "Command palette"],
    ["files.findByName", "Find file by name"],
    ["settings.open", "Settings"],
  ];

  it("after a sidebar menu the keyboard goes to the active terminal, unless the palette, the file finder or settings has it", async () => {
    const user = await renderApp({ projects: [alpha], sessions: [apiSession] });
    const focuses = () => xtermOf("s-a").focus.mock.calls.length;

    for (const [shortcut, name] of DIALOGS) {
      act(() => {
        runShortcut(shortcut);
      });
      await settle();
      expect(screen.getByRole("dialog", { name })).toBeInTheDocument();
      const before = focuses();

      act(() => {
        focusAfterMenu();
      });
      await settle();

      expect(focuses()).toBe(before);
      await user.keyboard("{Escape}");
      await settle();
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    }

    const before = focuses();
    act(() => {
      focusAfterMenu();
    });
    await settle();
    expect(focuses()).toBeGreaterThan(before);
  });
});

describe("saving one session for later from where a session is closed (S17)", () => {
  const ready = session("s-b", { name: "docs", projectId: alpha.id, tabOrder: 1, providerSessionId: "conv-b", status: { state: "idle" } });
  beforeEach(() => {
    vi.mocked(sessionSetsApi.saveSessionForLater).mockRejectedValue(Object.assign(new Error("full"), { kind: "storage" }));
  });

  it("the session's menu in the sidebar saves it", async () => {
    const user = await renderApp({ projects: [alpha], sessions: [apiSession, ready] });

    fireEvent.contextMenu(within(sideItem("s-b")).getByRole("button", { name: "docs" }));
    expect((await screen.findAllByRole("menuitem")).map((item) => item.textContent).slice(-2)).toEqual(["Save for later", "Close"]);
    await user.click(screen.getByRole("menuitem", { name: "Save for later" }));
    await settle();

    expect(sessionSetsApi.saveSessionForLater).toHaveBeenCalledExactlyOnceWith("s-b");
  });

  it("its pane's header does too, asking first when it waits for the user", async () => {
    const user = await renderApp({ projects: [alpha], sessions: [apiSession, ready] });

    await user.click(within(main()).getByRole("button", { name: "Save api for later" }));

    expect(screen.getByRole("dialog", { name: "Save “api” for later?" })).toHaveTextContent(/It waits for you/);
    expect(sessionSetsApi.saveSessionForLater).not.toHaveBeenCalled();
  });
});
