import { resetAppBackend } from "@/app/testing/appBackend";
import { act, render } from "@testing-library/react";
import type { IDockviewPanelProps } from "dockview-react";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useProjectsStore } from "@/features/projects";
import { alpha, seedOpenProjects } from "@/features/projects/testing";
import { RunPane, runView, useRunsStore } from "@/features/runs/testing";
import type { RunPanelParams } from "@/features/runs";
import { SessionPane, useSessionsStore } from "@/features/sessions";
import { seedOpenSessions, session } from "@/features/sessions/testing";
import { resetShortcutHandlers } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { renderApp as renderRoot } from "@/shared/testing/renderApp";
import { settle } from "@/shared/testing/settle";
import { resetTerminalPool } from "@/features/terminals/testing";
import { installFakeBackend, sddBackend } from "@/features/workflows/testing";
import { EmptyPane, resetPaneGrids } from "@/features/workbench/testing";
import { App } from "./App";

/**
 * Render counters. App counts its renders through `useTerminalAppearance` (called once per App render,
 * by App only); a pane through its `TerminalView` (one per pane, keyed by terminal). Both are mocked at
 * the terminals entry, where App and the panes take them. The inbox list's renders are counted in
 * `inbox/components/InboxDialog.render.test.tsx`.
 */
const renders = vi.hoisted(() => ({ app: 0, terminals: new Map<string, number>() }));
const bump = (counts: Map<string, number>, key: string) => counts.set(key, (counts.get(key) ?? 0) + 1);

vi.mock("@/features/terminals", async (importOriginal) => ({
  ...(await importOriginal<typeof import("@/features/terminals")>()),
  useTerminalAppearance: () => {
    renders.app += 1;
  },
  TerminalView: ({ terminalKey }: { terminalKey: string }) => {
    bump(renders.terminals, terminalKey);
    return <div data-terminal={terminalKey} />;
  },
}));

vi.mock("@/features/changes/adapters/diffEditorFactory", async () => (await import("@/features/changes/adapters/diffEditorFactory.fake")).mockDiffEditorFactory());

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const workflowsApi = await vi.importMock<typeof import("@/features/workflows/adapters/workflowsApi")>("@/features/workflows/adapters/workflowsApi");

const sessions = ["s-1", "s-2", "s-3"].map((id, tabOrder) => session(id, { name: id, tabOrder }));

/** The renders `count` makes, after `change` (in `act`). */
async function rendersOf(count: () => number, change: () => void): Promise<number> {
  const before = count();
  act(change);
  await settle();
  return count() - before;
}

const terminalRenders = (key: string) => () => renders.terminals.get(key) ?? 0;

/** A dockview panel as the panes use it: its id, its title, its group's focus. */
function panelProps(id: string, params: object = {}): IDockviewPanelProps {
  const api = { id, setTitle: vi.fn(), group: { api: { isActive: false } } };
  return { api, params, containerApi: {} } as unknown as IDockviewPanelProps;
}

beforeEach(() => {
  renders.app = 0;
  renders.terminals.clear();
  resetAppBackend();
  for (const reset of [resetPaneGrids, resetTerminalPool, resetShortcutHandlers]) {
    reset();
  }
  installFakeResizeObserver();
  installFakeBackend(workflowsApi, sddBackend());
  seedOpenProjects([alpha]);
  seedOpenSessions(sessions);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("App renders", () => {
  async function renderApp() {
    await renderRoot(App);
    act(() => {
      useSessionsStore.getState().activate("s-1");
    });
    await settle();
    // The counter counts (a broken one would pass every "no re-render" below).
    expect(renders.app).toBeGreaterThan(0);
  }

  it("does not re-render on a status tick of the active session", async () => {
    await renderApp();

    const app = () => renders.app;
    expect(
      await rendersOf(app, () => {
        useSessionsStore.getState().setStatus("s-1", { state: "waiting", reason: "permission" });
      }),
    ).toBe(0);
    expect(
      await rendersOf(app, () => {
        useSessionsStore.getState().setStatus("s-1", { state: "running" });
      }),
    ).toBe(0);
  });

  it("does not re-render when another session of the shown project is activated", async () => {
    await renderApp();

    expect(
      await rendersOf(
        () => renders.app,
        () => {
          useSessionsStore.getState().activate("s-2");
        },
      ),
    ).toBe(0);
  });
});

describe("Pane renders", () => {
  beforeEach(() => {
    useProjectsStore.setState({ projects: [alpha], activeProjectId: alpha.id });
    useSessionsStore.setState({ sessions });
    act(() => {
      useSessionsStore.getState().activate("s-1");
    });
  });

  function renderSessionPanes() {
    render(
      <StrictMode>
        {sessions.map((s) => (
          <SessionPane key={s.id} {...panelProps(s.id)} />
        ))}
        <EmptyPane {...panelProps("empty-1")} />
      </StrictMode>,
    );
  }

  it("activating a session re-renders its pane and the one it leaves, not the others", () => {
    renderSessionPanes();

    const counts = sessions.map((s) => terminalRenders(s.id));
    const before = counts.map((count) => count());
    act(() => {
      useSessionsStore.getState().activate("s-2");
    });
    const after = counts.map((count) => count());

    expect(after[0]).toBeGreaterThan(before[0] ?? 0);
    expect(after[1]).toBeGreaterThan(before[1] ?? 0);
    expect(after[2]).toBe(before[2]);
  });

  it("re-focusing the active session re-renders only its pane", async () => {
    renderSessionPanes();

    expect(await rendersOf(terminalRenders("s-1"), () => { useSessionsStore.getState().activate("s-1"); })).toBeGreaterThan(0);
    expect(await rendersOf(terminalRenders("s-2"), () => { useSessionsStore.getState().activate("s-1"); })).toBe(0);
  });

  it("a status tick re-renders only that session's pane", async () => {
    renderSessionPanes();

    expect(
      await rendersOf(terminalRenders("s-1"), () => { useSessionsStore.getState().setStatus("s-2", { state: "exited", code: 0 }); }),
    ).toBe(0);
  });

  it("a focus request re-renders the run panes it moves between, not the others", async () => {
    const runs = ["r-1", "r-2", "r-3"].map((id) => runView({ id, terminalId: `t-${id}` }));
    useRunsStore.setState({ runs, loaded: true });
    act(() => {
      useRunsStore.getState().requestFocus("r-1");
    });
    render(
      <StrictMode>
        {runs.map((run) => (
          <RunPane key={run.id} {...(panelProps(`run:${run.id}`, { runId: run.id } satisfies RunPanelParams) as IDockviewPanelProps<RunPanelParams>)} />
        ))}
      </StrictMode>,
    );
    const third = () => [...renders.terminals].filter(([key]) => key.includes("r-3")).reduce((sum, [, n]) => sum + n, 0);
    const second = () => [...renders.terminals].filter(([key]) => key.includes("r-2")).reduce((sum, [, n]) => sum + n, 0);

    expect(await rendersOf(third, () => { useRunsStore.getState().requestFocus("r-2"); })).toBe(0);
    expect(await rendersOf(third, () => { useRunsStore.getState().requestFocus("r-2"); })).toBe(0);
    expect(await rendersOf(second, () => { useRunsStore.getState().requestFocus("r-2"); })).toBeGreaterThan(0);
  });
});
