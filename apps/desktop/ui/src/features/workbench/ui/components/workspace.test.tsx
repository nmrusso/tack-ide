import { act, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { Files } from "lucide-react";
import { useEffect } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectView } from "@/bindings";
import { useAgentsStore } from "@/features/agents";
import { agentRun } from "@/features/agents/testing";
import { popOutDiff, registerDiffPaneKind, useChangesStore, useDiffWindowStore } from "@/features/changes";
import { changeSet, fileChange, uncommittedDiff } from "@/features/changes/testing";
import { pendingRequest, useInboxStore } from "@/features/inbox/testing";
import { useProjects, useProjectsStore } from "@/features/projects";
import { alpha, beta, resetProjectsApiFake, seedOpenProjects } from "@/features/projects/testing";
import { resetProvidersApiFake } from "@/features/providers/testing";
import {
  activateSession,
  focusActiveSession,
  NewSessionDialog,
  useSessions,
  useSessionsStore,
  type SessionView,
} from "@/features/sessions";
import {
  CLAUDE_DEFAULTS,
  emitSessionChange as emit,
  resetSessionsApiFake,
  seedOpenSessions,
  session,
  three,
} from "@/features/sessions/testing";
import {
  AppShell,
  applyPaneLayout,
  DEFAULT_PANEL_LAYOUT,
  PANEL_LAYOUT_STORAGE_KEY,
  paneLayoutJson,
  PanelToggleButton,
  RightPanel,
  StatusBar,
  Toaster,
  usePanelLayoutStore,
  usePaneMaximizeStore,
  type RightPanelTab,
} from "@/features/layout";
import { i18n } from "@/shared/i18n";
import {
  applyKeybindingOverrides,
  resetShortcutHandlers,
  resetShortcutOverrides,
  useShortcutDispatcher,
} from "@/shared/shortcuts";
import { installFakeResizeObserver, triggerResize } from "@/shared/testing/fakeResizeObserver";
import { renderApp } from "@/shared/testing/renderApp";
import { resetStores } from "@/shared/testing/resetStores";
import { keydown, press, settle } from "@/shared/testing/settle";
import { fakeXterms, resetTerminalPool, resetTerminalsApiFake, type FakeXterm } from "@/features/terminals/testing";
import {
  closePane,
  dropSession,
  focusedPaneId,
  paneContents,
  registerSavedPaneLayouts,
  resetPaneGrids,
  swapPanes,
} from "../actions/paneGrid";
import { followWorkContext } from "../actions/workContextFollowers";
import { dropZoneAt } from "../../domain/layoutModel";
import { SAVED_LAYOUT_V1 } from "../../domain/workbench.fixtures";
import { ActiveSessionStatus } from "./ActiveSessionStatus";
import { CHANGES_SLOTS } from "./changesSlots";
import { SessionWorkspace } from "./SessionWorkspace";
import { SessionSidebar } from "./sidebar/SessionSidebar";

/**
 * The workbench at its own boundary: the sidebar, the pane grid, the status bar's session part and
 * the new-session dialog and the toasts in the layout's shell, over the sessions and projects features (their
 * adapters faked), with the diff as a kind of pane. The other features' panels and dialogs stay out
 * (`app/integration.test.tsx` renders the whole window).
 */

vi.mock("@/bindings", async () =>
  (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
);
vi.mock("@/features/terminals/adapters/terminalsApi", async (importOriginal) =>
  (await import("@/features/terminals/adapters/terminalsApi.fake")).mockTerminalsApi(importOriginal),
);
vi.mock("@/features/changes/adapters/diffWindowApi", () => ({
  isDiffWindow: () => false,
  openDiffWindow: vi.fn(() => Promise.resolve()),
  sendDiffWindowState: vi.fn(() => Promise.resolve()),
  onDiffWindowReady: vi.fn(() => Promise.resolve(() => undefined)),
  onDiffWindowClosed: vi.fn(() => Promise.resolve(() => undefined)),
}));
vi.mock("@/features/providers/adapters/providersApi", async (importOriginal) =>
  (await import("@/features/providers/adapters/providersApi.fake")).mockProvidersApi(importOriginal),
);
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());

// The mocked adapters, as the factories above made them (to stub and inspect their calls).
const api = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");
const providersApi = await vi.importMock<typeof import("@/features/providers/adapters/providersApi")>("@/features/providers/adapters/providersApi");
const terminalsApi = await vi.importMock<typeof import("@/features/terminals/adapters/terminalsApi")>("@/features/terminals/adapters/terminalsApi");
const diffWindowApi = await vi.importMock<typeof import("@/features/changes/adapters/diffWindowApi")>("@/features/changes/adapters/diffWindowApi");

// The diff is a kind of pane the composition root registers (a saved layout may hold one).
registerDiffPaneKind(CHANGES_SLOTS);

/** Two plain tabs: the right panel's real ones are the other features' panels (`RIGHT_PANEL_TABS`). */
const TABS: readonly RightPanelTab[] = [
  { id: "changes", labelKey: "layout.rightPanel.changes", icon: Files, content: <p /> },
  { id: "skills", labelKey: "layout.rightPanel.skills", icon: Files, content: <p /> },
];

/** The workbench as the composition root mounts it, without the other features' panels. */
function Workbench() {
  useShortcutDispatcher();
  useProjects();
  useSessions();
  useEffect(() => followWorkContext(), []);
  const hasActiveSession = useSessionsStore((s) => s.activeId !== null);
  return (
    <>
      <AppShell
        onFocusLost={focusActiveSession}
        sidebar={<SessionSidebar />}
        main={<SessionWorkspace />}
        rightPanel={<RightPanel tabs={TABS} />}
        statusBar={
          <StatusBar
            session={hasActiveSession ? <ActiveSessionStatus /> : undefined}
            start={<PanelToggleButton side="left" />}
            end={<PanelToggleButton side="right" />}
          />
        }
      />
      <NewSessionDialog />
      <Toaster />
    </>
  );
}

/** The shortcut overrides Settings → Keyboard applies (the settings feature reads them at startup). */
function savedKeybindings(keybindings: Record<string, string | null>): void {
  applyKeybindingOverrides(keybindings);
}

