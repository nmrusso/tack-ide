import { resetAppBackend } from "@/app/testing/appBackend";
import { breakPart, mendParts, useMayFail as useBreakable } from "@/app/testing/breakable";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { changeSet } from "@/features/changes/testing";
import { emitPendingRequestsChanged, pendingRequest } from "@/features/inbox/testing";
import { openPane, registerPaneKind } from "@/features/layout";
import { alpha, seedOpenProjects } from "@/features/projects/testing";
import { seedOpenSessions, session } from "@/features/sessions/testing";
import { fakeXterms, resetTerminalPool } from "@/features/terminals/testing";
import { resetPaneGrids } from "@/features/workbench/testing";
import { installFakeBackend, sddBackend } from "@/features/workflows/testing";
import { resetShortcutHandlers } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { renderApp } from "@/shared/testing/renderApp";
import { settle } from "@/shared/testing/settle";
import { App } from "./App";
import { AppBoundary } from "./AppBoundary";

/**
 * A part of the composed app that cannot be drawn: what stays, and the ways back. The parts are
 * broken by name while they show.
 */
vi.mock("@/features/changes/adapters/diffEditorFactory", async () => (await import("@/features/changes/adapters/diffEditorFactory.fake")).mockDiffEditorFactory());
vi.mock("@/features/terminals/adapters/xtermFactory", async () => (await import("@/features/terminals/adapters/xtermFactory.fake")).mockXtermFactory());
vi.mock("@/features/changes", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/features/changes")>();
  const { useMayFail } = await import("@/app/testing/breakable");
  return {
    ...actual,
    ChangesPanel: (props: Parameters<typeof actual.ChangesPanel>[0]) => {
      useMayFail("changes panel");
      return <actual.ChangesPanel {...props} />;
    },
  };
});
vi.mock("@/features/files", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/features/files")>();
  const { useMayFail } = await import("@/app/testing/breakable");
  return {
    ...actual,
    FileTreePanel: (props: Parameters<typeof actual.FileTreePanel>[0]) => {
      useMayFail("file tree");
      return <actual.FileTreePanel {...props} />;
    },
  };
});
vi.mock("@/features/settings", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/features/settings")>();
  const { useMayFail } = await import("@/app/testing/breakable");
  return {
    ...actual,
    SettingsButton: () => {
      useMayFail("status bar");
      return <actual.SettingsButton />;
    },
    SettingsDialog: (props: Parameters<typeof actual.SettingsDialog>[0]) => {
      useMayFail("settings dialog");
      return <actual.SettingsDialog {...props} />;
    },
    // Called by App itself: breaking it breaks the whole window.
    useAppSettings: () => {
      useMayFail("app");
      actual.useAppSettings();
    },
  };
});

/** An arrangement the dock cannot draw: while "artifacts in front" is broken, one with that tab in front. */
vi.mock("@/shared/ui/organisms/dock-panel", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/shared/ui/organisms/dock-panel")>();
  const { useMayFail } = await import("@/app/testing/breakable");
  const Front = ({ tab }: { tab: string | undefined }) => {
    useMayFail(`${tab ?? "no tab"} in front`);
    return null;
  };
  return {
    ...actual,
    DockPanel: (props: Parameters<typeof actual.DockPanel>[0]) => (
      <>
        <Front tab={props.groups[0]?.active} />
        <actual.DockPanel {...props} />
      </>
    ),
  };
});

const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
const inboxApi = await vi.importMock<typeof import("@/features/inbox/adapters/inboxApi")>("@/features/inbox/adapters/inboxApi");
const sessionsApi = await vi.importMock<typeof import("@/features/sessions/adapters/sessionsApi")>("@/features/sessions/adapters/sessionsApi");
const workflowsApi = await vi.importMock<typeof import("@/features/workflows/adapters/workflowsApi")>("@/features/workflows/adapters/workflowsApi");

const terminal = () => document.querySelector<HTMLElement>('[data-terminal-key="s-1"]');
const inView = (element: HTMLElement | null) => element !== null && element.closest("[data-terminal-parking]") === null;
const failures = (part: string) => document.querySelectorAll(`[data-render-failed="${part}"]`);
const retryIn = (part: string) => within(failures(part)[0] as HTMLElement).getByRole("button", { name: "Try again" });

function Window() {
  return (
    <AppBoundary>
      <App />
    </AppBoundary>
  );
}

