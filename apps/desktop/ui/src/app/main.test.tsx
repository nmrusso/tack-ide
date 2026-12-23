import { resetAppBackend } from "@/app/testing/appBackend";
import { act, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { changeSet } from "@/features/changes/testing";
import { alpha, seedOpenProjects } from "@/features/projects/testing";
import { seedOpenSessions, session } from "@/features/sessions/testing";
import { resetTerminalPool } from "@/features/terminals/testing";
import { resetPaneGrids } from "@/features/workbench/testing";
import { installFakeBackend, PLAN_PATH, progressOf, sddBackend, task } from "@/features/workflows/testing";
import { useAppearanceStore } from "@/features/layout";
import { setWebviewZoom } from "@/shared/adapters/webviewZoom";
import { resetShortcutHandlers } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { installFakeSystemColorScheme } from "@/shared/testing/fakeSystemColorScheme";
import { resetStores } from "@/shared/testing/resetStores";
import { settle } from "@/shared/testing/settle";

/**
 * The real entry (`main.tsx`, its own React root): a task file rewritten with a text that held the
 * window and emptied it, while its tab is in front, and the starts after it.
 */

vi.mock("@/features/changes/adapters/diffEditorFactory", async () => (await import("@/features/changes/adapters/diffEditorFactory.fake")).mockDiffEditorFactory());
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());
vi.mock("@/shared/adapters/windowTheme", () => ({ setWindowTheme: vi.fn(() => Promise.resolve()) }));
vi.mock("@/shared/adapters/webviewZoom", () => ({ setWebviewZoom: vi.fn(() => Promise.resolve()) }));
vi.mock("@/shared/adapters/windowMonitor", () => ({
  readWindowMonitor: vi.fn(() => Promise.resolve(null)),
  onWindowMonitorChange: vi.fn(() => Promise.resolve(() => undefined)),
}));
vi.mock("@/shared/adapters/backend", () => ({ pingBackend: vi.fn(() => new Promise<string>(() => undefined)) }));
/** The roots `main.tsx` creates, so a test ends each one as closing the window would. */
const roots = vi.hoisted((): { unmount: () => void }[] => []);
vi.mock("react-dom/client", async (importOriginal) => {
  const actual = await importOriginal<typeof import("react-dom/client")>();
  const createRoot: typeof actual.createRoot = (...args) => {
    const root = actual.createRoot(...args);
    roots.push(root);
    return root;
  };
  return { ...actual, default: { ...actual, createRoot }, createRoot };
});

const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
const workflowsApi = await vi.importMock<typeof import("@/features/workflows/adapters/workflowsApi")>("@/features/workflows/adapters/workflowsApi");

const NESTED = `${"> ".repeat(6_000)}x`;
const backend = sddBackend();

function writeTask(text: string) {
  const tasks = [task(text, "inProgress", 0, 3)];
  for (const [path, list] of Object.entries(backend.taskLists)) backend.taskLists[path] = { ...list, tasks, progress: progressOf(tasks) };
}

/** Runs `main.tsx` again, as a new window does. */
async function start() {
  document.body.innerHTML = '<div id="root"></div>';
  const entry = new URL("./main.tsx", import.meta.url).pathname;
  await act(async () => {
    await import(/* @vite-ignore */ `${entry}?start=${String(roots.length)}`);
  });
  await settle();
}

function close() {
  act(() => {
    roots.at(-1)?.unmount();
  });
}

const artifactsTab = () => screen.getByRole("tab", { name: "Artifacts" });
function expectWindow() {
  expect(screen.getByRole("complementary", { name: "Projects and sessions" })).toHaveTextContent("build");
  expect(screen.getByRole("contentinfo", { name: "Status bar" })).toBeInTheDocument();
  expect(document.querySelector('[data-terminal-key="s-1"]')).not.toBeNull();
}

beforeEach(() => {
  resetAppBackend();
  for (const reset of [resetPaneGrids, resetTerminalPool, resetShortcutHandlers]) reset();
  installFakeResizeObserver();
  installFakeSystemColorScheme("dark");
  writeTask("Fine **task**");
  installFakeBackend(workflowsApi, backend);
  vi.mocked(changesApi.listChanges).mockResolvedValue(changeSet({ uncommitted: [] }));
  seedOpenProjects([alpha]);
  seedOpenSessions([session("s-1", { name: "build", terminalId: "t-1" })]);
});

afterEach(() => {
  window.location.hash = "";
  vi.unstubAllGlobals();
});

describe("main.tsx", () => {
  it.each([
    ["the main window", ""],
    ["the popped-out diff", "#diff-window"],
  ])("shows %s at the chosen interface size from its first render on (S2)", async (_, hash) => {
    window.location.hash = hash;
    useAppearanceStore.getState().setInterfaceSize(150);
    let zoomed: () => void = () => undefined;
    vi.mocked(setWebviewZoom).mockImplementationOnce(() => new Promise((resolve) => { zoomed = resolve; }));
    const before = roots.length;
    await start();
    expect(setWebviewZoom).toHaveBeenLastCalledWith(1.5);
    expect(roots).toHaveLength(before);

    zoomed();
    await settle();
    expect(roots).toHaveLength(before + 1);
    expect(document.querySelector("[data-diff-window]") !== null).toBe(hash !== "");
    close();
  });

  it.each([
    ["the main window", ""],
    ["the popped-out diff", "#diff-window"],
  ])("shows %s in the chosen theme before it renders anything, and follows the next one (S20)", async (_, hash) => {
    window.location.hash = hash;
    useAppearanceStore.getState().setTheme("light");
    let zoomed: () => void = () => undefined;
    vi.mocked(setWebviewZoom).mockImplementationOnce(() => new Promise((resolve) => { zoomed = resolve; }));
    const before = roots.length;
    await start();
    expect(roots).toHaveLength(before);
    expect(document.documentElement).not.toHaveClass("dark");

    zoomed();
    await settle();
    expect(roots).toHaveLength(before + 1);
    act(() => {
      useAppearanceStore.getState().setTheme("dark");
    });
    expect(document.documentElement).toHaveClass("dark");
    close();
  });

  it("keeps the window when the task in front is rewritten with a text it cannot format, also on the next start", async () => {
    await start();
    await userEvent.click(artifactsTab());
    await settle();
    expectWindow();
    expect(screen.getAllByText("task").some((element) => element.tagName === "STRONG")).toBe(true);

    writeTask(NESTED);
    act(() => {
      backend.emitChanged({ root: alpha.root, paths: [PLAN_PATH] });
    });
    await waitFor(() => {
      expect(document.body.textContent).toContain(NESTED);
    });
    expectWindow();
    expect(artifactsTab()).toHaveAttribute("aria-selected", "true");
    close();

    // Another start: only what the window saved is left.
    const saved = Array.from({ length: localStorage.length }, (_, index) => localStorage.key(index) ?? "").map((key) => [key, localStorage.getItem(key) ?? ""] as const);
    resetStores();
    for (const reset of [resetPaneGrids, resetTerminalPool, resetShortcutHandlers]) reset();
    localStorage.clear();
    for (const [key, value] of saved) localStorage.setItem(key, value);
    await start();
    await waitFor(() => {
      expect(artifactsTab()).toHaveAttribute("aria-selected", "true");
      expect(document.body.textContent).toContain(NESTED);
    });
    expectWindow();
    close();
  });
});