async function renderWorkspace(open: { projects?: ProjectView[]; sessions?: SessionView[] } = {}) {
  seedOpenProjects(open.projects ?? [alpha]);
  seedOpenSessions(open.sessions ?? three());
  // StrictMode like main.tsx: effects run, clean up and run again over the same dockview instance.
  return renderApp(Workbench);
}

const ctrlShift = { ctrlKey: true, shiftKey: true };
/** The default split keys as a real keyboard reports them (physical key included). */
const splitRight = { ...ctrlShift, code: "KeyE" };
const splitDown = { ...ctrlShift, code: "KeyD" };
const main = () => screen.getByRole("main");
const sidebar = () => screen.getByRole("complementary", { name: "Projects and sessions" });
const statusBar = () => screen.getByRole("contentinfo", { name: "Status bar" });
const sidebarItem = (name: string) => within(sidebar()).getByRole("button", { name });
/** What the visible panes show, in screen order (pane names: the session's, or "Empty pane"). */
const panes = () => within(main()).queryAllByRole("region").map((pane) => pane.getAttribute("aria-label"));
const contents = () => paneContents(alpha.id).map((pane) => pane.sessionId);
const paneOf = (sessionId: string) => paneContents(alpha.id).find((pane) => pane.sessionId === sessionId)?.paneId ?? "";

/** The xterm of a session (once it has been shown). */
function xtermOf(sessionId: string): FakeXterm {
  const found = fakeXterms.find((x) => x.parent?.dataset.terminalKey === sessionId);
  if (!found) throw new Error(`no xterm shown for ${sessionId}`);
  return found;
}

async function run(action: () => void) {
  act(action);
  await settle();
}

beforeEach(() => {
  localStorage.clear();
  resetStores();
  usePanelLayoutStore.setState(DEFAULT_PANEL_LAYOUT);
  resetPaneGrids();
  resetTerminalPool();
  resetTerminalsApiFake();
  resetProjectsApiFake();
  resetProvidersApiFake();
  resetSessionsApiFake();
  resetShortcutHandlers();
  fakeXterms.length = 0;
  installFakeResizeObserver();

  vi.mocked(providersApi.listProviders).mockResolvedValue([
    {
      kind: "claude",
      status: { state: "available", binaryPath: "/usr/bin/claude", version: "2.1" },
      cliCompatibility: { state: "tested", testedRange: "2.1.x" },
    },
  ]);
});