beforeEach(() => {
  resetAppBackend();
  for (const reset of [resetPaneGrids, resetTerminalPool, resetShortcutHandlers]) reset();
  mendParts();
  fakeXterms.length = 0;
  installFakeResizeObserver();
  installFakeBackend(workflowsApi, sddBackend());
  vi.mocked(changesApi.listChanges).mockResolvedValue(changeSet({ uncommitted: [] }));
  seedOpenProjects([alpha]);
  seedOpenSessions([session("s-1", { name: "build", terminalId: "t-1" })]);
  vi.spyOn(console, "error").mockImplementation(() => undefined);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("a part of the window that cannot be drawn", () => {
  it.each([
    ["changes panel", "panel"],
    ["file tree", "panel"],
    ["status bar", "part"],
    ["settings dialog", "floating"],
  ])("the %s fails alone: the terminal keeps its place and the inbox answers", async (part, kind) => {
    const { user } = await renderApp(Window);
    const before = terminal();
    expect(inView(before)).toBe(true);
    const created = fakeXterms.length;

    breakPart(part);
    expect(failures(kind).length).toBeGreaterThan(0);
    expect(failures("window")).toHaveLength(0);
    expect(terminal()).toBe(before);
    expect(inView(before)).toBe(true);
    expect(fakeXterms).toHaveLength(created);
    expect(fakeXterms[0]?.dispose).not.toHaveBeenCalled();

    emitPendingRequestsChanged({ sessionId: "s-1", requests: [pendingRequest({ id: "r-1", sessionId: "s-1" })] });
    await user.keyboard("{Control>}{Shift>}A{/Shift}{/Control}");
    const inbox = screen.getByRole("dialog", { name: "Inbox" });
    await waitFor(() => {
      expect(within(inbox).getByRole("group")).not.toHaveAttribute("data-settling");
    });
    await user.click(within(inbox).getByRole("button", { name: /^Allow/ }));
    expect(inboxApi.answerPendingRequest).toHaveBeenCalled();
    await user.keyboard("{Escape}");

    mendParts();
    await user.click(retryIn(kind));
    expect(failures(kind)).toHaveLength(0);
  });

  it("a pane fails alone, with the session's next to it untouched, and draws again on Try again", async () => {
    const unregister = registerPaneKind<object>({
      name: "note",
      owns: (panelId) => panelId.startsWith("note:"),
      placement: { as: "document" },
      Pane: function NotePane() {
        useBreakable("note");
        return <p>note text</p>;
      },
      Header: function NoteHeader({ Frame }) {
        useBreakable("note header");
        return <Frame title={<span>note title</span>} />;
      },
      reusable: () => true,
      release: vi.fn(),
      close: vi.fn(),
    });
    const { user } = await renderApp(Window);
    const before = terminal();
    act(() => {
      openPane("note:1", { params: {} });
    });
    await settle();
    expect(screen.getByText("note text")).toBeInTheDocument();

    breakPart("note");
    breakPart("note header");
    expect(failures("pane")).toHaveLength(1);
    // Its header, broken too, still maximizes and closes it.
    expect(screen.queryByText("note title")).not.toBeInTheDocument();
    expect(screen.getAllByRole("button", { name: "Close pane" })).toHaveLength(1);
    expect(terminal()).toBe(before);
    expect(inView(before)).toBe(true);

    mendParts();
    await user.click(retryIn("pane"));
    expect(screen.getByText("note text")).toBeInTheDocument();
    unregister();
  });
});

describe("a side panel that cannot be drawn", () => {
  it("offers its default arrangement, which draws while the rest of the window stays", async () => {
    const { user } = await renderApp(Window);
    await user.click(screen.getByRole("tab", { name: "Artifacts" }));
    const before = terminal();
    breakPart("artifacts in front");
    expect(failures("panel")).toHaveLength(1);
    expect(failures("window")).toHaveLength(0);

    await user.click(retryIn("panel"));
    expect(failures("panel")).toHaveLength(1);

    const panel = within(failures("panel")[0] as HTMLElement);
    await user.click(panel.getByRole("button", { name: "Start with the default side panel" }));
    await settle();
    expect(failures("panel")).toHaveLength(0);
    expect(screen.getByRole("tab", { selected: true, name: "Changes" })).toBeInTheDocument();
    expect(terminal()).toBe(before);
    expect(inView(before)).toBe(true);
  });

  it("is not offered for one tab of it, or another part", async () => {
    await renderApp(Window);
    breakPart("changes panel");
    breakPart("status bar");
    expect(failures("panel")).toHaveLength(1);
    expect(failures("part")).toHaveLength(1);
    expect(screen.queryByRole("button", { name: "Start with the default side panel" })).not.toBeInTheDocument();
  });
});

describe("the whole window", () => {
  const front = () => screen.getByRole("tab", { selected: true, name: "Changes" });

  it("says so, and comes back with the same terminals and what they show", async () => {
    const { user } = await renderApp(Window);
    const before = terminal();
    vi.mocked(sessionsApi.attachSessionOutput).mockClear();
    breakPart("app");
    expect(failures("window")).toHaveLength(1);
    expect(screen.getByRole("alert")).toHaveTextContent("Your sessions are still running.");

    await user.click(retryIn("window"));
    expect(failures("window")).toHaveLength(1);

    mendParts();
    await user.click(retryIn("window"));
    await settle();
    expect(failures("window")).toHaveLength(0);
    expect(terminal()).toBe(before);
    expect(inView(before)).toBe(true);
    expect(fakeXterms).toHaveLength(1);
    expect(fakeXterms[0]?.dispose).not.toHaveBeenCalled();
    // Its output never stopped coming: it is not asked for again, which would start its screen over.
    expect(sessionsApi.attachSessionOutput).not.toHaveBeenCalled();
  });

  it("starts with the default side panel when asked", async () => {
    const { user } = await renderApp(Window);
    await user.click(screen.getByRole("tab", { name: "Artifacts" }));
    breakPart("app");
    mendParts();
    await user.click(screen.getByRole("button", { name: "Start with the default side panel" }));
    await settle();
    expect(front()).toBeInTheDocument();
    expect(terminal()).not.toBeNull();
  });

  it("in the diff's window offers to try again, and no side panel", () => {
    function Failing(): never {
      throw new Error("cannot draw");
    }
    render(
      <AppBoundary isDiff>
        <Failing />
      </AppBoundary>,
    );
    expect(screen.getByRole("alert")).toHaveTextContent("close this window and open the diff again");
    expect(screen.getAllByRole("button").map((button) => button.textContent)).toEqual(["Try again"]);
  });
});
