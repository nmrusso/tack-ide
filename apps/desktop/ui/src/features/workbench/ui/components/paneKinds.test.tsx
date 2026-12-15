import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { IDockviewPanelProps } from "dockview-react";
import { StrictMode, useRef } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  isPaneShown,
  openPane,
  paneKindNamed,
  registerPaneKind,
  removePane,
  setPaneMinimumSize,
  togglePaneMaximized,
  usePaneFocus,
  usePaneGridSize,
  type PaneHeaderProps,
} from "@/features/layout";
import { paneContents, paneMinimumSize } from "@/features/layout/testing";
import { useProjectsStore } from "@/features/projects";
import { alpha } from "@/features/projects/testing";
import { registerRunPaneKinds } from "@/features/runs";
import { useSessionsStore } from "@/features/sessions";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { settle } from "@/shared/testing/settle";
import { SessionWorkspace } from "./SessionWorkspace";
import { swapPanes } from "../actions/paneGrid";

/** A kind of pane as a feature registers one: a note, opened beside the focused pane. */
interface NoteParams {
  text: string;
}

function NotePane({ params }: IDockviewPanelProps<NoteParams>) {
  return <p data-note="">{params.text}</p>;
}

/** A pane that holds its own place for the keyboard, and sizes itself to the grid. */
function FieldPane({ api }: IDockviewPanelProps) {
  const field = useRef<HTMLInputElement>(null);
  usePaneFocus(api, () => {
    field.current?.focus();
  });
  const grid = usePaneGridSize(alpha.id);
  return <input ref={field} aria-label="Field" data-grid-width={grid?.width ?? ""} />;
}

function NoteHeader({ panelId, Frame }: PaneHeaderProps<NoteParams>) {
  return <Frame title={<span>{panelId}</span>} closeLabel={`Close ${panelId}`} />;
}

const note = {
  release: vi.fn<(panelId: string) => void>(),
  close: vi.fn<(panelId: string) => void>(),
};

function registerNotes(): () => void {
  return registerPaneKind<NoteParams>({
    name: "note",
    owns: (panelId) => panelId.startsWith("note:"),
    placement: { as: "document" },
    Pane: NotePane,
    Header: NoteHeader,
    reusable: () => true,
    release: note.release,
    close: note.close,
  });
}

/** The workbench of one open project with no session, as `main.tsx` renders it (StrictMode). */
async function renderWorkbench() {
  act(() => {
    useProjectsStore.setState({ projects: [alpha], activeProjectId: alpha.id, loaded: true });
    useSessionsStore.setState({ loaded: true });
  });
  render(
    <StrictMode>
      <SessionWorkspace />
    </StrictMode>,
  );
  await settle();
}

async function run(action: () => void) {
  act(action);
  await settle();
}

/** A tool pane whose content says how it takes the keyboard; `kindFocus`: the kind's own way, for panes that do not. */
const kindFocus = vi.fn<(panelId: string) => void>();

function registerFields(): () => void {
  return registerPaneKind({
    name: "field",
    owns: (panelId) => panelId.startsWith("field:"),
    placement: { as: "tool", direction: "right", reuseSameKind: false },
    Pane: FieldPane,
    Header: NoteHeader,
  });
}

const stops: (() => void)[] = [];

beforeEach(() => {
  localStorage.clear();
  installFakeResizeObserver();
  note.release.mockClear();
  note.close.mockClear();
  stops.push(registerRunPaneKinds(), registerNotes());
});

afterEach(() => {
  for (const stop of stops.splice(0)) stop();
  vi.restoreAllMocks();
});