afterEach(() => {
  Reflect.deleteProperty(document, "elementFromPoint");
  resetShortcutOverrides();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("default layout and the sidebar (click = show + type)", () => {
  it("shows the active session in one pane, its terminal focused, with a slim header", async () => {
    await renderWorkspace();

    expect(panes()).toEqual(["Claude 1"]);
    expect(xtermOf("s-a").focus).toHaveBeenCalled();
    const header = within(main()).getByRole("button", { name: "Claude 1" });
    expect(header).toHaveAccessibleDescription("Running");
    expect(within(main()).getByRole("button", { name: "Close the pane of Claude 1" })).toBeInTheDocument();
  });

  it("a sidebar click shows that session in the focused pane and focuses its terminal", async () => {
    const { user } = await renderWorkspace();

    await user.click(sidebarItem("review"));

    expect(panes()).toEqual(["review"]);
    expect(xtermOf("s-b").focus).toHaveBeenCalled();
    expect(sidebarItem("review")).toHaveAttribute("aria-current", "true");
  });

  it("the replaced session's xterm waits off screen: same instance, no WebGL, back when shown again", async () => {
    const { user } = await renderWorkspace();
    const first = xtermOf("s-a");

    await user.click(sidebarItem("review"));
    expect(first.webgl).toBe(false);
    expect(first.dispose).not.toHaveBeenCalled();
    expect(xtermOf("s-b").webgl).toBe(true);

    await user.click(sidebarItem("Claude 1"));
    expect(xtermOf("s-a")).toBe(first);
    expect(first.open).toHaveBeenCalledTimes(1);
    expect(first.webgl).toBe(true);
    expect(fakeXterms).toHaveLength(3);
  });

  it("follows a project reorder: the sidebar and Alt+1 go by the new project order", async () => {
    await renderWorkspace({
      projects: [alpha, beta],
      sessions: [session("s-a"), session("s-b", { tabOrder: 1, projectId: beta.id, name: "api" })],
    });
    const listed = () => [...sidebar().querySelectorAll("[data-session-item] button[aria-describedby]")].map((b) => b.textContent);
    expect(listed()).toEqual(["Claude 1", "api"]);

    act(() => {
      useProjectsStore.setState({ projects: [beta, alpha] });
    });
    await press("1", { altKey: true });

    expect(listed()).toEqual(["api", "Claude 1"]);
    expect(sidebarItem("api")).toHaveAttribute("aria-current", "true");
    expect(useProjectsStore.getState().activeProjectId).toBe(beta.id);
    expect(xtermOf("s-b").focus).toHaveBeenCalled();
  });

  it("lists the sessions under their project in the sidebar, below the active session's file tree", async () => {
    await renderWorkspace({
      projects: [alpha, beta],
      sessions: [session("s-a"), session("s-b", { tabOrder: 1, projectId: beta.id, name: "api" })],
    });

    const sections = within(sidebar()).getAllByRole("region").map((s) => s.getAttribute("aria-label"));
    expect(sections).toEqual(["Files", "Sessions"]);
    expect(within(sidebar()).getByRole("tree", { name: "Files" })).toBeInTheDocument();
    expect(within(sidebar()).getByRole("separator", { name: "Resize the files and sessions sections" })).toBeInTheDocument();
    const alphaGroup = within(sidebar()).getByRole("listitem", { name: "alpha" });
    const betaGroup = within(sidebar()).getByRole("listitem", { name: "beta" });
    expect(within(alphaGroup).getByRole("button", { name: "Claude 1" })).toBeInTheDocument();
    expect(within(betaGroup).getByRole("button", { name: "api" })).toBeInTheDocument();
    expect(within(alphaGroup).queryByRole("button", { name: "api" })).not.toBeInTheDocument();
  });

  it("remembers where the files and sessions sections were split", async () => {
    const { user } = await renderWorkspace();
    const handle = within(sidebar()).getByRole("separator", { name: "Resize the files and sessions sections" });

    handle.focus();
    await user.keyboard("{ArrowDown}");

    expect(handle).toHaveAttribute("aria-valuenow", "45");
    expect(usePanelLayoutStore.getState().sidebarSplit).toBe(0.45);
    expect(localStorage.getItem(PANEL_LAYOUT_STORAGE_KEY)).toContain('"sidebarSplit":0.45');
  });

  it("hiding the sidebar while its tree has the keyboard gives it back to the session's terminal", async () => {
    const { user } = await renderWorkspace();
    const term = xtermOf("s-a");
    within(sidebar()).getByRole("tree", { name: "Files" }).focus();
    term.focus.mockClear();

    await user.keyboard("{Control>}{Shift>}B{/Shift}{/Control}");

    expect(screen.queryByRole("complementary", { name: "Projects and sessions" })).not.toBeInTheDocument();
    expect(term.focus).toHaveBeenCalled();
    expect(within(statusBar()).getByRole("button", { name: "Show the sidebar" })).toBeInTheDocument();
  });

  it("hides and shows the side panel from the status bar, keeping its tab", async () => {
    const { user } = await renderWorkspace();
    const panel = screen.getByRole("complementary", { name: "Side panel" });
    await user.click(within(panel).getByRole("tab", { name: "Skills" }));

    await user.click(within(statusBar()).getByRole("button", { name: "Hide the side panel" }));
    expect(screen.queryByRole("complementary", { name: "Side panel" })).not.toBeInTheDocument();
    await user.click(within(statusBar()).getByRole("button", { name: "Show the side panel" }));

    expect(within(panel).getByRole("tab", { name: "Skills" })).toHaveAttribute("aria-selected", "true");
  });

  it("clicking a session of another project shows that project's grid", async () => {
    const { user } = await renderWorkspace({
      projects: [alpha, beta],
      sessions: [session("s-a"), session("s-b", { tabOrder: 1, projectId: beta.id, name: "api" })],
    });

    await user.click(sidebarItem("api"));

    expect(panes()).toEqual(["api"]);
    expect(useProjectsStore.getState().activeProjectId).toBe(beta.id);
    expect(xtermOf("s-a").webgl).toBe(false);
  });
});

describe("sessions in the sidebar", () => {
  /** The sessions as the sidebar lists them (by project, in order). */
  const items = () =>
    [...sidebar().querySelectorAll("[data-session-item] button[aria-describedby]")].map((b) => b.textContent);

  /** Drags one sidebar item onto another (jsdom does not hit-test: the pointer is over `over`). */
  function dragItem(name: string, over: string) {
    const target = sidebarItem(over).closest("li");
    Object.defineProperty(document, "elementFromPoint", { value: () => target, configurable: true });
    fireEvent.pointerDown(sidebarItem(name), { button: 0, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { clientX: 10, clientY: 80 });
    fireEvent.pointerUp(window, { clientX: 10, clientY: 80 });
    Reflect.deleteProperty(document, "elementFromPoint");
  }

  it("lists the open sessions by the names the backend gives, the first one active with its status", async () => {
    await renderWorkspace({ sessions: [...three(), session("s-d", { tabOrder: 3, name: "Claude 2" })] });

    expect(items()).toEqual(["Claude 1", "review", "Codex 1", "Claude 2"]);
    expect(sidebarItem("Claude 1")).toHaveAttribute("aria-current", "true");
    expect(sidebarItem("Claude 1")).toHaveAccessibleDescription("Running");
    expect(panes()).toEqual(["Claude 1"]);
    expect(fakeXterms).toHaveLength(4);
  });

  it("shows an empty main area with a way to start a session when there is none", async () => {
    const { user } = await renderWorkspace({ sessions: [] });

    expect(main()).toHaveTextContent("No session open");
    await user.click(within(main()).getByRole("button", { name: /New session/ }));
    expect(await screen.findByRole("dialog", { name: "New session" })).toBeInTheDocument();
  });

  it("double-click on an item renames it: the name follows in the pane, the terminal gets the keyboard back", async () => {
    const { user } = await renderWorkspace();

    await user.dblClick(sidebarItem("Claude 1"));
    const input = within(sidebar()).getByRole("textbox", { name: "New name for Claude 1" });
    expect(input).toHaveFocus();
    expect(input).toHaveValue("Claude 1");
    xtermOf("s-a").focus.mockClear();
    await user.keyboard("fix login{Enter}");
    await settle();

    expect(api.renameSession).toHaveBeenCalledWith("s-a", "fix login");
    expect(items()).toEqual(["fix login", "review", "Codex 1"]);
    expect(panes()).toEqual(["fix login"]);
    expect(xtermOf("s-a").focus).toHaveBeenCalled();
  });

  it("an item's close button closes that session only", async () => {
    const { user } = await renderWorkspace();

    await user.click(within(sidebar()).getByRole("button", { name: "Close Codex 1" }));
    await settle();

    expect(api.closeSession).toHaveBeenCalledWith("s-c");
    expect(items()).toEqual(["Claude 1", "review"]);
    expect(sidebarItem("Claude 1")).toHaveAttribute("aria-current", "true");
  });

  it("puts the sessions back when the backend refuses the new order", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.reorderSessions).mockRejectedValueOnce({ kind: "invalidInput", message: "raw" });
    await renderWorkspace();

    dragItem("Codex 1", "Claude 1");
    await settle();

    expect(items()).toEqual(["Claude 1", "review", "Codex 1"]);
  });

  it("does not reorder across projects", async () => {
    await renderWorkspace({
      projects: [alpha, beta],
      sessions: [session("s-a"), session("s-x", { tabOrder: 1, projectId: beta.id, name: "api" })],
    });

    dragItem("Claude 1", "api");
    await settle();

    expect(api.reorderSessions).not.toHaveBeenCalled();
  });

  it("a click without moving is not a drag", async () => {
    const { user } = await renderWorkspace();

    await user.click(sidebarItem("review"));

    expect(api.reorderSessions).not.toHaveBeenCalled();
    expect(panes()).toEqual(["review"]);
  });

  it("a dangerous session shows a red flag with its tooltip on its row, and on its pane header once shown", async () => {
    const { user } = await renderWorkspace({
      sessions: [
        session("s-a", { name: "careful" }),
        session("s-b", {
          name: "yolo",
          tabOrder: 1,
          launchOptions: { ...CLAUDE_DEFAULTS, permissionMode: "bypassPermissions" },
          dangerous: true,
        }),
      ],
    });

    const flags = () => within(sidebar()).queryAllByRole("img", { name: "Dangerous mode" });
    expect(flags()).toHaveLength(1);
    expect(flags()[0]?.closest("li")).toHaveAttribute("data-session-id", "s-b");
    expect(flags()[0]).toHaveAttribute("title", "Dangerous mode: the agent acts without asking you or outside a sandbox.");
    expect(within(main()).queryByRole("img", { name: "Dangerous mode" })).not.toBeInTheDocument();

    await user.click(sidebarItem("yolo"));

    expect(within(main()).getByRole("img", { name: "Dangerous mode" })).toBeInTheDocument();
  });

  it("the status bar follows the active session into its worktree", async () => {
    vi.mocked(api.sessionLocation).mockResolvedValue({ cwd: alpha.root, branch: "main", source: { kind: "launched" }, since: null });
    await renderWorkspace({ sessions: [session("s-a")] });
    expect(within(statusBar()).getByLabelText("Branch: main")).toBeInTheDocument();

    emit({
      change: "locationChanged",
      sessionId: "s-a",
      cwd: "/work/alpha/.worktrees/feat",
      branch: "feat",
      source: { kind: "agent", tool: "EnterWorktree" },
      since: null,
    });
    await settle();

    expect(within(statusBar()).getByLabelText("Branch: feat")).toBeInTheDocument();
    expect(within(statusBar()).getByLabelText("Folder: /work/alpha/.worktrees/feat")).toBeInTheDocument();
  });
});

describe("dropping a session on a pane (layout API)", () => {
  it("on the right edge splits side by side; the new pane shows it and has the focus", async () => {
    await renderWorkspace();

    await run(() => {
      dropSession("s-b", paneOf("s-a"), "right");
    });

    expect(panes()).toEqual(["Claude 1", "review"]);
    expect(focusedPaneId()).toBe(paneOf("s-b"));
    expect(xtermOf("s-b").focus).toHaveBeenCalled();
    expect(xtermOf("s-a").webgl).toBe(true);
  });

  it("on the bottom edge stacks them; on the top edge the new one goes above", async () => {
    await renderWorkspace();

    await run(() => {
      dropSession("s-b", paneOf("s-a"), "bottom");
    });
    await run(() => {
      dropSession("s-c", paneOf("s-a"), "top");
    });

    expect(panes()).toEqual(["Codex 1", "Claude 1", "review"]);
  });

  it("in the middle the pane shows it instead", async () => {
    await renderWorkspace();

    await run(() => {
      dropSession("s-c", paneOf("s-a"), "center");
    });

    expect(panes()).toEqual(["Codex 1"]);
    expect(xtermOf("s-c").focus).toHaveBeenCalled();
  });

  it("a session already shown is never shown twice: its pane takes the focus instead", async () => {
    await renderWorkspace();
    await run(() => {
      dropSession("s-b", paneOf("s-a"), "right");
    });
    const reviewPane = paneOf("s-b");

    await run(() => {
      dropSession("s-b", paneOf("s-a"), "center");
    });
    await run(() => {
      dropSession("s-b", paneOf("s-a"), "left");
    });

    expect(contents()).toEqual(["s-a", "s-b"]);
    expect(paneOf("s-b")).toBe(reviewPane);
    expect(focusedPaneId()).toBe(reviewPane);
  });

  it("a session of another project does not drop on this grid", async () => {
    await renderWorkspace({
      projects: [alpha, beta],
      sessions: [session("s-a"), session("s-x", { tabOrder: 1, projectId: beta.id })],
    });

    let taken = true;
    await run(() => {
      taken = dropSession("s-x", paneOf("s-a"), "right");
    });

    expect(taken).toBe(false);
    expect(contents()).toEqual(["s-a"]);
  });

  it("splits by the edge nearest to the pointer, the middle replaces", () => {
    const rect = { left: 0, top: 0, width: 400, height: 200 };
    expect(dropZoneAt(rect, 20, 100)).toBe("left");
    expect(dropZoneAt(rect, 390, 100)).toBe("right");
    expect(dropZoneAt(rect, 200, 10)).toBe("top");
    expect(dropZoneAt(rect, 200, 195)).toBe("bottom");
    expect(dropZoneAt(rect, 200, 100)).toBe("center");
  });
});

describe("moving, swapping and closing panes", () => {
  it("keeps each xterm instance across moves and swaps: re-parented, never recreated", async () => {
    await renderWorkspace();
    await run(() => {
      dropSession("s-b", paneOf("s-a"), "right");
    });
    const a = xtermOf("s-a");
    const b = xtermOf("s-b");

    await run(() => {
      swapPanes(paneOf("s-a"), paneOf("s-b"));
    });

    expect(panes()).toEqual(["review", "Claude 1"]);
    expect(xtermOf("s-a")).toBe(a);
    expect(xtermOf("s-b")).toBe(b);
    expect(fakeXterms).toHaveLength(3);
    for (const x of [a, b]) {
      expect(x.open).toHaveBeenCalledTimes(1);
      expect(x.dispose).not.toHaveBeenCalled();
    }
    const paneA = screen.getByRole("region", { name: "Claude 1" });
    expect(paneA).toContainElement(a.parent);
  });

  it("closing a pane never closes its session: it stays in the sidebar and comes back as it was", async () => {
    const { user } = await renderWorkspace();
    await run(() => {
      dropSession("s-b", paneOf("s-a"), "right");
    });
    const b = xtermOf("s-b");

    await user.click(within(main()).getByRole("button", { name: "Close the pane of review" }));

    expect(api.closeSession).not.toHaveBeenCalled();
    expect(panes()).toEqual(["Claude 1"]);
    expect(sidebarItem("review")).toBeInTheDocument();
    expect(b.dispose).not.toHaveBeenCalled();
    expect(xtermOf("s-a").focus).toHaveBeenCalled();

    await user.click(sidebarItem("review"));
    expect(xtermOf("s-b")).toBe(b);
  });

  it("closing the last pane leaves the way to start a session; the session is still open", async () => {
    await renderWorkspace();

    await run(() => {
      closePane();
    });

    expect(panes()).toEqual([]);
    expect(main()).toHaveTextContent("No session open");
    expect(useSessionsStore.getState().sessions).toHaveLength(3);
  });

  it("a closed session's pane goes when it is not the focused one; its xterm is disposed", async () => {
    await renderWorkspace();
    await run(() => {
      dropSession("s-b", paneOf("s-a"), "right");
    });
    const b = xtermOf("s-b");
    await run(() => {
      useSessionsStore.getState().activate("s-a");
    });

    emit({ change: "closed", sessionId: "s-b", projectId: alpha.id });
    await settle();

    expect(panes()).toEqual(["Claude 1"]);
    expect(b.dispose).toHaveBeenCalled();
    expect(focusedPaneId()).toBe(paneOf("s-a"));
  });

  it("the focused pane of a closed session shows the session that takes over, if not shown already", async () => {
    await renderWorkspace();
    await run(() => {
      dropSession("s-b", paneOf("s-a"), "right");
    });

    emit({ change: "closed", sessionId: "s-b", projectId: alpha.id });
    await settle();

    expect(panes()).toEqual(["Claude 1", "Codex 1"]);
    expect(xtermOf("s-c").focus).toHaveBeenCalled();
  });

  it("closing the session of the only pane shows the next one of the project there", async () => {
    await renderWorkspace();

    await press("W", ctrlShift);

    expect(api.closeSession).toHaveBeenCalledWith("s-a");
    expect(panes()).toEqual(["review"]);
    expect(xtermOf("s-b").focus).toHaveBeenCalled();
  });
});

describe("pane shortcuts", () => {
  it("Ctrl+Shift+E splits right with the next session not shown; Ctrl+Shift+D splits down", async () => {
    await renderWorkspace();

    await press("E", splitRight);
    expect(panes()).toEqual(["Claude 1", "review"]);
    expect(xtermOf("s-b").focus).toHaveBeenCalled();

    await press("D", splitDown);
    expect(panes()).toEqual(["Claude 1", "review", "Codex 1"]);
    expect(focusedPaneId()).toBe(paneOf("s-c"));
  });

  it("a split with every session shown opens an empty pane that takes the keyboard", async () => {
    await renderWorkspace({ sessions: [session("s-a")] });

    await press("E", splitRight);

    expect(panes()).toEqual(["Claude 1", "Empty pane"]);
    expect(screen.getByRole("region", { name: "Empty pane" })).toContainElement(document.activeElement as HTMLElement);
    expect(useSessionsStore.getState().activeId).toBeNull();
    expect(screen.getByText("Pick a session in the sidebar or drag one here.")).toBeInTheDocument();
  });

  it("works from inside the terminal: its key handler lets the pane shortcuts out", async () => {
    await renderWorkspace();

    act(() => {
      expect(xtermOf("s-a").keyHandler?.(keydown("E", splitRight))).toBe(false);
    });
    await settle();

    expect(panes()).toEqual(["Claude 1", "review"]);
  });

  it("Ctrl+Shift+Arrow focuses the pane in that direction and its terminal", async () => {
    await renderWorkspace();
    await press("E", splitRight);
    // jsdom does not lay out: place the panes side by side.
    const boxes: Record<string, DOMRect> = {
      "s-a": new DOMRect(0, 0, 400, 300),
      "s-b": new DOMRect(400, 0, 400, 300),
    };
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
      const id = this.querySelector<HTMLElement>("[data-session-pane]")?.dataset.sessionPane;
      return (id ? boxes[id] : undefined) ?? new DOMRect(0, 0, 0, 0);
    });
    xtermOf("s-a").focus.mockClear();

    await press("ArrowLeft", ctrlShift);
    expect(focusedPaneId()).toBe(paneOf("s-a"));
    expect(xtermOf("s-a").focus).toHaveBeenCalled();

    await press("ArrowRight", ctrlShift);
    expect(focusedPaneId()).toBe(paneOf("s-b"));
    await press("ArrowUp", ctrlShift);
    expect(focusedPaneId()).toBe(paneOf("s-b"));
  });

  it("Ctrl+Shift+X closes the focused pane, never the session", async () => {
    await renderWorkspace();
    await press("E", splitRight);

    await press("X", ctrlShift);

    expect(panes()).toEqual(["Claude 1"]);
    expect(api.closeSession).not.toHaveBeenCalled();
  });

  it("Alt+N shows session N in the focused pane, or focuses the pane already showing it", async () => {
    await renderWorkspace();
    await press("E", splitRight); // [Claude 1 | review], review focused

    await press("3", { altKey: true });
    expect(panes()).toEqual(["Claude 1", "Codex 1"]);

    await press("1", { altKey: true });
    expect(panes()).toEqual(["Claude 1", "Codex 1"]);
    expect(focusedPaneId()).toBe(paneOf("s-a"));
  });

  it("Ctrl+Shift+T opens the new session in the focused pane", async () => {
    vi.mocked(api.createSession).mockImplementation((request) =>
      Promise.resolve(session("s-new", { projectId: request.projectId, tabOrder: 9, name: "fresh" })),
    );
    const { user } = await renderWorkspace();
    await press("E", splitRight);

    await press("T", ctrlShift);
    await user.keyboard("{Enter}");
    await settle();

    expect(panes()).toEqual(["Claude 1", "fresh"]);
    expect(xtermOf("s-new").focus).toHaveBeenCalled();
    const group = within(sidebar()).getByRole("listitem", { name: "alpha" });
    expect(within(group).getByRole("button", { name: "fresh" })).toHaveAttribute("aria-current", "true");
  });

  it("follows the user's bindings: an override moves the action, the old keys stay in the terminal", async () => {
    // Settings → Keyboard saved an override: the app reads it at startup.
    savedKeybindings({ "pane.splitRight": "Ctrl+Shift+Y" });
    await renderWorkspace();

    await press("E", splitRight);
    expect(panes()).toEqual(["Claude 1"]);
    expect(xtermOf("s-a").keyHandler?.(keydown("E", splitRight))).toBe(true);

    await press("Y", { ...ctrlShift, code: "KeyY" });
    expect(panes()).toEqual(["Claude 1", "review"]);
  });

  it("matches the split keys by physical key, whatever the layout produces", async () => {
    await renderWorkspace();

    await press("У", splitRight); // Cyrillic layout: the E key types У

    expect(panes()).toEqual(["Claude 1", "review"]);
  });

  it("shows the effective binding in the pane's close button tooltip", async () => {
    savedKeybindings({ "pane.close": "Ctrl+Shift+Q" });
    await renderWorkspace();

    expect(within(main()).getByRole("button", { name: "Close the pane of Claude 1" })).toHaveAttribute(
      "title",
      "Close the pane of Claude 1 (Ctrl+Shift+Q)",
    );
  });
});

