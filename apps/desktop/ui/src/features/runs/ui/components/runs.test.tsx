import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode, useMemo } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { agentRun } from "@/features/agents/testing";
import { selectedRunOf, useAgentsStore } from "@/features/agents";
import { provideWorkContext, useProjectsStore, type WorkContext } from "@/features/projects";
import { alpha, workContext } from "@/features/projects/testing";
import * as api from "@/features/runs/adapters/runsApi";
import type { RunView } from "@/features/runs/domain/types";
import { fakePreviewHost, fakeRunsEvents, resetFakeRuns } from "@/features/runs/adapters/runsApi.fake";
import { runConfiguration, runView } from "@/features/runs/domain/runs.fixtures";
import { DEFAULT_PANEL_LAYOUT, setMaximizedPane, useInterfaceSizeStore, usePanelLayoutStore } from "@/features/layout";
import { FakePaneGrid, installFakePaneGrid, paneContents, paneMinimumSize } from "@/features/layout/testing";
import { PREVIEW_PANEL_ID } from "@/features/runs/domain/runIds";
import { SessionPane, useSessionsStore, type SessionView } from "@/features/sessions";
import { resetSessionsApiFake, session } from "@/features/sessions/testing";
import * as clipboard from "@/shared/adapters/clipboard";
import { useToastsStore } from "@/shared/state/toasts";
import {
  bindingConflicts,
  effectiveBinding,
  getShortcut,
  isTerminalSafeBinding,
  resetShortcutHandlers,
  resetShortcutOverrides,
  useShortcutDispatcher,
  type ShortcutId,
} from "@/shared/shortcuts";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/shared/ui/atoms/dialog";
import { installFakeResizeObserver, triggerResize } from "@/shared/testing/fakeResizeObserver";
import { paste } from "@/shared/testing/paste";
import { press, settle } from "@/shared/testing/settle";
import { useTerminalCopyShortcut } from "@/features/terminals";
import { fakeXterms, resetTerminalPool, resetTerminalsApiFake, type FakeXterm } from "@/features/terminals/testing";
import { resetPreviewHost } from "../actions/previewHost";
import { resetRunTerminals } from "../actions/runActions";
import { useRuns } from "../hooks/useRuns";
import { registerRunPaneKinds } from "./runPaneKinds";
import { RunControl } from "./RunControl";
import { RunningIndicator } from "./RunningIndicator";
import { RunningSection } from "./RunningSection";
import { RunSettingsPage } from "./RunSettingsPage";

/**
 * The runs feature at its own boundary (TECHNICAL.md §3.5 Runs): what it shows — the Run control,
 * the run and preview panes (through the layout ports, answered by a fake grid), the Running
 * section and the row marks, Project settings → Run — and what `useRuns` wires (runs list and
 * events, terminals, previews, run shortcuts), with the backend faked at the adapters and the other
 * features' stores seeded. The work context, which the workbench computes, is provided here: the
 * active session's folder, or its selected subagent's worktree. Where the composition root puts these
 * parts (the pane header, the sidebar, Project settings) is tested in `app/integration.test.tsx`.
 */

vi.mock("@/bindings", async () =>
  (await import("@/shared/testing/quietBackend")).quietBindings((await import("@/features/settings/testing")).appSettings()),
);
vi.mock("@/features/runs/adapters/runsApi", async (importOriginal) =>
  (await import("@/features/runs/adapters/runsApi.fake")).mockRunsApi(importOriginal),
);
vi.mock("@/features/terminals/adapters/terminalsApi", async (importOriginal) =>
  (await import("@/features/terminals/adapters/terminalsApi.fake")).mockTerminalsApi(importOriginal),
);
vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>
  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),
);
vi.mock("@/shared/adapters/clipboard");
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const sessionsApi = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");
const terminalsApi = await vi.importMock<typeof import("@/features/terminals/adapters/terminalsApi")>("@/features/terminals/adapters/terminalsApi");

const FEATURE = "/work/alpha/.claude/worktrees/feature";
/** Where the preview pane's slot sits on screen (CSS pixels of the window). */
const SLOT = { left: 600, top: 60, width: 700, height: 500 };
/** The page area around the slot (the slot's own rect unless a test sets it) and the project's grid. */
let FRAME: { left: number; top: number; width: number; height: number } | null = null;
const GRID = { left: 256, top: 0, width: 1400, height: 900 };
/** The preview's body (page + annotations), unmeasured (zero) unless a test sets it. */
let BODY: { left: number; top: number; width: number; height: number } | null = null;

const configurations = [
  runConfiguration({ key: "package:dev", name: "dev", port: { var: "PORT", defaultPort: 5173 } }),
  runConfiguration({ key: "package@apps/web:dev", name: "web: dev", cwd: "apps/web" }),
  runConfiguration({ key: "user:1", name: "api", command: "cargo run", origin: "userDefined", saved: true }),
];

/** The work context as the workbench computes it on Auto: the selected subagent's worktree, else the active session's folder. */
function contextOf(active: SessionView | undefined, selected: { id: string; activeWorktree?: string | null } | undefined): WorkContext | null {
  if (!active) return null;
  return workContext({
    projectId: active.projectId,
    sessionId: active.id,
    agentId: selected?.id ?? null,
    cwd: selected?.activeWorktree ?? active.cwd,
  });
}

function activeSession(): SessionView | undefined {
  const { sessions, activeId } = useSessionsStore.getState();
  return sessions.find((s) => s.id === activeId);
}

function useContextNow(): WorkContext | null {
  const active = useSessionsStore((s) => s.sessions.find((x) => x.id === s.activeId));
  const selected = useAgentsStore((s) => selectedRunOf(s, active?.id ?? null));
  return useMemo(() => contextOf(active, selected), [active, selected]);
}

/**
 * The runs feature's parts as the window shows them: its Running section in a sidebar, the active
 * session's Run control and the project's grid (the session's pane, the panes runs open). Mounted
 * as the composition root mounts `useRuns`, with the shortcut dispatcher and the terminals' copy key.
 */
function RunsHarness() {
  useShortcutDispatcher();
  useRuns();
  useTerminalCopyShortcut();
  const activeId = useSessionsStore((s) => s.activeId);
  return (
    <>
      <aside aria-label="Projects and sessions">
        <RunningSection />
      </aside>
      <main>
        {activeId && <RunControl sessionId={activeId} />}
        <FakePaneGrid projectId={alpha.id} sessions={activeId ? [activeId] : []} SessionPane={SessionPane} />
      </main>
    </>
  );
}