describe("pane kinds in the workbench", () => {
  it("opens a run's pane through the openPane port, in the place of the run pane shown before", async () => {
    await renderWorkbench();

    await run(() => {
      openPane("run:r-1", { projectId: alpha.id, params: { runId: "r-1" }, focus: false });
    });
    expect(isPaneShown("run:r-1", alpha.id)).toBe(true);
    expect(paneContents(alpha.id)).toHaveLength(1);
    // The run kind draws its header in the workbench's frame: its own close words, then maximize.
    const main = screen.getByRole("main");
    expect(within(main).getByRole("button", { name: "Close the run pane" })).toBeInTheDocument();
    expect(within(main).getByRole("button", { name: "Maximize the pane" })).toBeInTheDocument();

    await run(() => {
      openPane("run:r-2", { projectId: alpha.id, params: { runId: "r-2" }, focus: false });
    });
    expect(isPaneShown("run:r-1", alpha.id)).toBe(false);
    expect(isPaneShown("run:r-2", alpha.id)).toBe(true);
    expect(paneContents(alpha.id)).toHaveLength(1);

    await run(() => {
      removePane("run:r-2");
    });
    expect(isPaneShown("run:r-2")).toBe(false);
  });

  it("hands a kind's pane back to its kind: released when another document takes its place, closed by it", async () => {
    const user = userEvent.setup();
    await renderWorkbench();

    await run(() => {
      openPane("note:a", { params: { text: "first" }, focus: true });
    });
    expect(screen.getByText("first")).toBeInTheDocument();

    await run(() => {
      openPane("note:b", { params: { text: "second" }, focus: true });
    });
    expect(note.release).toHaveBeenCalledWith("note:a");
    expect(screen.queryByText("first")).toBeNull();
    expect(screen.getByText("second")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Close note:b" }));
    // The kind closes what it shows; its pane goes when it asks (here it keeps it).
    expect(note.close).toHaveBeenCalledWith("note:b");
    expect(isPaneShown("note:b")).toBe(true);
  });

  it("focusing a pane gives the keyboard to its content's own place, else asks its kind", async () => {
    stops.push(registerFields());
    stops.push(
      registerPaneKind<NoteParams>({
        name: "plain",
        owns: (panelId) => panelId.startsWith("plain:"),
        placement: { as: "document" },
        Pane: NotePane,
        Header: NoteHeader,
        focus: kindFocus,
      }),
    );
    await renderWorkbench();

    await run(() => {
      openPane("field:a", { projectId: alpha.id, focus: true });
    });
    await run(() => {
      togglePaneMaximized();
    });
    expect(screen.getByRole("textbox", { name: "Field" })).toHaveFocus();

    await run(() => {
      togglePaneMaximized();
      openPane("plain:b", { params: { text: "plain" }, focus: true });
    });
    kindFocus.mockClear();
    await run(() => {
      togglePaneMaximized();
    });
    expect(kindFocus).toHaveBeenCalledWith("plain:b");
  });

  it("a pane keeps the minimum size its content asked for when it moves; the pane it left lets go", async () => {
    stops.push(registerFields());
    await renderWorkbench();
    await run(() => {
      openPane("note:a", { params: { text: "first" }, focus: false });
      openPane("field:a", { projectId: alpha.id, focus: false });
    });
    const [notePane = "", fieldPane = ""] = paneContents(alpha.id).map((pane) => pane.paneId);

    await run(() => {
      setPaneMinimumSize(alpha.id, "field:a", { width: 400, height: 300 });
    });
    expect(paneMinimumSize(alpha.id, "field:a")).toEqual({ width: 400, height: 300 });

    await run(() => {
      swapPanes(fieldPane, notePane);
    });
    expect(isPaneShown("field:a", alpha.id)).toBe(true);
    expect(paneMinimumSize(alpha.id, "field:a")).toEqual({ width: 400, height: 300 });
    expect(paneMinimumSize(alpha.id, "note:a")).toEqual({ width: 100, height: 100 });

    await run(() => {
      setPaneMinimumSize(alpha.id, "field:a", null);
    });
    expect(paneMinimumSize(alpha.id, "field:a")).toEqual({ width: 100, height: 100 });
  });

  it("a pane reads the grid's size from the workbench", async () => {
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
      const width = this.hasAttribute("data-project-grid") ? 1400 : 0;
      return { left: 0, top: 0, x: 0, y: 0, width, height: 900, right: width, bottom: 900, toJSON: () => ({}) };
    });
    stops.push(registerFields());
    await renderWorkbench();

    await run(() => {
      openPane("field:a", { projectId: alpha.id, focus: false });
    });

    expect(screen.getByRole("textbox", { name: "Field" })).toHaveAttribute("data-grid-width", "1400");
  });

  it("forgets a kind once it is unregistered", () => {
    const stop = registerNotes();
    expect(paneKindNamed("note")).toBeDefined();
    stop();
    expect(paneKindNamed("note")).toBeUndefined();
  });
});