describe("a subagent that waits for the user", () => {
  const ask = () => {
    const run = agentRun({ id: "a1", sessionId: "s-a", description: "Write the tests", status: { state: "waiting", since: 0 } });
    useAgentsStore.getState().apply({ change: "waiting", sessionId: "s-a", run });
    useInboxStore.setState({
      bySession: { "s-a": [pendingRequest({ id: "r", sessionId: "s-a", agentId: "a1", agentType: "Explore" })] },
    });
  };
  const bar = () => within(main()).queryByRole("region", { name: /^Request of/ });

  it("shows in its session's header and the status bar, and over its terminal, which keeps the keyboard", async () => {
    await renderWorkspace({ sessions: [session("s-a", { status: { state: "idle" } })] });
    const focused = document.activeElement;

    await run(ask);

    expect(within(main()).getByRole("button", { name: "Claude 1" })).toHaveAccessibleDescription("A subagent waits for you");
    expect(main().querySelector("[data-tone]")).toHaveAttribute("data-tone", "waiting");
    expect(within(statusBar()).getByRole("img", { name: "A subagent waits for you" })).toBeInTheDocument();
    expect(bar()).toHaveTextContent("asks for permission");
    expect(document.activeElement).toBe(focused);
  });

  it("is only over a session on screen: leaving the project takes it away, and back it starts its pause again", async () => {
    await renderWorkspace({
      projects: [alpha, beta],
      sessions: [session("s-a"), session("s-b", { tabOrder: 1, projectId: beta.id, name: "api" })],
    });
    await run(ask);
    await waitFor(() => {
      expect(bar()).not.toHaveAttribute("data-settling");
    });

    await run(() => {
      activateSession("s-b");
    });
    expect(bar()).not.toBeInTheDocument();

    await run(() => {
      activateSession("s-a");
    });
    expect(bar()).toHaveAttribute("data-settling");
  });
});

