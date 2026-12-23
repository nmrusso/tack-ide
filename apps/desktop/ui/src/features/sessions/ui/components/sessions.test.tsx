import { act, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ProjectView, ProviderView } from "@/bindings";
import { installFakePaneGrid, FakePaneGrid } from "@/features/layout/testing";
import { ProjectList, useProjects, useProjectsStore } from "@/features/projects";
import { alpha, beta, resetProjectsApiFake, seedOpenProjects } from "@/features/projects/testing";
import { useProvidersStore } from "@/features/providers";
import * as api from "@/features/sessions/adapters/sessionsApi";
import type { SessionView } from "@/features/sessions/domain/types";
import {
  emitSessionChange as emit,
  resetSessionsApiFake,
  seedOpenSessions,
  sessionOutput,
} from "@/features/sessions/adapters/sessionsApi.fake";
import { CLAUDE, CODEX, CODEX_MISSING, session, three } from "@/features/sessions/domain/sessions.fixtures";
import { sidebarOrder } from "@/features/sessions/domain/sidebarOrder";
import { i18n } from "@/shared/i18n";
import { onSessionClosed } from "@/shared/lib/sessionClosed";
import { resetShortcutHandlers, useShortcutDispatcher } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { renderApp } from "@/shared/testing/renderApp";
import { resetStores } from "@/shared/testing/resetStores";
import { keydown, press, settle } from "@/shared/testing/settle";
import { fakeXterms, resetTerminalPool, resetTerminalsApiFake, type FakeXterm } from "@/features/terminals/testing";
import { activateSession } from "../actions/workContextActions";
import { createSession, focusAfterMenu, openNewSessionDialog, reorderSessions } from "../actions/sessionActions";
import { useSessionLabel } from "../hooks/useSessionLabel";
import { useSessions } from "../hooks/useSessions";
import { useSessionsStore } from "../stores/sessionsStore";
import { useSessionsUiStore } from "../stores/sessionsUiStore";
import { NewSessionDialog } from "./NewSessionDialog";
import { NewSessionInProjectButton, ProjectSessionMenuItems } from "./ProjectSessionActions";
import { SessionPane } from "./SessionPane";
import { SessionRenameInput } from "./SessionRenameInput";

/**
 * The sessions feature at its own boundary: its wiring (`useSessions`), the new-session dialog, a
 * pane per open session (in the layout's fake grid, all shown at once), the inline rename and the
 * projects' session actions, over faked adapters. The sidebar and the pane grid are the
 * workbench's (`workbench/ui/components/workspace.test.tsx`).
 */

