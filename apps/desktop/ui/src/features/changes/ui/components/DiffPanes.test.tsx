import { act, screen } from "@testing-library/react";
import type { IDockviewPanelProps } from "dockview-react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenDiff } from "@/features/changes/domain/types";
import * as api from "@/features/changes/adapters/changesApi";
import { changeSet, fileChange } from "@/features/changes/domain/changes.fixtures";
import { uncommittedDiff } from "@/features/changes/domain/diffSources";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { focusPaneContent } from "@/features/layout";
import { renderApp } from "@/shared/testing/renderApp";
import { fakeDiffEditors } from "../../adapters/diffEditorFactory.fake";
import { NO_CHANGES_SLOTS } from "./changesSlots";
import { DiffPanel } from "./DiffPanes";

vi.mock("@/features/changes/adapters/changesApi");
vi.mock("../../adapters/diffEditorFactory", async () => {
  const fake = await import("../../adapters/diffEditorFactory.fake");
  return { createDiffEditor: fake.createFakeDiffEditor };
});

const source = uncommittedDiff(changeSet(), fileChange("src/app.ts", "modified"));

/** The dockview panel api the diff's pane is given (its focus handle is named by it). */
const panelApi = { id: "diff:changes", setTitle: vi.fn() };

/** The diff's pane in its grid (StrictMode, as `main.tsx` renders it), showing `diff`. */
async function renderDiffPanel(diff: Partial<OpenDiff>) {
  useChangesStore.setState({ diff: { source, status: "ready", left: null, right: null, error: null, ...diff } });
  const props = { api: panelApi, params: {}, containerApi: {} } as unknown as IDockviewPanelProps;
  await renderApp(() => <DiffPanel {...props} slots={NO_CHANGES_SLOTS} />);
}

/** The grid focuses the pane (Ctrl+Shift+Arrow into it, or the pane before it closed). */
function focusThePane(): boolean {
  let focused = false;
  act(() => {
    focused = focusPaneContent(panelApi);
  });
  return focused;
}

const pane = () => document.querySelector<HTMLElement>("[data-diff-pane]");

beforeEach(() => {
  vi.mocked(api.onChangesUpdated).mockResolvedValue(() => undefined);
  fakeDiffEditors.length = 0;
  localStorage.clear();
});

describe("the diff's pane takes the keyboard when the grid focuses it", () => {
  it("gives it to the diff when the diff shows", async () => {
    await renderDiffPanel({ left: { kind: "text", text: "a" }, right: { kind: "text", text: "b" } });
    const editor = fakeDiffEditors.at(-1);
    vi.mocked(editor?.focus ?? vi.fn()).mockClear();

    expect(focusThePane()).toBe(true);

    expect(editor?.focus).toHaveBeenCalledTimes(1);
  });

  it.each<[string, Partial<OpenDiff>, string]>([
    ["loading", { status: "loading" }, "Reading the file…"],
    ["binary", { left: { kind: "text", text: "a" }, right: { kind: "binary", size: 2048 } }, "Binary file: not shown (2 kB)."],
    ["too large", { left: { kind: "tooLarge", size: 3 * 1024 * 1024 }, right: { kind: "text", text: "a" } }, "Too large to show (3 MB)."],
    ["no changes", { left: { kind: "missing" }, right: { kind: "missing" } }, "Both sides are empty."],
  ])("keeps it in the pane while the diff is not shown (%s)", async (_, diff, notice) => {
    await renderDiffPanel(diff);
    expect(screen.getByText(notice)).toBeInTheDocument();

    focusThePane();

    expect(pane()).not.toBeNull();
    expect(pane()?.contains(document.activeElement)).toBe(true);
  });

  it("keeps it in the pane when the diff could not be read", async () => {
    await renderDiffPanel({ status: "failed", error: "inaccessible" });

    focusThePane();

    expect(pane()?.contains(document.activeElement)).toBe(true);
  });
});