describe("maximizing a pane", () => {
  const maximized = () => usePaneMaximizeStore.getState().paneId;
  // The column stays in the grid (a `hidden` column would drop out of it and push the center into a
  // 0px track); the panel inside is what hides.
  const sidePanel = (side: "left" | "right") => document.querySelector(`[data-panel="${side}"] > [id]`);
  const column = (side: "left" | "right") => document.querySelector(`[data-panel="${side}"]`);

  it("Ctrl+Shift+Enter maximizes the focused pane, the side panels step aside; Esc restores, not a terminal's Esc", async () => {
    await renderWorkspace();
    await press("E", splitRight); // [Claude 1 | review], review focused

    await press("Enter", ctrlShift);

    expect(maximized()).toBe(paneOf("s-b"));
    expect(sidePanel("left")).toHaveAttribute("hidden");
    expect(sidePanel("right")).toHaveAttribute("hidden");
    expect(column("left")).not.toHaveAttribute("hidden");
    expect(column("right")).not.toHaveAttribute("hidden");
    expect(within(main()).getByRole("button", { name: "Restore the pane" })).toHaveAttribute("aria-pressed", "true");
    expect(xtermOf("s-b").focus).toHaveBeenCalled();

    // A terminal's Esc is the terminal's.
    const terminal = document.createElement("div");
    terminal.className = "xterm";
    main().append(terminal);
    act(() => {
      terminal.dispatchEvent(keydown("Escape"));
    });
    expect(maximized()).toBe(paneOf("s-b"));
    terminal.remove();

    await press("Escape");
    expect(maximized()).toBeNull();
    expect(sidePanel("left")).not.toHaveAttribute("hidden");
    expect(sidePanel("right")).not.toHaveAttribute("hidden");
    expect(panes()).toEqual(["Claude 1", "review"]);
  });

  it("each pane's header maximizes and restores it with the same button; the shortcut shows in its tooltip", async () => {
    const { user } = await renderWorkspace();
    await press("E", splitRight);
    const first = within(main()).getAllByRole("button", { name: "Maximize the pane" })[0];
    if (!first) throw new Error("no maximize button");
    expect(first).toHaveAttribute("title", "Maximize the pane (Ctrl+Shift+Enter)");

    await user.click(first);
    expect(maximized()).toBe(paneOf("s-a"));

    await user.click(within(main()).getByRole("button", { name: "Restore the pane" }));
    expect(maximized()).toBeNull();
  });

  it("restores when another project shows", async () => {
    await renderWorkspace({ projects: [alpha, beta], sessions: [...three(), session("s-x", { projectId: beta.id, cwd: beta.root })] });
    await press("Enter", ctrlShift);
    expect(maximized()).not.toBeNull();

    await run(() => {
      activateSession("s-x");
    });

    expect(maximized()).toBeNull();
  });
});