vi.mock("@/bindings", async () =>
  (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
);
vi.mock("@/features/terminals/adapters/terminalsApi", async (importOriginal) =>
  (await import("@/features/terminals/adapters/terminalsApi.fake")).mockTerminalsApi(importOriginal),
);
vi.mock("@/features/providers/adapters/providersApi", async (importOriginal) => vi.mockObject(await importOriginal()));
vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const providersApi = await vi.importMock<typeof import("@/features/providers/adapters/providersApi")>("@/features/providers/adapters/providersApi");
const terminalsApi = await vi.importMock<typeof import("@/features/terminals/adapters/terminalsApi")>("@/features/terminals/adapters/terminalsApi");

/** Each open project's grid (faked), showing every open session of it in its pane. */
function Panes() {
  const projects = useProjectsStore((s) => s.projects);
  const sessions = useSessionsStore((s) => s.sessions);
  return projects.map((project) => (
    <FakePaneGrid
      key={project.id}
      projectId={project.id}
      sessions={sessions.filter((open) => open.projectId === project.id).map((open) => open.id)}
      SessionPane={SessionPane}
    />
  ));
}

/** Claude, not installed. */
const CLAUDE_MISSING: ProviderView = { ...CODEX_MISSING, kind: "claude" };

/** What a session's pane is named (the pane sets its title; the grid names the pane after it). */
const titleOf = (sessionId: string) =>
  document.querySelector(`[data-panel-id="${sessionId}"]`)?.getAttribute("aria-label") ?? undefined;

/** The inline rename, as the sidebar and the pane header show it. */
function Rename({ session: renamed }: { session: SessionView }) {
  return <SessionRenameInput session={renamed} label={useSessionLabel(renamed)} />;
}

/** The sessions feature as the composition root and the workbench mount it (the grid faked). */
function Sessions() {
  useShortcutDispatcher();
  useProjects();
  useSessions();
  const sessions = useSessionsStore((s) => s.sessions);
  const renamingId = useSessionsUiStore((s) => s.renamingId);
  return (
    <>
      <ProjectList
        renderActions={(project) => <NewSessionInProjectButton project={project} />}
        renderMenuItems={(project) => <ProjectSessionMenuItems project={project} />}
        onMenuClosed={focusAfterMenu}
      />
      {sessions.map((open) => renamingId === open.id && <Rename key={open.id} session={open} />)}
      <Panes />
      <NewSessionDialog />
    </>
  );
}

async function openApp(open: { projects?: ProjectView[]; sessions?: SessionView[] } = {}) {
  seedOpenProjects(open.projects ?? [alpha]);
  seedOpenSessions(open.sessions ?? []);
  return (await renderApp(Sessions)).user;
}

/** The app's alert saying `text`. */
const alert = (text: string) => screen.getAllByRole("alert").find((a) => a.textContent.includes(text));
/** The open sessions by the names their panes show, in sidebar order (by project, then tab order). */
const names = () =>
  sidebarOrder(useSessionsStore.getState().sessions, useProjectsStore.getState().projects).map((s) => titleOf(s.id));
/** The active session's id. */
const activeId = () => useSessionsStore.getState().activeId;
/** What the active session's pane is named. */
const shown = () => titleOf(activeId() ?? "");

/** The xterm of a session (the pool tags its element with the session id). */
function xtermOf(sessionId: string): FakeXterm {
  const found = fakeXterms.find((x) => x.parent?.dataset.terminalKey === sessionId);
  if (!found) throw new Error(`no xterm shown for ${sessionId}`);
  return found;
}

beforeEach(() => {
  localStorage.clear();
  resetStores();
  resetTerminalPool();
  resetTerminalsApiFake();
  resetProjectsApiFake();
  resetSessionsApiFake();
  resetShortcutHandlers();
  fakeXterms.length = 0;
  installFakePaneGrid();
  installFakeResizeObserver();

  vi.mocked(providersApi.listProviders).mockResolvedValue([CLAUDE, CODEX_MISSING]);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("the open sessions", () => {
  it("running since before the page was reloaded get their output again, at the size shown here", async () => {
    await openApp({
      sessions: [
        session("s-a", { terminalId: "t-a" }),
        session("s-b", { tabOrder: 1, terminalId: null, status: { state: "exited", code: 0 } }),
      ],
    });

    expect(vi.mocked(api.attachSessionOutput).mock.calls.map(([id]) => id)).toEqual(["s-a"]);
    sessionOutput("s-a", "what it printed before");
    expect(xtermOf("s-a").written()).toContain("what it printed before");
    expect(terminalsApi.resizeTerminal).toHaveBeenCalledWith("t-a", 80, 24);
    xtermOf("s-a").type("y");
    await settle();
    expect(terminalsApi.writeTerminal).toHaveBeenCalledWith("t-a", "y");
  });

  it("started by this page keep the output they have", async () => {
    let answer: (created: SessionView) => void = () => undefined;
    let listed: (open: SessionView[]) => void = () => undefined;
    vi.mocked(api.createSession).mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
    vi.mocked(api.listOpenSessions).mockReturnValueOnce(new Promise((resolve) => (listed = resolve)));
    await openApp();
    const created = session("s-new", { terminalId: "t-new" });

    const creating = createSession({ projectId: alpha.id, provider: "claude" });
    const print = vi.mocked(api.createSession).mock.calls[0]?.[1];
    print?.(new TextEncoder().encode("from the start"), () => undefined);
    await act(async () => {
      // Listed while its create call is still on its way back.
      listed([created]);
      await Promise.resolve();
      answer(created);
      await creating;
    });
    await settle();

    expect(api.attachSessionOutput).not.toHaveBeenCalled();
    expect(xtermOf("s-new").written()).toContain("from the start");
  });

  it("are loaded with the names the backend gives, in sidebar order, the first one active, every one with its xterm", async () => {
    await openApp({ sessions: [...three(), session("s-d", { tabOrder: 3, name: "Claude 2" })] });

    expect(names()).toEqual(["Claude 1", "review", "Codex 1", "Claude 2"]);
    expect(activeId()).toBe("s-a");
    expect(xtermOf("s-a").focus).toHaveBeenCalled();
    expect(fakeXterms).toHaveLength(4);
  });

  it("are ordered by project, then by tab order", async () => {
    await openApp({
      projects: [alpha, beta],
      sessions: [session("s-b", { tabOrder: 0, projectId: beta.id, name: "api" }), session("s-a", { tabOrder: 1 })],
    });

    expect(names()).toEqual(["Claude 1", "api"]);
  });
});

describe("new-session dialog (S8)", () => {
  it("opens with Ctrl+Shift+T: providers with their versions, unavailable ones disabled with the reason", async () => {
    await openApp();

    await press("T", { ctrlKey: true, shiftKey: true });

    const dialog = screen.getByRole("dialog", { name: "New session" });
    const claude = within(dialog).getByRole("radio", { name: "Claude" });
    const codex = within(dialog).getByRole("radio", { name: "Codex" });
    expect(claude).toBeChecked();
    expect(claude).toBeEnabled();
    expect(claude).toHaveAccessibleDescription("2.1.346 (Claude Code)");
    expect(codex).toBeDisabled();
    expect(codex).toHaveAccessibleDescription("Not installed");
    expect(within(dialog).getByRole("combobox", { name: "Project" })).toHaveTextContent(alpha.name);
    expect(claude).toHaveFocus();
    expect(within(dialog).queryByRole("textbox", { name: "Name" })).not.toBeInTheDocument();
  });

  it("opened from a project, names it in the title instead of asking, and creates the session there (S17)", async () => {
    const user = await openApp({ projects: [alpha, beta] });

    await user.click(screen.getByRole("button", { name: "New session in beta" }));
    await settle();

    const dialog = screen.getByRole("dialog", { name: "New session in beta" });
    expect(within(dialog).queryByRole("combobox", { name: "Project" })).not.toBeInTheDocument();
    expect(within(dialog).getByRole("radio", { name: "Claude" })).toHaveFocus();
    await user.keyboard("{Enter}");
    await settle();

    expect(api.createSession).toHaveBeenCalledWith(
      expect.objectContaining({ projectId: beta.id, name: null }),
      expect.any(Function),
    );
  });

  it("asks for the project when the one it opened for is no longer open, and still says why it opened", async () => {
    await openApp({ projects: [alpha, beta] });

    act(() => {
      openNewSessionDialog("p-gone", { kind: "projectNotOpen", message: "raw" });
    });
    await settle();

    const dialog = screen.getByRole("dialog", { name: "New session" });
    expect(within(dialog).getByRole("combobox", { name: "Project" })).toHaveTextContent(alpha.name);
    expect(within(dialog).getByRole("alert")).toHaveTextContent("That project is no longer open.");
  });

  describe("the keyboard as it opens", () => {
    /** Opens the dialog with the providers still being detected; the answer comes with `detected`. */
    async function openDetecting() {
      const user = await openApp();
      let detected: (providers: ProviderView[]) => void = () => undefined;
      vi.mocked(providersApi.listProviders).mockReturnValueOnce(new Promise((resolve) => (detected = resolve)));
      useProvidersStore.setState({ providers: null });
      await press("T", { ctrlKey: true, shiftKey: true });
      return {
        user,
        dialog: screen.getByRole("dialog", { name: "New session" }),
        detected: async (providers: ProviderView[]) => {
          detected(providers);
          await settle();
        },
      };
    }

    it("waits in the dialog while the providers are detected, then goes to the chosen one: Enter creates", async () => {
      const { user, dialog, detected } = await openDetecting();
      expect(within(dialog).getByRole("status")).toHaveTextContent("Detecting installed CLIs…");
      expect(dialog).toHaveFocus();
      await user.keyboard("{Enter}");
      expect(api.createSession).not.toHaveBeenCalled();

      await detected([CODEX_MISSING, CLAUDE]);
      expect(within(dialog).getByRole("radio", { name: "Claude" })).toHaveFocus();
      await user.keyboard("{Enter}");
      await settle();
      expect(api.createSession).toHaveBeenCalledOnce();
    });

    it("stays where the user took it meanwhile", async () => {
      const { user, dialog, detected } = await openDetecting();
      await user.tab();
      const project = within(dialog).getByRole("combobox", { name: "Project" });
      expect(project).toHaveFocus();

      await detected([CLAUDE]);
      expect(project).toHaveFocus();
    });

    it("moves to the provider chosen instead when the focused one turns out to be unavailable", async () => {
      const user = await openApp();
      let detected: (providers: ProviderView[]) => void = () => undefined;
      vi.mocked(providersApi.listProviders).mockReturnValueOnce(new Promise((resolve) => (detected = resolve)));
      useProvidersStore.setState({ providers: [CLAUDE, CODEX] });
      await press("T", { ctrlKey: true, shiftKey: true });
      expect(screen.getByRole("radio", { name: "Claude" })).toHaveFocus();

      detected([CLAUDE_MISSING, CODEX]);
      await settle();
      expect(screen.getByRole("radio", { name: "Codex" })).toHaveFocus();
      await user.keyboard("{Enter}");
      await settle();
      expect(api.createSession).toHaveBeenCalledWith(expect.objectContaining({ provider: "codex" }), expect.any(Function));
    });

    it("stays in the dialog when no provider can start", async () => {
      vi.mocked(providersApi.listProviders).mockResolvedValue([CLAUDE_MISSING, CODEX_MISSING]);
      await openApp();
      await press("T", { ctrlKey: true, shiftKey: true });

      expect(screen.getByRole("dialog", { name: "New session" })).toHaveFocus();
    });
  });

  it("says next to a provider that its CLI version is untested, and still lets it start", async () => {
    vi.mocked(providersApi.listProviders).mockResolvedValue([
      {
        kind: "claude",
        status: { state: "available", binaryPath: "/usr/bin/claude", version: "2.2.0 (Claude Code)" },
        cliCompatibility: { state: "untested", version: "2.2.0", testedRange: "2.1.x" },
      },
      CODEX,
    ]);
    await openApp();

    await press("T", { ctrlKey: true, shiftKey: true });

    const dialog = screen.getByRole("dialog", { name: "New session" });
    const claude = within(dialog).getByRole("radio", { name: "Claude" });
    expect(claude).toBeEnabled();
    expect(claude).toHaveAccessibleDescription("2.2.0 (Claude Code) Untested version (tested: 2.1.x)");
    expect(within(dialog).getByRole("radio", { name: "Codex" })).toHaveAccessibleDescription("codex-cli 0.169.0");
    expect(within(dialog).getByRole("button", { name: "Create" })).toBeEnabled();
  });

  it("creates the session on Enter: the new session is active, its pane named, its terminal focused and shown", async () => {
    const user = await openApp();
    await press("T", { ctrlKey: true, shiftKey: true });

    // Right as it opens: the chosen provider has the keyboard.
    await user.keyboard("{Enter}");
    await settle();

    expect(api.createSession).toHaveBeenCalledWith(
      {
        projectId: alpha.id,
        provider: "claude",
        name: null,
        launchOptions: { provider: "claude", permissionMode: "default", model: null, effort: null, extraArgs: [] },
        cols: 80,
        rows: 24,
      },
      expect.any(Function),
    );
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(activeId()).toBe("s-new1");
    expect(names()).toEqual(["Claude 1"]);
    expect(xtermOf("s-new1").focus).toHaveBeenCalled();
    expect(document.getElementById("terminal-panel-s-new1")).toBeVisible();
  });

  it("from anywhere but a project, asks for it: the active one is chosen, another can be (S17)", async () => {
    vi.mocked(providersApi.listProviders).mockResolvedValue([CLAUDE, CODEX]);
    const user = await openApp({ projects: [alpha, beta] });
    await press("T", { ctrlKey: true, shiftKey: true });

    await user.click(screen.getByRole("radio", { name: "Codex" }));
    expect(screen.getByRole("combobox", { name: "Project" })).toHaveTextContent(alpha.name);
    await user.click(screen.getByRole("combobox", { name: "Project" }));
    await user.click(await screen.findByRole("option", { name: beta.name }));
    await user.click(screen.getByRole("button", { name: "Create" }));
    await settle();

    expect(api.createSession).toHaveBeenCalledWith(
      expect.objectContaining({ projectId: beta.id, provider: "codex", name: null }),
      expect.any(Function),
    );
    expect(names()).toEqual(["Codex 1"]);
  });

  it("shows the output that arrives before the backend answers", async () => {
    let finish: (() => void) | undefined;
    vi.mocked(api.createSession).mockImplementationOnce(
      (request, onOutput) =>
        new Promise((resolve) => {
          onOutput(new TextEncoder().encode("Welcome to Claude"), () => undefined);
          finish = () => {
            resolve(session("s-early", { projectId: request.projectId }));
          };
        }),
    );
    const user = await openApp();
    await press("T", { ctrlKey: true, shiftKey: true });
    await user.keyboard("{Enter}");

    finish?.();
    await settle();

    expect(xtermOf("s-early").written()).toContain("Welcome to Claude");
  });

  it("takes the created event arriving before the answer without a second session or xterm", async () => {
    vi.mocked(api.createSession).mockImplementationOnce((request, onOutput) => {
      const view = session("s-race", { projectId: request.projectId, status: { state: "starting" } });
      emit({ change: "created", session: view });
      onOutput(new TextEncoder().encode("hi"), () => undefined);
      return Promise.resolve({ ...view, status: { state: "running" } });
    });
    const user = await openApp();
    await press("T", { ctrlKey: true, shiftKey: true });
    await user.keyboard("{Enter}");
    await settle();

    expect(names()).toEqual(["Claude 1"]);
    expect(fakeXterms).toHaveLength(1);
    expect(xtermOf("s-race").written()).toContain("hi");
    xtermOf("s-race").type("x");
    await settle();
    expect(terminalsApi.writeTerminal).toHaveBeenCalledWith("t-s-race", "x");
  });

  it("explains a refusal of the backend in the user's words and stays open", async () => {
    vi.mocked(api.createSession).mockRejectedValueOnce({ kind: "projectNotOpen", message: "raw" });
    const user = await openApp();
    await press("T", { ctrlKey: true, shiftKey: true });

    await user.keyboard("{Enter}");
    await settle();

    const dialog = screen.getByRole("dialog");
    expect(within(dialog).getByRole("alert")).toHaveTextContent("That project is no longer open.");
    // The modal dialog hides the rest of the app from assistive tech meanwhile.
    expect(screen.queryByRole("list", { name: "Open projects" })).not.toBeInTheDocument();
  });

  it("cannot create when no provider is installed", async () => {
    vi.mocked(providersApi.listProviders).mockResolvedValue([
      {
        kind: "claude",
        status: { state: "unresponsive", binaryPath: "/usr/bin/claude" },
        cliCompatibility: { state: "unknown", testedRange: "2.1.x" },
      },
      CODEX_MISSING,
    ]);
    await openApp();
    await press("T", { ctrlKey: true, shiftKey: true });

    expect(screen.getByRole("radio", { name: "Claude" })).toHaveAccessibleDescription("Not responding");
    expect(screen.getByText("Neither Claude Code nor Codex was found on your PATH.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Create" })).toBeDisabled();
  });

  it("does not open without a project", async () => {
    await openApp({ projects: [] });

    await press("T", { ctrlKey: true, shiftKey: true });

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("gives the focus back to the active terminal when cancelled", async () => {
    const user = await openApp({ sessions: three() });
    await press("T", { ctrlKey: true, shiftKey: true });
    xtermOf("s-a").focus.mockClear();

    await user.keyboard("{Escape}");
    await settle();

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(xtermOf("s-a").focus).toHaveBeenCalled();
  });

  it("speaks Spanish", async () => {
    await i18n.changeLanguage("es");
    const user = await openApp();
    await press("T", { ctrlKey: true, shiftKey: true });

    const dialog = screen.getByRole("dialog", { name: "Nueva sesión" });
    expect(within(dialog).getByRole("radio", { name: "Codex" })).toHaveAccessibleDescription("No instalado");
    expect(within(dialog).getByRole("button", { name: "Crear" })).toBeInTheDocument();

    await user.keyboard("{Escape}");
    await user.click(screen.getByRole("button", { name: "Nueva sesión en alpha" }));
    expect(screen.getByRole("dialog", { name: "Nueva sesión en alpha" })).toBeInTheDocument();
  });
});

describe("inline rename (S9)", () => {
  /** Starts renaming the active session (F2) and returns its field. */
  async function renameActive(name: string) {
    await press("F2");
    return screen.getByRole("textbox", { name: `New name for ${name}` });
  }

  it("renames with F2 from the current name: the new name shows on the pane, focus back in the terminal", async () => {
    const user = await openApp({ sessions: three() });

    const input = await renameActive("Claude 1");
    expect(input).toHaveFocus();
    xtermOf("s-a").focus.mockClear();
    expect(input).toHaveValue("Claude 1");
    // The current name is selected: typing replaces it.
    await user.keyboard("fix login{Enter}");
    await settle();

    expect(api.renameSession).toHaveBeenCalledWith("s-a", "fix login");
    expect(names()).toEqual(["fix login", "review", "Codex 1"]);
    expect(shown()).toBe("fix login");
    expect(xtermOf("s-a").focus).toHaveBeenCalled();
  });

  it("F2 renames the active session, starting from its current name", async () => {
    await openApp({ sessions: three() });
    await settle();
    act(() => {
      activateSession("s-b");
    });

    await press("F2");

    expect(screen.getByRole("textbox", { name: "New name for review" })).toHaveValue("review");
  });

  it("F2 pressed in the terminal renames too", async () => {
    await openApp({ sessions: three() });

    act(() => {
      xtermOf("s-a").keyHandler?.(keydown("F2"));
    });

    expect(screen.getByRole("textbox", { name: "New name for Claude 1" })).toBeInTheDocument();
  });

  it.each([
    ["   ", "The name cannot be empty."],
    ["x".repeat(61), "The name can have at most 60 characters."],
  ])("rejects %j and keeps editing", async (name, message) => {
    const user = await openApp({ sessions: three() });
    const input = await renameActive("Claude 1");

    await user.keyboard(`${name}{Enter}`);

    expect(alert(message)).toBeInTheDocument();
    expect(input).toHaveAccessibleDescription(message);
    expect(input).toHaveAttribute("aria-invalid", "true");
    expect(api.renameSession).not.toHaveBeenCalled();
  });

  it("shows why the backend refused", async () => {
    vi.mocked(api.renameSession).mockRejectedValueOnce({ kind: "sessionClosed", message: "raw" });
    const user = await openApp({ sessions: three() });
    await renameActive("Claude 1");

    await user.keyboard("x{Enter}");
    await settle();

    expect(alert("That session is already closed.")).toBeInTheDocument();
  });

  it("Esc cancels without renaming", async () => {
    const user = await openApp({ sessions: three() });

    expect(await renameActive("Claude 1")).toHaveFocus();
    await user.keyboard("nope{Escape}");

    expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
    expect(names()[0]).toBe("Claude 1");
    expect(api.renameSession).not.toHaveBeenCalled();
  });

  it("follows renames reported by the backend", async () => {
    await openApp({ sessions: three() });

    emit({ change: "renamed", sessionId: "s-c", name: "codex work" });
    await settle();

    expect(names()).toEqual(["Claude 1", "review", "codex work"]);
  });
});

describe("switching (S10)", () => {
  it("Alt+N activates the N-th session and focuses its terminal; the others stay alive", async () => {
    await openApp({ sessions: three() });
    const first = xtermOf("s-a");

    await press("3", { altKey: true });

    expect(activeId()).toBe("s-c");
    expect(shown()).toBe("Codex 1");
    expect(xtermOf("s-c").focus).toHaveBeenCalled();
    expect(first.dispose).not.toHaveBeenCalled();
    expect(fakeXterms.every((x) => x.open.mock.calls.length <= 1)).toBe(true);

    await press("9", { altKey: true });
    expect(activeId()).toBe("s-c");
  });

  it("Ctrl+Tab and Ctrl+Shift+Tab go to the next and previous session, wrapping", async () => {
    await openApp({ sessions: three() });

    await press("Tab", { ctrlKey: true });
    expect(activeId()).toBe("s-b");
    expect(xtermOf("s-b").focus).toHaveBeenCalled();

    await press("Tab", { ctrlKey: true, shiftKey: true });
    await press("Tab", { ctrlKey: true, shiftKey: true });
    expect(activeId()).toBe("s-c");
  });

  it("switches from inside the terminal too (its key handler lets the shortcut out)", async () => {
    await openApp({ sessions: three() });

    act(() => {
      expect(xtermOf("s-a").keyHandler?.(keydown("2", { altKey: true }))).toBe(false);
    });
    await settle();

    expect(activeId()).toBe("s-b");
  });

  it("activating a session (a click on it) focuses its terminal", async () => {
    await openApp({ sessions: three() });

    act(() => {
      activateSession("s-b");
    });
    await settle();
    expect(xtermOf("s-b").focus).toHaveBeenCalled();

    act(() => {
      activateSession("s-c");
    });
    await settle();
    expect(activeId()).toBe("s-c");
    expect(xtermOf("s-c").focus).toHaveBeenCalled();
  });

  it("sends what is typed to the active session's terminal", async () => {
    await openApp({ sessions: three() });
    act(() => {
      activateSession("s-b");
    });
    await settle();

    xtermOf("s-b").type("hello\r");
    await settle();

    expect(terminalsApi.writeTerminal).toHaveBeenCalledWith("t-s-b", "hello\r");
  });
});

describe("closing (S10)", () => {
  it("Ctrl+Shift+W closes the active session: it and its xterm go, the next one takes the focus", async () => {
    await openApp({ sessions: three() });
    const closing = xtermOf("s-a");

    await press("W", { ctrlKey: true, shiftKey: true });

    expect(api.closeSession).toHaveBeenCalledWith("s-a");
    expect(names()).toEqual(["review", "Codex 1"]);
    expect(closing.dispose).toHaveBeenCalledTimes(1);
    expect(activeId()).toBe("s-b");
    expect(xtermOf("s-b").focus).toHaveBeenCalled();
  });

  it("follows sessions closed by the backend (closing their project)", async () => {
    await openApp({ sessions: three() });
    act(() => {
      activateSession("s-b");
    });
    const closed = xtermOf("s-b");

    emit({ change: "closed", sessionId: "s-b", projectId: alpha.id });
    await settle();

    expect(names()).toEqual(["Claude 1", "Codex 1"]);
    expect(closed.dispose).toHaveBeenCalled();
  });

  it("every way a session goes tells the shared session-closed hook, once", async () => {
    const closed: string[] = [];
    const stop = onSessionClosed((sessionId) => closed.push(sessionId));
    try {
      await openApp({ sessions: three() });

      await press("W", { ctrlKey: true, shiftKey: true });
      emit({ change: "closed", sessionId: "s-b", projectId: alpha.id });
      emit({ change: "suspended", sessionId: "s-c", projectId: alpha.id });

      expect(closed).toEqual(["s-a", "s-b", "s-c"]);
    } finally {
      stop();
    }
  });

  it("keeps the session and says why when the backend cannot close it", async () => {
    vi.mocked(api.closeSession).mockRejectedValueOnce({ kind: "terminal", message: "raw" });
    await openApp({ sessions: three() });

    await press("W", { ctrlKey: true, shiftKey: true });

    expect(names()).toHaveLength(3);
    expect(xtermOf("s-a").written()).toContain("The agent CLI could not be started or stopped.");
  });
});

describe("exit and restart (S11)", () => {
  it("shows the exit code in the terminal and on the session, and drops what is typed", async () => {
    await openApp({ sessions: three() });

    emit({ change: "statusChanged", sessionId: "s-a", status: { state: "exited", code: 3 } });
    await settle();

    expect(xtermOf("s-a").written()).toContain("Process exited (code 3)");
    expect(useSessionsStore.getState().sessions[0]?.status).toEqual({ state: "exited", code: 3 });
    expect(screen.getByRole("status")).toHaveTextContent("Process exited (code 3)");
    expect(screen.getByRole("button", { name: "Restart" })).toBeInTheDocument();
    xtermOf("s-a").type("ignored");
    await settle();
    expect(terminalsApi.writeTerminal).not.toHaveBeenCalled();
  });

  it("Restart starts it again in the same pane and xterm, focused, with the new terminal's input", async () => {
    const user = await openApp({ sessions: three() });
    emit({ change: "statusChanged", sessionId: "s-a", status: { state: "exited", code: 0 } });
    await settle();
    const term = xtermOf("s-a");
    term.focus.mockClear();

    await user.click(screen.getByRole("button", { name: "Restart" }));
    await settle();

    expect(api.restartSession).toHaveBeenCalledWith({ sessionId: "s-a", cols: 80, rows: 24 }, expect.any(Function));
    expect(fakeXterms).toHaveLength(3);
    expect(term.focus).toHaveBeenCalled();
    expect(screen.queryByRole("button", { name: "Restart" })).not.toBeInTheDocument();
    act(() => {
      sessionOutput("s-a", "again");
    });
    expect(term.written()).toContain("again");
    term.type("x");
    await settle();
    expect(terminalsApi.writeTerminal).toHaveBeenCalledWith("t-s-a-2", "x");
  });

  it("sends what is typed to the terminal a running status reports (a restart's new PTY)", async () => {
    await openApp({ sessions: three() });
    emit({ change: "statusChanged", sessionId: "s-a", status: { state: "exited", code: 0 } });

    emit({ change: "statusChanged", sessionId: "s-a", status: { state: "starting" }, terminalId: null });
    emit({ change: "statusChanged", sessionId: "s-a", status: { state: "running" }, terminalId: "t-s-a-9" });
    xtermOf("s-a").type("x");
    await settle();

    expect(terminalsApi.writeTerminal).toHaveBeenCalledWith("t-s-a-9", "x");
    expect(terminalsApi.writeTerminal).not.toHaveBeenCalledWith("t-s-a", "x");
  });

  it("ignores the terminal of a session it does not show", async () => {
    await openApp({ sessions: three() });

    emit({ change: "statusChanged", sessionId: "s-other", status: { state: "running" }, terminalId: "t-other" });
    await settle();

    expect(fakeXterms).toHaveLength(3);
  });

  it("a session whose CLI could not start opens as failed, with the reason and Restart", async () => {
    vi.mocked(api.createSession).mockImplementationOnce((request) =>
      Promise.resolve(
        session("s-bad", {
          projectId: request.projectId,
          status: { state: "failed", failure: { kind: "cwdMissing", path: "/work/gone" } },
        }),
      ),
    );
    const user = await openApp();
    await press("T", { ctrlKey: true, shiftKey: true });
    await user.keyboard("{Enter}");
    await settle();

    expect(alert("Could not start the session: the folder /work/gone no longer exists")).toBeInTheDocument();
    expect(xtermOf("s-bad").written()).toContain("Could not start the session: the folder /work/gone no longer exists");
    expect(screen.getByRole("button", { name: "Restart" })).toBeInTheDocument();
  });

  it("says in the terminal why a restart was refused and keeps the session as it was", async () => {
    vi.mocked(api.restartSession).mockRejectedValueOnce({ kind: "stillStarting", message: "raw" });
    const user = await openApp({ sessions: three() });
    emit({ change: "statusChanged", sessionId: "s-a", status: { state: "exited", code: 1 } });
    await settle();

    await user.click(screen.getByRole("button", { name: "Restart" }));
    await settle();

    expect(xtermOf("s-a").written()).toContain("The session is still starting.");
    expect(screen.getByRole("button", { name: "Restart" })).toBeInTheDocument();
  });
});

describe("reordering", () => {
  it("a new order is sent to the backend and taken as it answers", async () => {
    vi.mocked(api.reorderSessions).mockImplementation((ids) =>
      Promise.resolve(ids.map((id, tabOrder) => session(id, { tabOrder }))),
    );
    await openApp({ sessions: three() });

    await act(() => reorderSessions(["s-b", "s-c", "s-a"]));
    await settle();

    expect(api.reorderSessions).toHaveBeenCalledWith(["s-b", "s-c", "s-a"]);
    expect(names()).toEqual(["review", "Codex 1", "Claude 1"]);
  });

  it("puts the sessions back when the backend refuses the new order", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(api.reorderSessions).mockRejectedValueOnce({ kind: "invalidInput", message: "raw" });
    await openApp({ sessions: three() });

    await act(() => reorderSessions(["s-c", "s-a", "s-b"]));
    await settle();

    expect(names()).toEqual(["Claude 1", "review", "Codex 1"]);
  });
});

describe("the keyboard after a menu", () => {
  it("goes to the active terminal, unless a dialog has it (the new-session dialog here)", async () => {
    await openApp({ sessions: [session("s-a", { tabOrder: 0 })] });
    const focuses = () => xtermOf("s-a").focus.mock.calls.length;

    await press("T", { ctrlKey: true, shiftKey: true });
    expect(screen.getByRole("dialog", { name: "New session" })).toBeInTheDocument();
    let before = focuses();
    act(() => {
      focusAfterMenu();
    });
    await settle();
    expect(focuses()).toBe(before);

    act(() => {
      useSessionsUiStore.getState().setDialogOpen(false);
    });
    await settle();
    before = focuses();
    act(() => {
      focusAfterMenu();
    });
    await settle();
    expect(focuses()).toBeGreaterThan(before);
  });
});