/** alpha open with `sessions` (the first one active), the runs' parts rendered (StrictMode, as `main.tsx`). */
async function openRuns(sessions = [session("s-a"), session("s-b", { name: "review", tabOrder: 1 })]) {
  act(() => {
    useProjectsStore.setState({ projects: [alpha], activeProjectId: alpha.id, loaded: true });
    for (const listed of sessions) useSessionsStore.getState().upsert(listed);
    useSessionsStore.setState({ loaded: true });
  });
  const user = userEvent.setup();
  const view = render(
    <StrictMode>
      <RunsHarness />
    </StrictMode>,
  );
  await settle();
  return { user, view };
}

const main = () => screen.getByRole("main");
const sidebar = () => screen.getByRole("complementary", { name: "Projects and sessions" });
const runControl = () => within(main()).getByRole("group", { name: "Run" });

/** The backend's list of runs changes (`runs-changed`). */
async function runsAre(runs: RunView[]) {
  act(() => {
    fakeRunsEvents.runsChanged(runs);
  });
  await settle();
}

/** `value`, which the test expects to be there. */
function present<T>(value: T | null | undefined): T {
  if (value === null || value === undefined) throw new Error("expected a value");
  return value;
}

function xtermOf(key: string): FakeXterm {
  const found = fakeXterms.find((x) => x.parent?.dataset.terminalKey === key);
  if (!found) throw new Error(`no xterm shown for ${key}`);
  return found;
}

let unregisterPanes: () => void = () => undefined;

beforeEach(() => {
  FRAME = null;
  BODY = null;
  localStorage.clear();
  resetTerminalPool();
  resetTerminalsApiFake();
  resetSessionsApiFake();
  installFakePaneGrid();
  unregisterPanes = registerRunPaneKinds();
  provideWorkContext({ current: () => contextOf(activeSession(), selectedRunOf(useAgentsStore.getState(), useSessionsStore.getState().activeId)), use: useContextNow });
  resetShortcutHandlers();
  usePanelLayoutStore.setState(DEFAULT_PANEL_LAYOUT);
  setMaximizedPane(null);
  resetPreviewHost();
  resetRunTerminals();
  resetFakeRuns();
  fakeXterms.length = 0;
  installFakeResizeObserver();
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
    const box = this.hasAttribute("data-preview-slot")
      ? SLOT
      : this.hasAttribute("data-preview-frame")
        ? (FRAME ?? SLOT)
        : this.hasAttribute("data-project-grid")
          ? GRID
          : this.hasAttribute("data-preview-body") && BODY
            ? BODY
            : { left: 0, top: 0, width: 0, height: 0 };
    return { ...box, x: box.left, y: box.top, right: box.left + box.width, bottom: box.top + box.height, toJSON: () => box };
  });
  vi.mocked(api.listRunConfigurations).mockResolvedValue(configurations);
  vi.mocked(clipboard.writeClipboardText).mockResolvedValue(undefined);
  vi.mocked(api.startRun).mockImplementation((request) =>
    Promise.resolve(
      runView({
        id: "r-new",
        configurationKey: request.configurationKey,
        name: configurations.find((c) => c.key === request.configurationKey)?.name ?? "?",
        worktree: request.worktree,
        sessionId: request.sessionId,
        subagentId: request.subagentId ?? null,
        url: null,
      }),
    ),
  );
  vi.mocked(api.stopRun).mockImplementation((runId) => Promise.resolve(runView({ id: runId, status: "stopping" })));
  vi.mocked(api.restartRun).mockImplementation((runId) => Promise.resolve(runView({ id: runId, terminalId: `t-${runId}-2` })));
});