describe("the diff popped out", () => {
  const source = uncommittedDiff(changeSet(), fileChange("src/app.ts", "modified"));
  const showDiff = () => {
    useChangesStore.setState({
      diff: { source, status: "ready", left: { kind: "text", text: "a" }, right: { kind: "text", text: "b" }, error: null },
    });
  };

  it("moves to its own window: its pane goes, the window gets it and later diffs; closing the window closes the diff", async () => {
    const { user } = await renderWorkspace();
    await run(showDiff);
    expect(panes()).toContain("Diff of src/app.ts");
    let closed: () => void = () => undefined;
    vi.mocked(diffWindowApi.onDiffWindowClosed).mockImplementation((listener) => {
      closed = listener;
      return Promise.resolve(() => undefined);
    });

    await user.click(within(main()).getByRole("button", { name: "Open in a new window" }));
    await settle();

    expect(diffWindowApi.openDiffWindow).toHaveBeenCalledWith("Diff: src/app.ts");
    expect(useDiffWindowStore.getState().open).toBe(true);
    expect(panes()).toEqual(["Claude 1"]);
    const sent = vi.mocked(diffWindowApi.sendDiffWindowState).mock.lastCall?.[0];
    expect(sent).toMatchObject({ source, mode: "split" });
    expect(sent?.review?.session.id).toBe("s-a");
    expect(sent?.review?.subagent).toBeNull();

    // Another file's diff goes to the window, not to a pane.
    const other = uncommittedDiff(changeSet(), fileChange("src/other.ts", "added"));
    await run(() => {
      useChangesStore.setState({ diff: { source: other, status: "ready", left: null, right: null, error: null } });
    });
    expect(panes()).toEqual(["Claude 1"]);
    expect(diffWindowApi.sendDiffWindowState).toHaveBeenLastCalledWith(expect.objectContaining({ source: other }));

    await run(() => {
      closed();
    });
    expect(useDiffWindowStore.getState().open).toBe(false);
    expect(useChangesStore.getState().diff).toBeNull();
    expect(panes()).toEqual(["Claude 1"]);
  });

  it("stays in its pane when the window cannot open", async () => {
    vi.mocked(diffWindowApi.openDiffWindow).mockRejectedValueOnce(new Error("no"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    await renderWorkspace();
    await run(showDiff);

    await act(async () => {
      await popOutDiff();
    });
    await settle();

    expect(useDiffWindowStore.getState().open).toBe(false);
    expect(panes()).toContain("Diff of src/app.ts");
    expect(screen.getByText("The diff could not open in a new window.")).toBeInTheDocument();
  });
});

describe("rename, resize, reorder", () => {
  it("double-click on a pane header renames in place; the name follows in the sidebar", async () => {
    vi.mocked(api.renameSession).mockImplementation((id, name) => Promise.resolve(session(id, { name })));
    const { user } = await renderWorkspace();

    await user.dblClick(within(main()).getByRole("button", { name: "Claude 1" }));
    expect(within(main()).getByRole("textbox", { name: "New name for Claude 1" })).toHaveFocus();
    await user.keyboard("fix login{Enter}");
    await settle();

    expect(panes()).toEqual(["fix login"]);
    expect(sidebarItem("fix login")).toBeInTheDocument();
  });

  it("F2 renames the active session in its pane header; a session not shown renames in the sidebar", async () => {
    const { user } = await renderWorkspace();

    await press("F2");
    expect(within(main()).getByRole("textbox", { name: "New name for Claude 1" })).toBeInTheDocument();
    await user.keyboard("{Escape}");

    await user.dblClick(sidebarItem("review"));
    expect(within(sidebar()).getByRole("textbox", { name: "New name for review" })).toBeInTheDocument();
  });

  it("refits and resizes the PTY when a pane changes size (debounced)", async () => {
    await renderWorkspace();
    const term = xtermOf("s-a");
    vi.mocked(terminalsApi.resizeTerminal).mockClear();
    term.nextSize = { cols: 120, rows: 40 };

    act(() => {
      triggerResize();
      triggerResize();
    });
    expect(terminalsApi.resizeTerminal).not.toHaveBeenCalled();
    await act(() => new Promise((resolve) => setTimeout(resolve, 80)));

    expect(vi.mocked(terminalsApi.resizeTerminal).mock.calls).toEqual([["t-s-a", 120, 40]]);
  });

  it("dragging a session onto another one of its project reorders them", async () => {
    vi.mocked(api.reorderSessions).mockImplementation((ids) =>
      Promise.resolve(ids.map((id, tabOrder) => session(id, { tabOrder }))),
    );
    await renderWorkspace();
    const target = sidebarItem("Codex 1").closest("li");
    // jsdom does not hit-test: the pointer is over Codex 1's item.
    Object.defineProperty(document, "elementFromPoint", { value: () => target, configurable: true });

    fireEvent.pointerDown(sidebarItem("Claude 1"), { button: 0, clientX: 10, clientY: 10 });
    fireEvent.pointerMove(window, { clientX: 10, clientY: 60 });
    fireEvent.pointerUp(window, { clientX: 10, clientY: 60 });
    await settle();

    expect(api.reorderSessions).toHaveBeenCalledWith(["s-b", "s-c", "s-a"]);
    const names = within(within(sidebar()).getByRole("list", { name: "Sessions of alpha" }))
      .getAllByRole("listitem")
      .map((item) => within(item).getAllByRole("button")[0]?.textContent);
    expect(names).toEqual(["review", "Codex 1", "Claude 1"]);
  });
});

describe("layout per project, saved and restored", () => {
  async function restart(sessions: SessionView[]) {
    // As after a reload: fresh stores and pool, the same storage.
    resetStores();
    resetPaneGrids();
    resetTerminalPool();
    resetShortcutHandlers();
    fakeXterms.length = 0;
    return renderWorkspace({ sessions });
  }

  it("restores the arrangement and what each pane showed", async () => {
    const { view } = await renderWorkspace();
    await run(() => {
      dropSession("s-c", paneOf("s-a"), "right");
    });
    await run(() => {
      dropSession("s-b", paneOf("s-c"), "bottom");
    });
    expect(panes()).toEqual(["Claude 1", "Codex 1", "review"]);
    view.unmount();

    await restart(three());

    expect(panes()).toEqual(["Claude 1", "Codex 1", "review"]);
    expect(focusedPaneId()).toBe(paneOf("s-b"));
    expect(xtermOf("s-b").focus).toHaveBeenCalled();
  });

  it("panes of sessions that are gone come back empty", async () => {
    const { view } = await renderWorkspace();
    await run(() => {
      dropSession("s-b", paneOf("s-a"), "right");
    });
    view.unmount();

    await restart([session("s-a")]);

    expect(panes()).toEqual(["Claude 1", "Empty pane"]);
  });

  it("each project keeps its own arrangement", async () => {
    const { user } = await renderWorkspace({
      projects: [alpha, beta],
      sessions: [
        session("s-a"),
        session("s-b", { tabOrder: 1, name: "review" }),
        session("s-x", { tabOrder: 2, projectId: beta.id, name: "api" }),
      ],
    });
    await run(() => {
      dropSession("s-b", paneOf("s-a"), "right");
    });

    await user.click(sidebarItem("api"));
    expect(panes()).toEqual(["api"]);
    await user.click(sidebarItem("Claude 1"));
    expect(panes()).toEqual(["Claude 1", "review"]);

    expect(localStorage.getItem(`tack-ide.paneLayout.${alpha.root}`)).toContain("s-b");
    expect(localStorage.getItem(`tack-ide.paneLayout.${beta.root}`)).toContain("s-x");
  });

  it("closing a project keeps its saved arrangement for when it opens again", async () => {
    const { user } = await renderWorkspace({ projects: [alpha, beta], sessions: three() });
    await run(() => {
      dropSession("s-b", paneOf("s-a"), "right");
    });
    const saved = localStorage.getItem(`tack-ide.paneLayout.${alpha.root}`);

    await user.click(within(sidebar()).getByRole("button", { name: "Close project alpha" }));
    await settle();

    expect(localStorage.getItem(`tack-ide.paneLayout.${alpha.root}`)).toBe(saved);
  });

  it("restores a layout saved by the earlier grid unchanged: its diff goes, a gone session's pane empties, unmaximized", async () => {
    const key = `tack-ide.paneLayout.${alpha.root}`;
    localStorage.setItem(key, SAVED_LAYOUT_V1.stored);
    const [first, second, gone, fourth, empty] = SAVED_LAYOUT_V1.panes.map(([paneId]) => paneId);

    await renderWorkspace({
      sessions: [session("s-a"), session("s-c", { tabOrder: 2, name: "Codex 1" }), session("s-d", { tabOrder: 3, name: "docs" })],
    });

    expect(panes()).toEqual(["Claude 1", "Codex 1", "Empty pane", "docs", "Empty pane"]);
    expect(paneContents(alpha.id)).toEqual([
      { paneId: first, sessionId: "s-a" },
      { paneId: second, sessionId: "s-c" },
      { paneId: gone, sessionId: null },
      { paneId: fourth, sessionId: "s-d" },
      { paneId: empty, sessionId: null },
    ]);
    // The restored focus fell on the emptied pane: the active session shows where it is.
    expect(focusedPaneId()).toBe(first);
    expect(useSessionsStore.getState().activeId).toBe("s-a");
    expect(usePaneMaximizeStore.getState().paneId).toBeNull();
    // Saved again in the same shape: no diff, the gone session's pane empty.
    const saved = localStorage.getItem(key) ?? "";
    expect(saved).not.toContain("diff:changes");
    expect(saved).not.toContain('"s-b"');
    expect(saved).not.toContain("maximizedNode");
    expect(saved).toContain(SAVED_LAYOUT_V1.panes[4][1]);
  });

  it("arranges the panes as a layout given through the layout's port says, and answers the session it focuses", async () => {
    // A restored session set's arrangement: Codex 1 and review side by side, review focused.
    const leaf = (sessionId: string, pane: string) => ({
      type: "leaf",
      data: { views: [sessionId], activeView: sessionId, id: pane },
      size: 400,
    });
    const layout = {
      grid: { root: { type: "branch", data: [leaf("s-c", "set-pane-0"), leaf("s-b", "set-pane-1")], size: 600 }, width: 800, height: 600, orientation: "HORIZONTAL" },
      panels: {
        "s-c": { id: "s-c", contentComponent: "session", title: "s-c" },
        "s-b": { id: "s-b", contentComponent: "session", title: "s-b" },
      },
      activeGroup: "set-pane-1",
    };
    await renderWorkspace();

    let focused: string | null = null;
    await run(() => {
      focused = applyPaneLayout(alpha.id, layout);
    });

    expect(panes()).toEqual(["Codex 1", "review"]);
    expect(focused).toBe("s-b");
    expect(JSON.parse(paneLayoutJson(alpha.id)) as unknown).toMatchObject({ panels: { "s-c": {}, "s-b": {} } });
  });

  it("with no workspace mounted, the layout's port reads and writes the arrangement saved for the project's root", () => {
    useProjectsStore.setState({ projects: [alpha] });
    const key = `tack-ide.paneLayout.${alpha.root}`;
    const stop = registerSavedPaneLayouts();
    try {
      localStorage.setItem(key, SAVED_LAYOUT_V1.stored);
      expect(JSON.parse(paneLayoutJson(alpha.id)) as unknown).toEqual(SAVED_LAYOUT_V1.value);
      expect(paneLayoutJson("unknown-project")).toBe("null");

      const layout = { grid: { root: { type: "branch", data: [], size: 0 }, width: 0, height: 0, orientation: "HORIZONTAL" }, panels: {} };
      expect(applyPaneLayout(alpha.id, layout)).toBeNull();
      expect(JSON.parse(paneLayoutJson(alpha.id)) as unknown).toEqual(layout);
    } finally {
      stop();
    }
  });

  it("ignores a saved layout it cannot read", async () => {
    localStorage.setItem(`tack-ide.paneLayout.${alpha.root}`, "{not json");

    await renderWorkspace();

    expect(panes()).toEqual(["Claude 1"]);
  });
});

describe("Spanish", () => {
  it("names the panes' actions in Spanish", async () => {
    await i18n.changeLanguage("es");
    await renderWorkspace();

    expect(within(main()).getByRole("button", { name: "Cerrar el panel de Claude 1" })).toBeInTheDocument();
    const aside = screen.getByRole("complementary", { name: "Proyectos y sesiones" });
    expect(within(aside).getByRole("region", { name: "Archivos" })).toBeInTheDocument();
    expect(within(aside).getByRole("region", { name: "Sesiones" })).toBeInTheDocument();

    await press("E", splitRight);
    await press("E", splitRight);
    await press("D", splitDown);
    expect(panes()).toEqual(["Claude 1", "review", "Codex 1", "Panel vacío"]);
  });
});
