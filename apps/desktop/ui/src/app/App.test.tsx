import { resetAppBackend } from "@/app/testing/appBackend";
import { act, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { changeSet, fakeDiffEditors, fileChange } from "@/features/changes/testing";
import { emitDocumentsChanged, sessionDocument } from "@/features/documents/testing";
import { alpha, beta } from "@/features/projects/testing";
import { session, type RestorableSession } from "@/features/sessions/testing";
import { resetPaneGrids } from "@/features/workbench/testing";
import { useAppearanceStore } from "@/features/layout";
import { useAppSettingsStore } from "@/features/settings";
import { pingBackend } from "@/shared/adapters/backend";
import { i18n } from "@/shared/i18n";
import { resetShortcutHandlers } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { pngOf } from "@/shared/testing/pictures";
import { renderApp as renderRoot } from "@/shared/testing/renderApp";
import { flushPromises } from "@/shared/testing/settle";
import type { StorageStatus } from "@/features/storage/testing";
import { fakeXterms, resetTerminalPool } from "@/features/terminals/testing";
import { installFakeBackend, sddBackend } from "@/features/workflows/testing";
import { App } from "./App";

/**
 * `App` itself, the composition root: what it decides and wires — the shell's regions and the
 * welcome screen or the workspace, the storage gate and the startup restore, the dialogs and global
 * shortcuts it mounts (also while a terminal has the keyboard), the hooks it starts (notification
 * texts), the language setting reaching the whole UI, and the status bar's backend check it defines.
 * Each feature's behaviour is tested at its own boundary; scenarios that need the composed app (the
 * panels following the active session) are in `integration.test.tsx`.
 */

vi.mock("@/features/changes/adapters/diffEditorFactory", async () => (await import("@/features/changes/adapters/diffEditorFactory.fake")).mockDiffEditorFactory());
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());
// The backend's ping never settles unless a test answers it.
vi.mock("@/shared/adapters/backend", () => ({ pingBackend: vi.fn(() => new Promise<string>(() => undefined)) }));

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
const documentsApi = await vi.importMock<typeof import("@/features/documents/adapters/documentsApi")>("@/features/documents/adapters/documentsApi");
const filesApi = await vi.importMock<typeof import("@/features/files/adapters/filesApi")>("@/features/files/adapters/filesApi");
const projectsApi = await vi.importMock<typeof import("@/features/projects/adapters/projectsApi")>("@/features/projects/adapters/projectsApi");
const restoreApi = await vi.importMock<typeof import("@/features/sessions/adapters/restoreApi")>("@/features/sessions/adapters/restoreApi");
const sessionsApi = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");
const statusApi = await vi.importMock<typeof import("@/features/session-status/adapters/sessionStatusApi")>(
  "@/features/session-status/adapters/sessionStatusApi",
);
const settingsApi = await vi.importMock<typeof import("@/features/settings/adapters/settingsApi")>("@/features/settings/adapters/settingsApi");
const storageApi = await vi.importMock<typeof import("@/features/storage/adapters/storageApi")>("@/features/storage/adapters/storageApi");
const workflowsApi = await vi.importMock<typeof import("@/features/workflows/adapters/workflowsApi")>("@/features/workflows/adapters/workflowsApi");

const alphaSession = session("s-1", { name: null, terminalId: "t-1" });

function picks(project: typeof alpha) {
  vi.mocked(projectsApi.pickFolder).mockResolvedValueOnce(project.root);
  vi.mocked(projectsApi.openProject).mockResolvedValueOnce(project);
}

/** Renders the app (StrictMode, as `main.tsx`) and lets the open-projects load settle. */
async function renderApp() {
  return (await renderRoot(App)).view;
}

const sidebar = () => screen.getByRole("complementary", { name: "Projects and sessions" });
const ctrlShiftO = () =>
  new KeyboardEvent("keydown", { key: "O", ctrlKey: true, shiftKey: true, bubbles: true, cancelable: true });