afterEach(() => {
  unregisterPanes();
  resetShortcutOverrides();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("Run in the session pane's header (runs follow the context)", () => {
  it("lists the context's configurations, monorepo packages included, and Edit configurations…", async () => {
    const { user } = await openRuns();

    expect(api.listRunConfigurations).toHaveBeenCalledWith("p-alpha", "/work/alpha");
    await user.click(within(runControl()).getByRole("button", { name: "Choose what to run" }));
    const menu = screen.getByRole("menu", { name: "Choose what to run" });
    expect(within(menu).getByText("In alpha")).toBeInTheDocument();
    expect(within(menu).getAllByRole("menuitem").map((item) => item.textContent)).toEqual([
      "devScript",
      "web: devScript",
      "apiYours",
      "Edit configurations…",
    ]);

    // Project settings opens on its Run page (the dialog itself: app/integration.test.tsx).
    await user.click(within(menu).getByRole("menuitem", { name: "Edit configurations…" }));
    expect(useProjectsStore.getState()).toMatchObject({ settingsProjectId: alpha.id, settingsSection: "run" });
  });

  it("starts in the session's worktree; the run pane opens below, the session keeps the keyboard", async () => {
    const { user } = await openRuns();
    const sessionTerminal = xtermOf("s-a");
    sessionTerminal.focus.mockClear();

    await user.click(within(runControl()).getByRole("button", { name: "Choose what to run" }));
    await user.click(screen.getByRole("menuitem", { name: /^web: dev/ }));
    await settle();

    expect(api.startRun).toHaveBeenCalledWith({
      projectId: "p-alpha",
      configurationKey: "package@apps/web:dev",
      worktree: "/work/alpha",
      sessionId: "s-a",
      subagentId: null,
      cols: 80,
      rows: 24,
    });
    expect(paneContents(alpha.id)).toHaveLength(2);
    const pane = within(main()).getByRole("toolbar", { name: "Run web: dev" });
    expect(within(pane).getByRole("status")).toHaveTextContent("Running");
    // Its output goes to its own xterm; the session's terminal keeps the keyboard (click = type).
    expect(api.attachRunOutput).toHaveBeenCalledWith("r-new", expect.any(Function));
    expect(xtermOf("run:r-new")).toBeDefined();
    expect(xtermOf("run:r-new").focus).not.toHaveBeenCalled();
    expect(sessionTerminal.focus).toHaveBeenCalled();
    // The chosen configuration is now the one ▶ starts, and ■ stops it while it runs.
    expect(within(runControl()).getByRole("button", { name: "Stop web: dev" })).toBeInTheDocument();
  });

  it("with a subagent selected, runs in its worktree for it", async () => {
    await openRuns();
    act(() => {
      useAgentsStore.setState({
        runs: { "s-a": [agentRun({ id: "ag-1", sessionId: "s-a", description: "Fix the cart", activeWorktree: FEATURE })] },
        selected: { sessionId: "s-a", agentId: "ag-1" },
      });
    });
    await settle();

    await press("F5");

    expect(api.listRunConfigurations).toHaveBeenCalledWith("p-alpha", FEATURE);
    expect(api.startRun).toHaveBeenCalledWith(expect.objectContaining({ worktree: FEATURE, sessionId: "s-a", subagentId: "ag-1" }));
  });

  it("F5 runs the context's configuration (the first one at first), Shift+F5 stops it", async () => {
    await openRuns();

    await press("F5");
    expect(api.startRun).toHaveBeenCalledWith(expect.objectContaining({ configurationKey: "package:dev" }));
    await runsAre([runView({ id: "r-new" })]);

    await press("F5", { shiftKey: true });
    expect(api.stopRun).toHaveBeenCalledWith("r-new");
  });

  it("the run's terminal takes what is typed while it runs, nothing once it ended", async () => {
    await openRuns();
    await press("F5");
    await runsAre([runView({ id: "r-new" })]);

    xtermOf("run:r-new").type("q");
    await settle();
    expect(terminalsApi.writeTerminal).toHaveBeenCalledWith("t-r-new", "q");

    vi.mocked(terminalsApi.writeTerminal).mockClear();
    await runsAre([runView({ id: "r-new", status: "exited", exitCode: 1 })]);
    xtermOf("run:r-new").type("x");
    await settle();
    expect(terminalsApi.writeTerminal).not.toHaveBeenCalled();
    expect(within(main()).getByRole("toolbar", { name: "Run dev" })).toHaveTextContent("Exited with code 1");
  });
});

describe("the run pane", () => {
  it("shows status, port and URL; Stop, Restart (attached again) and Open preview", async () => {
    const { user } = await openRuns();
    await press("F5");
    await runsAre([runView({ id: "r-new" })]);
    const toolbar = within(main()).getByRole("toolbar", { name: "Run dev" });
    expect(toolbar).toHaveTextContent("Port 5173");
    expect(within(toolbar).getByRole("button", { name: "Open http://localhost:5173/ in the preview" })).toHaveTextContent(
      "localhost:5173/",
    );

    await user.click(within(toolbar).getByRole("button", { name: "Restart" }));
    expect(api.restartRun).toHaveBeenCalledWith("r-new", 80, 24);
    await runsAre([runView({ id: "r-new", terminalId: "t-r-new-2" })]);
    expect(api.attachRunOutput).toHaveBeenCalledTimes(2);
    expect(xtermOf("run:r-new").written()).toContain("restarted");

    await user.click(within(toolbar).getByRole("button", { name: "Stop" }));
    expect(api.stopRun).toHaveBeenCalledWith("r-new");

    await user.click(within(toolbar).getByRole("button", { name: "Open preview" }));
    await settle();
    expect(within(main()).getByRole("toolbar", { name: "Preview" })).toBeInTheDocument();
    expect(paneContents(alpha.id)).toHaveLength(3);
  });

  it("a forgotten run loses its pane and its terminal", async () => {
    await openRuns();
    await press("F5");
    await runsAre([runView({ id: "r-new", status: "stopped" })]);
    expect(within(main()).getByRole("toolbar", { name: "Run dev" })).toBeInTheDocument();

    await runsAre([]);
    expect(within(main()).queryByRole("toolbar", { name: "Run dev" })).not.toBeInTheDocument();
    expect(paneContents(alpha.id)).toHaveLength(1);
  });
});

/** The run's process writes `text` (through the output attached last). */
function output(runId: string, text: string) {
  const call = vi.mocked(api.attachRunOutput).mock.calls.filter(([id]) => id === runId).at(-1);
  if (!call) throw new Error(`no output attached for ${runId}`);
  act(() => {
    call[1](new TextEncoder().encode(text), () => undefined);
  });
}

const toastMessages = () => useToastsStore.getState().toasts.map((toast) => toast.message);

/** `dev` started with F5 in s-a's worktree, printed a stack trace and exited with 1. */
async function failedDev() {
  const rendered = await openRuns();
  await press("F5");
  await runsAre([runView({ id: "r-new" })]);
  output("r-new", "> astro dev\r\n\x1b[31mError: Cannot find module 'x'\x1b[0m\r\n ELIFECYCLE  Command failed with exit code 1.\r\n");
  await runsAre([runView({ id: "r-new", status: "exited", exitCode: 1, endedAt: 10 })]);
  return rendered;
}

const FAILED_DEV_MESSAGE = [
  'The run "dev" failed: it exited with code 1. Find the cause and fix it.',
  "- Command: `pnpm dev`",
  "- Folder: /work/alpha",
  "",
  "Output:",
  "```",
  "> astro dev",
  "Error: Cannot find module 'x'",
  " ELIFECYCLE  Command failed with exit code 1.",
  "```",
].join("\n");

describe("sending a run's output to its session", () => {
  it("a failed exit shows a banner: one click types the error into the session's prompt (not submitted) and says so", async () => {
    const { user } = await failedDev();
    const banner = within(main()).getByRole("alert", { name: "Exited with code 1" });
    expect(banner).toHaveTextContent("Exited with code 1");
    const sessionTerminal = xtermOf("s-a");
    sessionTerminal.focus.mockClear();

    await user.click(within(banner).getByRole("button", { name: "Send the error to Claude 1" }));
    await settle();

    expect(sessionsApi.typeIntoSession).toHaveBeenCalledWith("s-a", FAILED_DEV_MESSAGE);
    expect(toastMessages()).toEqual(["dev's error typed into Claude 1's prompt. Review it and press Enter there."]);
    // Click = type: the session's terminal has the keyboard to press Enter.
    expect(sessionTerminal.focus).toHaveBeenCalled();

    await user.click(within(banner).getByRole("button", { name: "Hide this notice" }));
    expect(within(main()).queryByRole("alert", { name: "Exited with code 1" })).not.toBeInTheDocument();
  });

  it("no banner for a clean exit; only the new process's output after a restart", async () => {
    const { user } = await openRuns();
    await press("F5");
    await runsAre([runView({ id: "r-new" })]);
    output("r-new", "old failure\r\n");
    await runsAre([runView({ id: "r-new", status: "exited", exitCode: 0 })]);
    expect(within(main()).queryByRole("alert", { name: /^Exited/ })).not.toBeInTheDocument();

    await user.click(within(main()).getByRole("button", { name: "Start" }));
    await runsAre([runView({ id: "r-new", terminalId: "t-r-new-2" })]);
    output("r-new", "new output\r\n");
    await user.click(within(main()).getByRole("button", { name: "Send to Claude 1" }));
    await settle();

    const sent = vi.mocked(sessionsApi.typeIntoSession).mock.calls[0]?.[1] ?? "";
    expect(sent).toMatch(/^Here is the output of the run "dev" \(Running\)\./);
    expect(sent).toContain("```\nnew output\n```");
    expect(sent).not.toContain("old failure");
    expect(sent).not.toContain("restarted");
  });

  it("the header's Send sends the selection when there is one; a refusal says why", async () => {
    const { user } = await failedDev();
    xtermOf("run:r-new").selection = "Error: Cannot find module 'x'";

    await user.click(within(main()).getByRole("button", { name: "Send to Claude 1" }));
    await settle();
    const sent = vi.mocked(sessionsApi.typeIntoSession).mock.calls[0]?.[1] ?? "";
    expect(sent).toContain('From the output of the run "dev" (Exited with code 1):');
    expect(sent).toContain("Selected text:\n```\nError: Cannot find module 'x'\n```");
    expect(sent).not.toContain("astro dev");
    expect(toastMessages()).toEqual(["The selection from dev typed into Claude 1's prompt. Review it and press Enter there."]);

    for (const toast of useToastsStore.getState().toasts) useToastsStore.getState().dismiss(toast.id);
    vi.mocked(sessionsApi.typeIntoSession).mockRejectedValueOnce({ kind: "inputRefused", message: "awaiting answer" });
    await user.click(within(main()).getByRole("button", { name: "Send to Claude 1" }));
    await settle();
    expect(toastMessages()).toEqual([
      "The session can't take text right now: it is starting, waiting for your answer, or its agent is not running.",
    ]);
  });

  it("the terminal's right-click menu copies, copies all, selects all and sends; closing it gives the terminal the keyboard", async () => {
    const { user } = await failedDev();
    const terminal = xtermOf("run:r-new");
    const area = present(terminal.parent?.closest<HTMLElement>("[data-run-pane] > div:last-child"));

    fireEvent.contextMenu(area);
    let menu = await screen.findByRole("menu", { name: "Run dev" });
    expect(within(menu).getAllByRole("menuitem").map((item) => item.textContent)).toEqual([
      "CopyCtrlShiftC",
      "Copy all",
      "Select all",
      "Send the error to Claude 1",
    ]);
    expect(within(menu).getByRole("menuitem", { name: "Copy" })).toHaveAttribute("aria-disabled", "true");
    await user.click(within(menu).getByRole("menuitem", { name: "Copy all" }));
    expect(clipboard.writeClipboardText).toHaveBeenCalledWith(expect.stringContaining("Error: Cannot find module 'x'"));
    await settle();
    expect(terminal.focus).toHaveBeenCalled();

    fireEvent.contextMenu(area);
    menu = await screen.findByRole("menu", { name: "Run dev" });
    await user.click(within(menu).getByRole("menuitem", { name: "Select all" }));
    expect(terminal.selectAll).toHaveBeenCalled();

    terminal.selection = "ELIFECYCLE";
    fireEvent.contextMenu(area);
    menu = await screen.findByRole("menu", { name: "Run dev" });
    await user.click(within(menu).getByRole("menuitem", { name: "Copy" }));
    expect(clipboard.writeClipboardText).toHaveBeenLastCalledWith("ELIFECYCLE");

    fireEvent.contextMenu(area);
    menu = await screen.findByRole("menu", { name: "Run dev" });
    await user.click(within(menu).getByRole("menuitem", { name: "Send the selection to Claude 1" }));
    await settle();
    expect(sessionsApi.typeIntoSession).toHaveBeenCalledWith("s-a", expect.stringContaining("```\nELIFECYCLE\n```"));
  });

  it("Ctrl+Shift+C in the run's terminal copies its selection; the process never gets it", async () => {
    await failedDev();
    const terminal = xtermOf("run:r-new");
    const textarea = document.createElement("textarea");
    present(terminal.parent).appendChild(textarea);
    textarea.focus();
    terminal.selection = "Cannot find module";

    const passes = terminal.keyHandler?.(new KeyboardEvent("keydown", { key: "C", ctrlKey: true, shiftKey: true, cancelable: true }));
    await settle();

    expect(passes).toBe(false);
    expect(clipboard.writeClipboardText).toHaveBeenCalledWith("Cannot find module");
  });

  it("the Running row of a failed run sends its error, from its button or its right-click menu", async () => {
    const { user } = await failedDev();
    const section = within(sidebar()).getByRole("region", { name: "Running programs" });

    await user.click(within(section).getByRole("button", { name: "Send dev's error to Claude 1" }));
    await settle();
    expect(sessionsApi.typeIntoSession).toHaveBeenLastCalledWith("s-a", FAILED_DEV_MESSAGE);

    const row = present(section.querySelector<HTMLElement>('[data-run-id="r-new"]'));
    fireEvent.contextMenu(row);
    const menu = await screen.findByRole("menu", { name: "Actions of dev" });
    expect(within(menu).getAllByRole("menuitem").map((item) => item.textContent)).toEqual([
      "Show dev",
      "Send dev's error to Claude 1",
      "Start dev again",
      "Remove dev from the list",
    ]);
    await user.click(within(menu).getByRole("menuitem", { name: "Send dev's error to Claude 1" }));
    await settle();
    expect(sessionsApi.typeIntoSession).toHaveBeenCalledTimes(2);
  });

  it("a run whose session is closed asks which session of its project gets it", async () => {
    const { user } = await openRuns();
    await runsAre([runView({ id: "r-gone", sessionId: "s-closed" })]);
    output("r-gone", "boom\r\n");
    await runsAre([runView({ id: "r-gone", sessionId: "s-closed", status: "exited", exitCode: 2, endedAt: 5 })]);

    const section = within(sidebar()).getByRole("region", { name: "Running programs" });
    await user.click(within(section).getByRole("button", { name: "Send dev's error to a session…" }));
    await settle();
    const dialog = await screen.findByRole("dialog", { name: "Send to which session?" });
    expect(within(dialog).getAllByRole("button").map((b) => b.textContent)).toEqual(["Claude 1", "review", "Cancel"]);

    await user.click(within(dialog).getByRole("button", { name: "review" }));
    await settle();
    expect(sessionsApi.typeIntoSession).toHaveBeenCalledWith("s-b", expect.stringContaining("exited with code 2"));
    expect(toastMessages()).toEqual(["dev's error typed into review's prompt. Review it and press Enter there."]);
    expect(screen.queryByRole("dialog", { name: "Send to which session?" })).not.toBeInTheDocument();
  });

  it("says so when there is no output to send", async () => {
    const { user } = await openRuns();
    await press("F5");
    await runsAre([runView({ id: "r-new" })]);

    await user.click(within(main()).getByRole("button", { name: "Send to Claude 1" }));
    await settle();
    expect(sessionsApi.typeIntoSession).not.toHaveBeenCalled();
    expect(toastMessages()).toEqual(["dev has no output to send yet."]);
  });
});

describe("the sidebar's Running section", () => {
  it("counts the live runs, lists each with its owner, URL and uptime; Stop, Restart, Stop all", async () => {
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(65_000);
    const { user } = await openRuns();
    act(() => {
      useAgentsStore.setState({
        runs: { "s-a": [agentRun({ id: "ag-1", sessionId: "s-a", description: "Fix the cart", activeWorktree: FEATURE })] },
      });
    });
    await runsAre([
      runView({ id: "r1", startedAt: 0 }),
      runView({ id: "r2", worktree: FEATURE, subagentId: "ag-1", port: 5174, url: "http://localhost:5174/" }),
      runView({ id: "r3", name: "test", status: "exited", exitCode: 0 }),
    ]);

    const section = within(sidebar()).getByRole("region", { name: "Running programs" });
    expect(within(section).getByLabelText("2 running")).toHaveTextContent("2");
    const rows = within(section).getAllByRole("listitem");
    expect(rows.map((row) => row.getAttribute("data-run-id"))).toEqual(["r1", "r2", "r3"]);
    expect(rows[0]).toHaveTextContent("dev");
    expect(rows[0]).toHaveTextContent("up 1m 05s");
    expect(rows[0]).toHaveTextContent("localhost:5173/");
    expect(within(present(rows[1])).getByRole("button", { name: "dev for Claude 1 › Fix the cart, Running" })).toBeInTheDocument();
    expect(rows[2]).toHaveTextContent("Exited with code 0");

    await user.click(within(present(rows[0])).getByRole("button", { name: "Stop dev" }));
    expect(api.stopRun).toHaveBeenCalledWith("r1");
    await user.click(within(present(rows[0])).getByRole("button", { name: "Restart dev" }));
    expect(api.restartRun).toHaveBeenCalledWith("r1", 80, 24);
    await user.click(within(present(rows[2])).getByRole("button", { name: "Remove test from the list" }));
    expect(api.forgetRun).toHaveBeenCalledWith("r3");
    await user.click(within(section).getByRole("button", { name: "Stop every running program" }));
    expect(api.stopAllRuns).toHaveBeenCalledWith(null);
  });

  it("marks the session and subagent rows that run something", async () => {
    await openRuns();
    act(() => {
      useAgentsStore.setState({
        runs: { "s-a": [agentRun({ id: "ag-1", sessionId: "s-a", description: "Fix the cart", activeWorktree: FEATURE })] },
      });
    });
    await runsAre([runView({ id: "r1" }), runView({ id: "r2", name: "storybook", worktree: FEATURE, subagentId: "ag-1" })]);

    // The marks as the sidebar's rows show them (its `RowMark` slot).
    render(
      <ul>
        <li data-row="s-a">
          <RunningIndicator sessionId="s-a" />
        </li>
        <li data-row="ag-1">
          <RunningIndicator sessionId="s-a" subagentId="ag-1" />
        </li>
        <li data-row="s-b">
          <RunningIndicator sessionId="s-b" />
        </li>
      </ul>,
    );

    const row = (id: string) => within(present(document.querySelector<HTMLElement>(`[data-row="${id}"]`)));
    expect(row("s-a").getByRole("img", { name: "1 program running: dev" })).toBeInTheDocument();
    expect(row("ag-1").getByRole("img", { name: "1 program running: storybook" })).toBeInTheDocument();
    expect(row("s-b").queryByRole("img", { name: /running/ })).not.toBeInTheDocument();
  });

  it("a click goes to the run: its owner is the context, its pane shows, its terminal takes the keyboard, its preview shows", async () => {
    const { user } = await openRuns();
    await runsAre([runView({ id: "r1", sessionId: "s-b" })]);

    await user.click(within(sidebar()).getByRole("button", { name: "dev for review, Running" }));
    await settle();

    expect(useSessionsStore.getState().activeId).toBe("s-b");
    expect(xtermOf("run:r1").focus).toHaveBeenCalled();
    expect(within(main()).getByRole("toolbar", { name: "Preview" })).toBeInTheDocument();
    expect(fakePreviewHost().shows(fakePreviewHost().previewOf("r1") ?? "")).toBe(true);
  });
});

describe("the preview pane", () => {
  async function withPreview(runs: RunView[] = [runView({ id: "r1" })]) {
    const view = await openRuns();
    await runsAre(runs);
    await press("R", { ctrlKey: true, shiftKey: true, code: "KeyR" });
    return view;
  }

  it("opens over its slot on the context's run, follows layout changes, hides under overlays", async () => {
    const { user } = await withPreview();

    expect(api.openPreview).toHaveBeenCalledWith({
      runId: "r1",
      worktree: "/work/alpha",
      bounds: { x: 600, y: 60, width: 700, height: 500 },
      visible: true,
    });
    const id = fakePreviewHost().previewOf("r1") ?? "";
    expect(fakePreviewHost().shows(id)).toBe(true);

    SLOT.width = 650;
    act(() => {
      triggerResize();
    });
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, { x: 600, y: 60, width: 650, height: 500 });
    SLOT.width = 700;

    // A dialog (the palette, in the app) is drawn over it: the native view hides until it closes.
    render(
      <Dialog defaultOpen>
        <DialogContent>
          <DialogTitle>Over the preview</DialogTitle>
          <DialogDescription>A dialog</DialogDescription>
        </DialogContent>
      </Dialog>,
    );
    await settle();
    expect(fakePreviewHost().suspended).toBe(true);
    expect(fakePreviewHost().shows(id)).toBe(false);
    await user.keyboard("{Escape}");
    await settle();
    expect(fakePreviewHost().suspended).toBe(false);
    expect(fakePreviewHost().shows(id)).toBe(true);
  });

  it("is placed in the window's pixels at any interface size, again when it changes; a device width stays exact (S3)", async () => {
    const { user } = await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";
    const showAt = async (shown: 80 | 150 | 200) => {
      act(() => {
        useInterfaceSizeStore.setState({ shown });
      });
      await settle();
    };

    await showAt(150);
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, { x: 900, y: 90, width: 1050, height: 750 });
    await showAt(80);
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, { x: 480, y: 48, width: 560, height: 400 });

    // The page is not zoomed: 375 pixels of the window are half as many of a page at 200 %.
    await showAt(200);
    await chooseWidth(user, "Mobile (375)");
    expect(main().querySelector<HTMLElement>("[data-preview-slot]")?.style.width).toBe("min(187.5px, 100%)");
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)?.width).toBe(188 + 2);
    // 700 pixels of a page at 200 % are 1400 of the window: room for a desktop's width.
    await chooseWidth(user, "Desktop (1280)");
    const pane = present(main().querySelector<HTMLElement>("[data-preview-pane]"));
    expect(within(pane).queryByText(/Shown \d+ px wide/)).toBeNull();
    await showAt(80);
    expect(within(pane).getByText(/Shown 560 px wide, not 1280/)).toBeInTheDocument();
  });

  it("leaves the strip of a hidden side panel's edge handle free, only where the page reaches that edge (S11)", async () => {
    const { user } = await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";
    const show = vi.mocked(api.setPreviewVisible);
    show.mockClear();
    // The page reaches the window's right edge, not the left one.
    vi.stubGlobal("innerWidth", SLOT.left + SLOT.width);
    const hide = async (sides: { left: boolean; right: boolean }) => {
      act(() => {
        const { left, right } = DEFAULT_PANEL_LAYOUT;
        usePanelLayoutStore.setState({ left: { ...left, collapsed: sides.left }, right: { ...right, collapsed: sides.right } });
      });
      await settle();
    };

    await hide({ left: true, right: false });
    expect(api.setPreviewBounds).not.toHaveBeenCalled();
    await hide({ left: true, right: true });
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, { x: 600, y: 60, width: 694, height: 500 });

    // CSS pixels: at 150 % the strip is 9 of the window's.
    act(() => {
      useInterfaceSizeStore.setState({ shown: 150 });
    });
    await settle();
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, { x: 900, y: 90, width: 1041, height: 750 });
    act(() => {
      useInterfaceSizeStore.setState({ shown: 100 });
    });
    await settle();

    // No handle while a pane is maximized: the page has it all.
    show.mockClear();
    act(() => {
      setMaximizedPane(PREVIEW_PANEL_ID);
    });
    await settle();
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, { x: 600, y: 60, width: 700, height: 500 });
    act(() => {
      setMaximizedPane(null);
    });
    await hide({ left: false, right: false });
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, { x: 600, y: 60, width: 700, height: 500 });
    // It moved; it never blinked.
    expect(show).not.toHaveBeenCalled();

    // A device width stays exact beside the strips: the pane asks for their room too.
    await chooseWidth(user, "Mobile (375)");
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)?.width).toBe(377);
    await hide({ left: false, right: true });
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)?.width).toBe(377 + 6);
  });

  it("is moved one call at a time, to where it should be by then: an older move never lands last", async () => {
    await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";
    let landed: () => void = () => undefined;
    vi.mocked(api.setPreviewBounds).mockImplementationOnce(() => new Promise((resolve) => { landed = resolve; }));
    vi.mocked(api.setPreviewBounds).mockClear();
    for (const width of [640, 630, 620]) {
      SLOT.width = width;
      act(() => {
        triggerResize();
      });
    }
    SLOT.width = 700;
    await settle();
    expect(vi.mocked(api.setPreviewBounds).mock.calls.map(([, rect]) => rect.width)).toEqual([640]);

    landed();
    await settle();
    expect(vi.mocked(api.setPreviewBounds).mock.calls.map(([, rect]) => rect.width)).toEqual([640, 620]);
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, { x: 600, y: 60, width: 620, height: 500 });
  });

  it("follows the context: a subagent with no run there offers to start it, the other preview hides", async () => {
    const { user } = await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";

    act(() => {
      useAgentsStore.setState({
        runs: { "s-a": [agentRun({ id: "ag-1", sessionId: "s-a", description: "Fix the cart", activeWorktree: FEATURE })] },
        selected: { sessionId: "s-a", agentId: "ag-1" },
      });
    });
    await settle();

    expect(fakePreviewHost().shows(id)).toBe(false);
    const pane = present(main().querySelector<HTMLElement>("[data-preview-pane]"));
    expect(within(pane).getByRole("status")).toHaveTextContent("Nothing runs in feature yet.");
    await user.click(within(pane).getByRole("button", { name: "Start dev here" }));
    expect(api.startRun).toHaveBeenCalledWith(expect.objectContaining({ worktree: FEATURE, subagentId: "ag-1" }));

    // Back to the session: its run's page shows again.
    act(() => {
      useAgentsStore.getState().select("s-a", null);
    });
    await settle();
    expect(fakePreviewHost().shows(id)).toBe(true);
  });

  async function chooseWidth(user: ReturnType<typeof userEvent.setup>, name: string) {
    await user.click(within(main()).getByRole("combobox", { name: "Width" }));
    await user.click(await screen.findByRole("option", { name }));
    await settle();
  }

  it("at a device width its pane cannot be narrowed past the page (annotations counted); Fill drops that", async () => {
    const { user } = await withPreview();
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)).toEqual({ width: 100, height: 100 });

    await chooseWidth(user, "Mobile (375)");
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)).toEqual({ width: 377, height: 120 + 240 });

    await user.click(within(main()).getByRole("button", { name: "Show the annotations" }));
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)).toEqual({ width: 377, height: 120 + 240 + 240 + 6 });

    await chooseWidth(user, "Fill the pane");
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)).toEqual({ width: 100, height: 120 + 120 + 240 + 6 });
    await user.click(within(main()).getByRole("button", { name: "Hide the annotations" }));
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)).toEqual({ width: 100, height: 100 });

    // The desktop preset asks for no more than the grid can spare beside a neighbour.
    await chooseWidth(user, "Desktop (1280)");
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)?.width).toBe(1400 - 120);
  });

  it("the native view never leaves the page area; narrower than its preset, a hint says so", async () => {
    const { user } = await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";

    // The pane shrank (the slot measured stale, wider than its pane): the bounds stay inside it.
    FRAME = { left: 650, top: 60, width: 500, height: 450 };
    act(() => {
      triggerResize();
    });
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, { x: 650, y: 60, width: 500, height: 450 });

    await chooseWidth(user, "Tablet (768)");
    const pane = present(main().querySelector<HTMLElement>("[data-preview-pane]"));
    expect(within(pane).getByRole("status")).toHaveTextContent("Shown 500 px wide, not 768: the window has no more room.");
    FRAME = null;
  });

  it("annotations open below the page in a resizable area that collapses; the device width stays exact", async () => {
    const { user } = await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";
    await chooseWidth(user, "Mobile (375)");
    SLOT.width = 375;
    FRAME = { left: 600, top: 60, width: 700, height: 500 };

    await user.click(within(main()).getByRole("button", { name: "Show the annotations" }));
    act(() => {
      triggerResize();
    });
    const body = present(main().querySelector<HTMLElement>("[data-preview-body]"));
    const [page, splitter, below] = [...body.children];
    expect(page?.querySelector("[data-preview-slot]")).not.toBeNull();
    expect(splitter).toHaveAttribute("role", "separator");
    expect(within(present(below as HTMLElement)).getByRole("region", { name: "Annotations" })).toBeInTheDocument();
    expect(api.setPreviewBounds).toHaveBeenLastCalledWith(id, expect.objectContaining({ width: 375 }));

    const handle = screen.getByRole("separator", { name: "Resize the annotations" });
    expect(handle).toHaveAttribute("aria-valuenow", "240");
    handle.focus();
    await user.keyboard("{ArrowUp}");
    expect(handle).toHaveAttribute("aria-valuenow", "256");
    await user.keyboard("{Shift>}{ArrowDown}{/Shift}");
    expect(handle).toHaveAttribute("aria-valuenow", "192");
    expect(paneMinimumSize(alpha.id, PREVIEW_PANEL_ID)).toEqual({ width: 377, height: 120 + 240 + 192 + 6 });

    await user.click(within(main()).getByRole("button", { name: "Hide the annotations" }));
    expect(main().querySelector("[data-preview-body] [role='separator']")).toBeNull();
    expect(within(main()).getByRole("button", { name: "Show the annotations" })).toHaveAttribute("aria-pressed", "false");
    SLOT.width = 700;
  });

  it("the annotations splitter announces how far it goes; a cancelled drag lets go of it", async () => {
    BODY = { left: 600, top: 100, width: 700, height: 600 };
    const { user } = await withPreview();
    await user.click(within(main()).getByRole("button", { name: "Show the annotations" }));
    act(() => {
      triggerResize();
    });
    const handle = screen.getByRole("separator", { name: "Resize the annotations" });
    // The page keeps its least height (120) above the splitter (6).
    expect(handle).toHaveAttribute("aria-valuemax", String(600 - 120 - 6));
    expect(handle).toHaveAttribute("aria-valuemin", "120");

    fireEvent.pointerDown(handle, { button: 0, pointerId: 1, clientY: 460 });
    fireEvent.pointerMove(handle, { pointerId: 1, clientY: 400 });
    expect(handle).toHaveAttribute("aria-valuenow", "300");
    expect(handle).toHaveAttribute("data-dragging");
    fireEvent.pointerCancel(handle, { pointerId: 1 });
    fireEvent.pointerMove(handle, { pointerId: 1, clientY: 300 });

    expect(handle).not.toHaveAttribute("data-dragging");
    expect(handle).toHaveAttribute("aria-valuenow", "300");
    expect(document.body.style.cursor).toBe("");
  });

  it("the URL bar and back / forward / reload drive the page; its navigation comes back", async () => {
    const { user } = await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";
    act(() => {
      fakeRunsEvents.previewNavigated({ previewId: id, url: "http://localhost:5173/cart", title: "Cart", canGoBack: true, canGoForward: false });
    });
    const toolbar = within(main()).getByRole("toolbar", { name: "Preview" });
    const address = within(toolbar).getByRole("textbox", { name: "Address" });
    expect(address).toHaveValue("http://localhost:5173/cart");
    expect(within(toolbar).getByRole("button", { name: "Forward" })).toBeDisabled();

    await user.click(within(toolbar).getByRole("button", { name: "Back" }));
    expect(api.navigatePreview).toHaveBeenLastCalledWith(id, { kind: "back" });
    await user.clear(address);
    await user.type(address, "http://localhost:5173/login{Enter}");
    expect(api.navigatePreview).toHaveBeenLastCalledWith(id, { kind: "url", url: "http://localhost:5173/login" });
  });

  it("Element marks an element: its annotation has the snapshot, selector, size, source and a note; Send types it into the session", async () => {
    const { user } = await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";
    const toolbar = within(main()).getByRole("toolbar", { name: "Preview" });

    const element = within(toolbar).getByRole("button", { name: "Mark an element" });
    expect(element).toHaveAttribute("title", "Mark an element (Ctrl+Shift+G)");
    await user.click(element);
    expect(api.startPreviewPicking).toHaveBeenCalledWith(id, "element");
    expect(within(main()).getByText(/click an element to mark it/)).toBeInTheDocument();

    act(() => {
      fakeRunsEvents.previewPicked({
        previewId: id,
        snapshotPath: "/data/preview/snapshots/buy.png",
        pick: {
          kind: "element",
          url: "http://localhost:5173/cart",
          element: {
            selector: "main > button.buy",
            tag: "button",
            elementId: null,
            classes: ["buy"],
            rect: { x: 1, y: 2, width: 120, height: 32 },
            width: 120,
            height: 32,
            text: "Buy",
            source: "src/Cart.tsx:42",
          },
        },
      });
    });
    await settle();

    expect(within(toolbar).getByRole("button", { name: "Show the annotations" })).toHaveTextContent("Annotations (1)");
    const panel = within(main()).getByRole("region", { name: "Annotations" });
    const item = within(panel).getByRole("listitem");
    expect(item).toHaveTextContent("main > button.buy");
    expect(item).toHaveTextContent("120×32");
    expect(item).toHaveTextContent("Source: src/Cart.tsx:42");
    expect(within(item).getByRole("img", { name: "Snapshot of the annotation" })).toHaveAttribute("src", "data:image/png;base64,AAAA");
    expect(api.readPreviewSnapshot).toHaveBeenCalledWith("/data/preview/snapshots/buy.png");
    await user.type(within(item).getByRole("textbox", { name: "Note for the agent" }), "Make it green");

    await user.click(within(panel).getByRole("button", { name: "Send to session" }));
    expect(api.sendPreviewAnnotations).toHaveBeenCalledWith({
      sessionId: "s-a",
      subagentId: null,
      worktree: "/work/alpha",
      annotations: [
        {
          imagePath: "/data/preview/snapshots/buy.png",
          url: "http://localhost:5173/cart",
          selector: "main > button.buy",
          width: 120,
          height: 32,
          source: "src/Cart.tsx:42",
          note: "Make it green",
        },
      ],
      note: null,
    });
    await settle();
    expect(useToastsStore.getState().toasts.at(-1)?.message).toBe(
      "1 annotation typed into Claude 1's prompt. Review it and press Enter there.",
    );
    expect(within(panel).queryByRole("listitem")).not.toBeInTheDocument();
  });

  it("a webview that takes no snapshots (macOS) turns Capture off and says why; marking stays", async () => {
    fakePreviewHost().capturing = false;
    const { user } = await withPreview();
    const unavailable = "Capturing the page is not available on this system yet";

    const region = within(main()).getByRole("button", { name: "Capture a region" });
    expect(region).toBeDisabled();
    expect(region).toHaveAttribute("title", unavailable);
    expect(within(main()).getByRole("button", { name: "Mark an element" })).toBeEnabled();
    await user.click(within(main()).getByRole("button", { name: "Show the annotations" }));
    const view = within(main()).getByRole("button", { name: "Capture the whole view" });
    expect(view).toBeDisabled();
    expect(view).toHaveAttribute("title", unavailable);
  });

  it("a subagent's run sends to its parent session naming it; a queued delivery says so", async () => {
    const { user } = await openRuns();
    act(() => {
      useAgentsStore.setState({
        runs: { "s-a": [agentRun({ id: "ag-1", sessionId: "s-a", description: "Fix the cart", activeWorktree: FEATURE })] },
        selected: { sessionId: "s-a", agentId: "ag-1" },
      });
    });
    await runsAre([runView({ id: "r2", worktree: FEATURE, subagentId: "ag-1" })]);
    await press("R", { ctrlKey: true, shiftKey: true, code: "KeyR" });
    vi.mocked(api.sendPreviewAnnotations).mockResolvedValueOnce({ delivery: "queued", message: "" });
    const id = fakePreviewHost().previewOf("r2") ?? "";

    await user.click(within(main()).getByRole("button", { name: "Capture a region" }));
    expect(api.startPreviewPicking).toHaveBeenCalledWith(id, "region");
    act(() => {
      fakeRunsEvents.previewPicked({ previewId: id, snapshotPath: "/s/r.png", pick: { kind: "region", url: "http://localhost:5173/", rect: { x: 0, y: 0, width: 40, height: 30 } } });
    });
    await settle();
    await user.click(within(main()).getByRole("button", { name: "Send to session" }));

    expect(api.sendPreviewAnnotations).toHaveBeenCalledWith(expect.objectContaining({ sessionId: "s-a", subagentId: "ag-1", worktree: FEATURE }));
    await settle();
    expect(useToastsStore.getState().toasts.at(-1)?.message).toBe(
      "Claude 1 is working: 1 annotation about Fix the cart waits until its turn ends.",
    );
  });

  it("Esc in its toolbar stops marking; app shortcuts pressed in the page run as in the app", async () => {
    const { user } = await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";
    const toolbar = within(main()).getByRole("toolbar", { name: "Preview" });
    await user.click(within(toolbar).getByRole("button", { name: /Mark an element/ }));
    expect(fakePreviewHost().previews.get(id)?.picking).toBe("element");

    fireEvent.keyDown(within(toolbar).getByRole("button", { name: /Mark an element/ }), { key: "Escape" });
    await settle();
    expect(api.stopPreviewPicking).toHaveBeenCalledWith(id);

    // Ctrl+Shift+G pressed while the page has the keyboard: Element mode again, through the registry.
    act(() => {
      fakeRunsEvents.previewKeyPressed({ previewId: id, key: "G", ctrl: true, shift: true, alt: false, meta: false });
    });
    await settle();
    expect(api.startPreviewPicking).toHaveBeenLastCalledWith(id, "element");
    // Keys the registry does not claim stay in the page.
    act(() => {
      fakeRunsEvents.previewKeyPressed({ previewId: id, key: "Q", ctrl: true, shift: true, alt: false, meta: false });
    });
    await settle();
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("closes the page of a run that ended and offers to start it again", async () => {
    await withPreview();
    const id = fakePreviewHost().previewOf("r1") ?? "";
    await runsAre([runView({ id: "r1", status: "stopped" })]);

    expect(api.closePreview).toHaveBeenCalledWith(id);
    const pane = present(main().querySelector<HTMLElement>("[data-preview-pane]"));
    expect(within(pane).getByRole("status")).toHaveTextContent("dev is not running.");
    expect(within(pane).getByRole("button", { name: "Start dev again" })).toBeInTheDocument();
  });
});