beforeEach(() => {
  resetAppBackend();
  for (const reset of [
    resetPaneGrids,
    resetTerminalPool,
    resetShortcutHandlers,
  ]) {
    reset();
  }
  fakeXterms.length = 0;
  fakeDiffEditors.length = 0;
  installFakeResizeObserver();
  vi.mocked(changesApi.listChanges).mockResolvedValue(
    changeSet({ uncommitted: [fileChange("src/app.ts", "modified", { additions: 2, deletions: 1 })] }),
  );
  installFakeBackend(workflowsApi, sddBackend());
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("the interface size", () => {
  it("changes a step from the command palette (S5)", async () => {
    const user = userEvent.setup();
    await renderApp();
    // The keyboard goes back to where it was (a terminal, usually).
    const settings = screen.getByRole("button", { name: "Settings" });
    settings.focus();
    await user.keyboard("{Control>}{Shift>}k{/Shift}{/Control}");
    await user.click(await screen.findByRole("option", { name: /Zoom in/ }));
    expect(useAppearanceStore.getState().interfaceSize).toBe(110);
    await waitFor(() => {
      expect(settings).toHaveFocus();
    });
  });
});

describe("App shell", () => {
  beforeEach(() => {
    vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
  });

  it("renders the sidebar (files over sessions), the pane grid, right panel and status bar; no tab bar", async () => {
    await renderApp();

    const headings = within(sidebar()).getAllByRole("heading", { level: 2 }).map((h) => h.textContent);
    // The files section's tree names the active project's folder.
    expect(headings).toEqual(["Files", "alpha", "Sessions"]);
    expect(screen.queryByRole("navigation", { name: "Sessions" })).not.toBeInTheDocument();
    expect(screen.queryByRole("tablist", { name: "Sessions" })).not.toBeInTheDocument();
    expect(screen.getByRole("main")).toHaveTextContent("No session open");
    expect(screen.getByRole("complementary", { name: "Side panel" })).toBeInTheDocument();
    expect(screen.getByRole("contentinfo", { name: "Status bar" })).toHaveTextContent(
      "No active session",
    );
  });

  it("shows the right panel tabs Changes | PRs | Subagents | Artifacts | Documents | Skills, Changes first (files moved left)", async () => {
    await renderApp();
    const panel = within(screen.getByRole("complementary", { name: "Side panel" }));

    const tabs = panel.getAllByRole("tab").map((tab) => tab.textContent);
    expect(tabs).toEqual(["Changes", "PRs", "Subagents", "Artifacts", "Documents", "Skills"]);
    expect(panel.getByRole("tab", { name: "Changes" })).toHaveAttribute("aria-selected", "true");

    await userEvent.click(panel.getByRole("tab", { name: "Subagents" }));
    expect(panel.getByRole("tab", { name: "Subagents" })).toHaveAttribute("aria-selected", "true");
    expect(panel.getByRole("tabpanel")).toHaveTextContent("Select a session to see its subagents");
  });

  it("shows the active session's file tree on top of the sidebar; Esc from it focuses its terminal", async () => {
    vi.mocked(sessionsApi.listOpenSessions).mockResolvedValue([alphaSession]);
    await renderApp();

    const tree = within(sidebar()).getByRole("tree", { name: "Files" });
    expect(filesApi.listDirectory).toHaveBeenCalledWith(alpha.root, alpha.root, {
      showHidden: true,
      showIgnored: true,
    });
    expect(filesApi.watchRoot).toHaveBeenCalledWith(alpha.root);

    const focusBefore = fakeXterms[0]?.focus.mock.calls.length ?? 0;
    await userEvent.type(tree, "{Escape}");
    expect(fakeXterms[0]?.focus.mock.calls.length).toBeGreaterThan(focusBefore);
  });

  it("shows key hints from the shortcut registry", async () => {
    await renderApp();

    expect(within(sidebar()).getByLabelText("Ctrl+Shift+O")).toBeInTheDocument();
    expect(within(sidebar()).getByRole("button", { name: "New session" })).toHaveAttribute(
      "title",
      "New session (Ctrl+Shift+T)",
    );
    expect(within(screen.getByRole("main")).getByLabelText("Ctrl+Shift+T")).toBeInTheDocument();
  });

  it("re-renders in Spanish when the language setting changes", async () => {
    await renderApp();

    await act(() => useAppSettingsStore.getState().setUiLanguage("es"));

    expect(screen.getByRole("heading", { name: "Sesiones" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Archivos" })).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "Cambios" })).toBeInTheDocument();
    expect(screen.getByRole("main")).toHaveTextContent("Nueva sesión");
    expect(document.documentElement.lang).toBe("es");
    expect(settingsApi.updateSettings).toHaveBeenCalledWith({ general: { uiLanguage: "es" } });
  });
});

describe("what the app mounts at startup", () => {
  it("sends the OS notification texts at startup", async () => {
    await renderApp();

    expect(statusApi.setNotificationTexts).toHaveBeenCalled();
  });
});

describe("projects in the app", () => {
  it("starts on the welcome screen, with no terminal, when no project is open", async () => {
    await renderApp();

    expect(within(screen.getByRole("main")).getByRole("heading", { name: "Welcome" })).toBeInTheDocument();
    expect(within(screen.getByRole("main")).queryByRole("region")).not.toBeInTheDocument();
    expect(fakeXterms).toHaveLength(0);
    expect(within(sidebar()).getByText("No projects yet")).toBeInTheDocument();
  });

  it("Open folder… opens the project in the sidebar; no terminal starts until a session does", async () => {
    picks(alpha);
    await renderApp();

    await userEvent.click(within(screen.getByRole("main")).getByRole("button", { name: /Open folder…/ }));

    const groups = within(within(sidebar()).getByRole("list", { name: "Open projects" })).getAllByRole("listitem");
    expect(groups.map((g) => g.getAttribute("aria-label"))).toEqual(["alpha"]);
    expect(screen.queryByRole("heading", { name: "Welcome" })).not.toBeInTheDocument();
    expect(screen.getByRole("main")).toHaveTextContent("No session open");
    expect(fakeXterms).toHaveLength(0);
  });

  it("Ctrl+Shift+O opens another folder, grouped under its own project", async () => {
    vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
    picks(beta);
    await renderApp();

    await act(async () => {
      document.body.dispatchEvent(ctrlShiftO());
      await flushPromises();
    });

    expect(projectsApi.pickFolder).toHaveBeenCalledTimes(1);
    const groups = within(within(sidebar()).getByRole("list", { name: "Open projects" })).getAllByRole("listitem");
    expect(groups.map((g) => g.getAttribute("aria-label"))).toEqual(["alpha", "beta"]);
    expect(within(sidebar()).getByRole("button", { name: "beta" })).toHaveAttribute("aria-current", "true");
  });

  it("Ctrl+Shift+O works while the terminal has the keyboard, and opens one picker only", async () => {
    vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
    vi.mocked(sessionsApi.listOpenSessions).mockResolvedValue([alphaSession]);
    picks(beta);
    await renderApp();
    const keyHandler = fakeXterms[0]?.keyHandler;
    const host = fakeXterms[0]?.parent;
    if (!keyHandler || !host) throw new Error("terminal not mounted");

    await act(async () => {
      // As xterm does: its key handler sees the event first, then the event bubbles out of the terminal.
      const event = ctrlShiftO();
      expect(keyHandler(event)).toBe(false);
      host.dispatchEvent(event);
      await flushPromises();
    });

    expect(projectsApi.pickFolder).toHaveBeenCalledTimes(1);
    expect(within(sidebar()).getByRole("listitem", { name: "beta" })).toBeInTheDocument();
  });

  it("closing the last project goes back to the welcome screen", async () => {
    vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
    await renderApp();

    await userEvent.click(within(sidebar()).getByRole("button", { name: "Close project alpha" }));

    expect(projectsApi.closeProject).toHaveBeenCalledWith(alpha.id);
    expect(screen.getByRole("heading", { name: "Welcome" })).toBeInTheDocument();
  });

  it("shows why opening another folder failed in the sidebar", async () => {
    vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
    vi.mocked(projectsApi.pickFolder).mockResolvedValueOnce("/work/gone");
    vi.mocked(projectsApi.openProject).mockRejectedValueOnce({ kind: "pathNotFound", message: "x" });
    await renderApp();

    await userEvent.click(within(sidebar()).getByRole("button", { name: /Open folder…/ }));

    expect(within(sidebar()).getByRole("alert")).toHaveTextContent("The folder does not exist.");
  });
});

describe("startup: storage and restore (M2)", () => {
  const failed: StorageStatus = {
    kind: "failed",
    error: "migration 20261201000000 failed",
    restoredBackupPath: "/data/state.db.bak-1",
    databasePath: "/data/state.db",
    logDir: "/data/logs",
  };
  const newer: StorageStatus = {
    kind: "newerThanApp",
    databaseVersion: "20270101000000",
    appVersion: "20261201000000",
    databasePath: "/data/state.db",
  };
  const session: RestorableSession = {
    id: "s1",
    name: "fix login",
    provider: "claude",
    projectId: beta.id,
    projectName: beta.name,
    projectRoot: beta.root,
    projectOpen: false,
    cwd: beta.root,
    status: { state: "interrupted" },
    lastActiveAt: Date.now(),
    restorable: true,
    notRestorableReason: null,
  };

  it("a failed database startup shows only its screen, until the user continues without saving", async () => {
    vi.mocked(storageApi.getStorageStatus).mockResolvedValue(failed);
    await renderApp();

    expect(screen.getByRole("heading", { name: "Your saved data could not be opened" })).toBeInTheDocument();
    expect(screen.queryByRole("complementary", { name: "Projects and sessions" })).not.toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Continue without saving" }));

    expect(sidebar()).toBeInTheDocument();
    expect(screen.getByRole("status", { name: "Saving is off" })).toBeInTheDocument();
    expect(restoreApi.listRestorableSessions).not.toHaveBeenCalled();
  });

  it("a database newer than the app: the app runs under a banner, and offers no restore", async () => {
    vi.mocked(storageApi.getStorageStatus).mockResolvedValue(newer);
    vi.mocked(restoreApi.listRestorableSessions).mockResolvedValue([session]);
    await renderApp();

    expect(screen.getByRole("status", { name: "Saving is off" })).toHaveTextContent("newer version");
    expect(sidebar()).toBeInTheDocument();
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("offers the sessions of the previous run; restoring reads the open projects again", async () => {
    vi.mocked(restoreApi.listRestorableSessions).mockResolvedValue([session]);
    vi.mocked(restoreApi.restoreSession).mockResolvedValue({
      id: "s1",
      projectId: beta.id,
      provider: "claude",
      name: "fix login",
      cwd: beta.root,
      providerSessionId: "uuid",
      status: { state: "running" },
      tabOrder: 0,
      launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
      dangerous: false,
    });
    await renderApp();
    vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([beta]);

    const dialog = screen.getByRole("dialog", { name: "Restore your sessions" });
    expect(within(dialog).getByRole("checkbox", { name: "fix login" })).toBeChecked();
    await userEvent.click(within(dialog).getByRole("button", { name: "Restore selected" }));

    expect(restoreApi.restoreSession).toHaveBeenCalledWith(
      { sessionId: "s1", cols: 80, rows: 24 },
      expect.any(Function),
    );
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(within(sidebar()).getByRole("listitem", { name: "beta" })).toBeInTheDocument();
  });
});

describe("dialogs the app mounts", () => {
  beforeEach(() => {
    vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
    vi.mocked(sessionsApi.listOpenSessions).mockResolvedValue([alphaSession]);
  });

  it("Ctrl+Shift+L opens the plans index while the session's terminal has the keyboard", async () => {
    await renderApp();
    const keyHandler = fakeXterms[0]?.keyHandler;
    const host = fakeXterms[0]?.parent;
    if (!keyHandler || !host) throw new Error("terminal not mounted");
    const ctrlShiftL = new KeyboardEvent("keydown", {
      key: "L",
      ctrlKey: true,
      shiftKey: true,
      bubbles: true,
      cancelable: true,
    });

    await act(async () => {
      expect(keyHandler(ctrlShiftL)).toBe(false);
      host.dispatchEvent(ctrlShiftL);
      await flushPromises();
    });

    expect(await screen.findByRole("dialog", { name: "Plans index" })).toBeInTheDocument();
    expect(workflowsApi.listPlans).toHaveBeenCalledWith(alpha.root);
  });
});

describe("a session's documents", () => {
  const SHOT = "/tmp/shots/home.png";
  const panel = () => within(screen.getByRole("complementary", { name: "Side panel" }));

  beforeEach(() => {
    vi.mocked(projectsApi.listOpenProjects).mockResolvedValue([alpha]);
    vi.mocked(sessionsApi.listOpenSessions).mockResolvedValue([alphaSession]);
    vi.mocked(documentsApi.listDocuments).mockResolvedValue([sessionDocument(SHOT)]);
    vi.mocked(documentsApi.readDocument).mockResolvedValue({ kind: "image", data: pngOf() });
  });

  it("are counted on their tab, come with Ctrl+Shift+S and open in a pane beside the terminal; Esc goes back to it", async () => {
    const user = userEvent.setup();
    await renderApp();
    emitDocumentsChanged({ sessionId: "s-1", added: [SHOT] });
    expect(panel().getByRole("tab", { name: "Documents, 1 new" })).toHaveAttribute("aria-selected", "false");

    await user.keyboard("{Control>}{Shift>}s{/Shift}{/Control}");
    expect(panel().getByRole("tab", { name: "Documents" })).toHaveAttribute("aria-selected", "true");
    const row = panel().getByRole("button", { name: /^home\.png/ });
    await waitFor(() => {
      expect(row).toHaveFocus();
    });

    await user.keyboard("{Enter}");
    const main = within(screen.getByRole("main"));
    const document = await main.findByRole("document", { name: "home.png, read only" });
    expect(main.getByRole("region", { name: "home.png" })).toBeInTheDocument();
    expect(fakeXterms[0]?.parent).toBeVisible();
    await waitFor(() => {
      expect(document).toHaveFocus();
    });

    const focuses = vi.mocked(fakeXterms[0]?.focus ?? vi.fn()).mock.calls.length;
    await user.keyboard("{Escape}");
    expect(vi.mocked(fakeXterms[0]?.focus ?? vi.fn()).mock.calls.length).toBeGreaterThan(focuses);

    await user.click(main.getByRole("button", { name: "Close home.png" }));
    expect(main.queryByRole("document")).not.toBeInTheDocument();
  });

  it("open a path clicked in the terminal, outside the project too", async () => {
    vi.mocked(documentsApi.recordPrintedPath).mockResolvedValue(sessionDocument(SHOT));
    await renderApp();
    expect(documentsApi.recordPrintedPath).not.toHaveBeenCalled();

    act(() => {
      fakeXterms[0]?.parent?.dispatchEvent(new CustomEvent("terminal-file", { bubbles: true, detail: "/tmp/shots/home.png:1" }));
    });

    expect(await screen.findByRole("document", { name: "home.png, read only" })).toBeInTheDocument();
    expect(documentsApi.recordPrintedPath).toHaveBeenCalledExactlyOnceWith("s-1", "/tmp/shots/home.png:1");
  });

  it("ask before the system opens what a link of the terminal leads to", async () => {
    vi.mocked(documentsApi.recordPrintedPath).mockResolvedValue(sessionDocument("/tmp/x.pdf"));
    await renderApp();

    act(() => {
      fakeXterms[0]?.parent?.dispatchEvent(new CustomEvent("terminal-file", { bubbles: true, detail: "file:///tmp/x.pdf" }));
    });

    expect(await screen.findByRole("alertdialog", { name: "Open with another program?" })).toHaveTextContent("/tmp/x.pdf");
    expect(documentsApi.openWithSystem).not.toHaveBeenCalled();
  });
});

describe("the status bar's backend check (wired by the composition root)", () => {
  const ping = vi.mocked(pingBackend);
  const statusBar = () => within(screen.getByRole("contentinfo", { name: "Status bar" }));

  it("pings the backend and shows its reply", async () => {
    ping.mockResolvedValue("pong");

    await renderRoot(App);

    expect(await statusBar().findByText("Backend: pong")).toBeInTheDocument();
    expect(ping).toHaveBeenCalled();
  });

  it("says the backend is unavailable when the ping fails", async () => {
    ping.mockRejectedValue(new Error("no IPC outside Tauri"));

    await renderRoot(App);

    expect(await statusBar().findByText("Backend unavailable")).toBeInTheDocument();
  });

  it("translates the backend status", async () => {
    ping.mockRejectedValue(new Error("no IPC outside Tauri"));
    await renderRoot(App);
    const bar = statusBar();
    await bar.findByText("Backend unavailable");

    await act(() => i18n.changeLanguage("es"));

    expect(bar.getByText("Backend no disponible")).toBeInTheDocument();
  });
});