describe("Project settings → Run", () => {
  /** The Run page of alpha's settings, for s-a's work context (StrictMode, as `main.tsx`). */
  async function openRunSettings() {
    render(
      <StrictMode>
        <RunSettingsPage project={alpha} context={workContext({ projectId: alpha.id, sessionId: "s-a", cwd: alpha.root })} />
      </StrictMode>,
    );
    await settle();
    return screen.getByRole("region", { name: "Run configurations" });
  }

  it("lists detected and saved configurations; adds one with its command, folder, env, port and URL pattern", async () => {
    const user = userEvent.setup();
    vi.mocked(api.saveRunConfiguration).mockResolvedValue(present(configurations[2]));
    const page = await openRunSettings();

    const list = within(page).getByRole("list", { name: "Run configurations" });
    expect(within(list).getAllByRole("listitem").map((row) => row.textContent)).toEqual([
      "devDetectedScriptpnpm dev",
      "web: devDetectedScriptapps/web $ pnpm web: dev",
      "apiYoursYourscargo run",
    ]);

    await user.click(within(page).getByRole("button", { name: "Add configuration" }));
    const form = within(page).getByRole("form", { name: "New configuration" });
    await paste(user, within(form).getByLabelText("Name"), "storybook");
    await paste(user, within(form).getByLabelText("Command"), "pnpm storybook --port $PORT");
    await paste(user, within(form).getByLabelText("Folder"), "apps/web");
    await user.click(within(form).getByRole("button", { name: "Add variable" }));
    await paste(user, within(form).getByRole("textbox", { name: "Variable" }), "BROWSER");
    await paste(user, within(form).getByRole("textbox", { name: "Value" }), "none");
    await paste(user, within(form).getByLabelText("Port variable"), "PORT");
    await paste(user, within(form).getByLabelText("Default port"), "6006");
    await user.click(within(form).getByRole("button", { name: "Save" }));

    expect(api.saveRunConfiguration).toHaveBeenCalledWith({
      projectId: "p-alpha",
      key: null,
      name: "storybook",
      command: "pnpm storybook --port $PORT",
      cwd: "apps/web",
      env: [{ name: "BROWSER", value: "none" }],
      port: { var: "PORT", defaultPort: 6006 },
      urlPattern: null,
    });
  });

  it("says what is missing before saving; deletes a saved one", async () => {
    const user = userEvent.setup();
    const page = await openRunSettings();

    await user.click(within(page).getByRole("button", { name: "Add configuration" }));
    await user.click(within(page).getByRole("button", { name: "Save" }));
    expect(within(page).getByRole("alert")).toHaveTextContent("Give it a name and a command.");
    expect(api.saveRunConfiguration).not.toHaveBeenCalled();

    await user.click(within(page).getByRole("button", { name: "Delete api" }));
    expect(api.deleteRunConfiguration).toHaveBeenCalledWith("p-alpha", "user:1");
  });
});

describe("run shortcuts", () => {
  const ids: ShortcutId[] = ["run.start", "run.stop", "preview.open", "preview.elementMode"];

  it("are global, safe over the terminal, and free of conflicts", () => {
    for (const id of ids) {
      expect(getShortcut(id).scope).toBe("global");
      const binding = effectiveBinding(id);
      expect(binding).not.toBeNull();
      if (!binding) continue;
      expect(isTerminalSafeBinding(binding)).toBe(true);
      expect(bindingConflicts(id, binding)).toEqual([]);
    }
  });
});
