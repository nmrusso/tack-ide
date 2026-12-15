import { act, render, screen } from "@testing-library/react";
import { createRef } from "react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { RevisionContentView } from "@/bindings";
import * as api from "@/features/changes/adapters/changesApi";
import { changeSet, fileChange } from "@/features/changes/domain/changes.fixtures";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { uncommittedDiff } from "@/features/changes/domain/diffSources";
import { emitProjectTrustChanged, resetProjectsApiFake } from "@/features/projects/testing";
import { rejection } from "@/features/changes/domain/changes.fixtures";
import { settle } from "@/shared/testing/settle";
import { preferenceKey } from "@/shared/adapters/localPreferences";
import { i18n } from "@/shared/i18n";
import { setMaximizedPane, setPaneMaximizer } from "@/features/layout";
import { resetShortcutOverrides, setShortcutOverrides } from "@/shared/shortcuts";
import { useSessionsStore } from "@/features/sessions";
import { fakeDiffEditors } from "../../adapters/diffEditorFactory.fake";
import type { ChangesSlots } from "./changesSlots";
import { DiffPane } from "./DiffPane";
import type { DiffViewHandle } from "./DiffView";
import { resetStores } from "@/shared/testing/resetStores";

vi.mock("@/features/changes/adapters/changesApi");
vi.mock("../../adapters/diffEditorFactory", async () => {
  const fake = await import("../../adapters/diffEditorFactory.fake");
  return { createDiffEditor: fake.createFakeDiffEditor };
});

vi.mock("@/features/projects/adapters/projectsApi", async (importOriginal) =>
  (await import("@/features/projects/adapters/projectsApi.fake")).mockProjectsApi(importOriginal),
);
const projectsApi = await vi.importMock<typeof import("@/features/projects/adapters/projectsApi")>("@/features/projects/adapters/projectsApi");

const source = uncommittedDiff(changeSet(), fileChange("src/app.ts", "modified", { additions: 2, deletions: 1 }));

function showDiff(left: RevisionContentView, right: RevisionContentView) {
  useChangesStore.setState({ diff: { source, status: "ready", left, right, error: null } });
}

const text = (value: string): RevisionContentView => ({ kind: "text", text: value });
const lastEditor = () => {
  const editor = fakeDiffEditors.at(-1);
  if (!editor) throw new Error("no diff editor");
  return editor;
};
const keydown = (key: string, init: KeyboardEventInit = {}) =>
  new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...init });

beforeEach(() => {
  resetProjectsApiFake();
  vi.mocked(api.onChangesUpdated).mockResolvedValue(() => undefined);
  fakeDiffEditors.length = 0;
  localStorage.clear();
});

afterEach(() => {
  resetShortcutOverrides();
});

describe("diff pane", () => {
  it("fills its slots: the reviews' diff shows the file, their compact review bar sits under it", () => {
    showDiff(text("old"), text("new"));
    const slots: ChangesSlots = {
      Diff: ({ source: shown, original, modified, mode, wrap }) => (
        <p>{`${shown.file.path}: ${original} → ${modified} (${mode}${wrap ? ", wrapped" : ""})`}</p>
      ),
      Review: ({ worktreePath, compact }) => <p>{`review of ${worktreePath}${compact ? ", compact" : ""}`}</p>,
    };
    render(<DiffPane slots={slots} />);

    expect(screen.getByText("src/app.ts: old → new (split)")).toBeInTheDocument();
    expect(screen.getByText(`review of ${source.worktree}, compact`)).toBeInTheDocument();
    expect(fakeDiffEditors).toHaveLength(0);
  });

  it("shows nothing when no diff is open", () => {
    const { container } = render(<DiffPane />);
    expect(container).toBeEmptyDOMElement();
  });

  it("opens the file's diff, side by side, highlighted by its name, and takes the keyboard", () => {
    showDiff(text("old"), text("new"));
    render(<DiffPane />);

    // The pane around it (its header) names it "Diff of src/app.ts"; inside, the file and its group.
    expect(screen.getByTitle("src/app.ts")).toHaveTextContent("src/app.ts");
    expect(lastEditor().options).toMatchObject({
      original: "old",
      modified: "new",
      mode: "split",
      fileName: "src/app.ts",
    });
    expect(lastEditor().focus).toHaveBeenCalled();
    expect(screen.getByRole("button", { name: "Side by side" })).toHaveAttribute("aria-pressed", "true");
  });

  it("hands its owner a handle that gives the diff the keyboard (its pane was focused)", () => {
    showDiff(text("old"), text("new"));
    const handle = createRef<DiffViewHandle>();
    render(<DiffPane diffRef={handle} />);
    vi.mocked(lastEditor().focus).mockClear();

    act(() => {
      handle.current?.focus();
    });

    expect(lastEditor().focus).toHaveBeenCalledTimes(1);
  });

  it("keeps the file's name in sight when its path is too long for the header", () => {
    const deep = "apps/web/test/checkout/integration/[ABC-123-TC]-cart-coupons-with-free-shipping-threshold.test.vitest.ts";
    useChangesStore.setState({
      diff: {
        source: uncommittedDiff(changeSet(), fileChange(deep, "added")),
        status: "ready",
        left: { kind: "missing" },
        right: text("new"),
        error: null,
      },
    });
    render(<DiffPane />);

    const path = screen.getByTitle(deep);
    expect(path).toHaveTextContent(deep);
    expect(path.querySelector("[data-path-part=middle]")).toHaveClass("truncate");
    expect(path.querySelector("[data-path-part=tail]")).toHaveTextContent("[ABC-123-TC]-cart-coupons-with-free-shipping-threshold.test.vitest.ts");
  });

  it("switches to unified and back, rebuilding the editor in that layout", async () => {
    showDiff(text("old"), text("new"));
    render(<DiffPane />);
    const first = lastEditor();

    await userEvent.click(screen.getByRole("button", { name: "Unified" }));

    expect(first.destroy).toHaveBeenCalled();
    expect(lastEditor().options.mode).toBe("unified");
    expect(screen.getByRole("button", { name: "Unified" })).toHaveAttribute("aria-pressed", "true");
    expect(useChangesStore.getState().diffMode).toBe("unified");

    await userEvent.click(screen.getByRole("button", { name: "Side by side" }));
    expect(lastEditor().options.mode).toBe("split");
  });

  it("F7 / Shift+F7 move between hunks while the diff has the focus", () => {
    showDiff(text("old"), text("new"));
    render(<DiffPane />);
    const editor = lastEditor();

    act(() => {
      editor.host.dispatchEvent(keydown("F7"));
      editor.host.dispatchEvent(keydown("F7"));
      editor.host.dispatchEvent(keydown("F7", { shiftKey: true }));
    });

    expect(editor.nextHunk).toHaveBeenCalledTimes(2);
    expect(editor.previousHunk).toHaveBeenCalledTimes(1);
  });

  it("F7 does nothing outside the diff (the terminal keeps it)", () => {
    showDiff(text("old"), text("new"));
    const terminal = document.createElement("div");
    document.body.append(terminal);
    render(<DiffPane />);

    const event = keydown("F7");
    act(() => {
      terminal.dispatchEvent(event);
    });

    expect(lastEditor().nextHunk).not.toHaveBeenCalled();
    expect(event.defaultPrevented).toBe(false);
    terminal.remove();
  });

  it("offers the hunk navigation as buttons with their keys", async () => {
    showDiff(text("old"), text("new"));
    render(<DiffPane />);

    await userEvent.click(screen.getByRole("button", { name: "Next change" }));
    await userEvent.click(screen.getByRole("button", { name: "Previous change" }));

    expect(lastEditor().nextHunk).toHaveBeenCalledTimes(1);
    expect(lastEditor().previousHunk).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("button", { name: "Next change" })).toHaveAttribute("title", "Next change (F7)");
  });

  it("keeps the hunk buttons' tooltips on the current keys", () => {
    showDiff(text("old"), text("new"));
    render(<DiffPane />);

    act(() => {
      setShortcutOverrides({ "diff.nextHunk": ["Alt+J"], "diff.previousHunk": [] });
    });

    expect(screen.getByRole("button", { name: "Next change" })).toHaveAttribute("title", "Next change (Alt+J)");
    expect(screen.getByRole("button", { name: "Previous change" })).toHaveAttribute("title", "Previous change");
  });

  it("shows an added file against an empty left side", () => {
    showDiff({ kind: "missing" }, text("brand new"));
    render(<DiffPane />);

    expect(lastEditor().options).toMatchObject({ original: "", modified: "brand new" });
  });

  it("does not show binary or oversized files", () => {
    showDiff(text("a"), { kind: "binary", size: 2048 });
    const { rerender } = render(<DiffPane />);
    expect(screen.getByText("Binary file: not shown (2 kB).")).toBeInTheDocument();
    expect(fakeDiffEditors).toHaveLength(0);

    showDiff({ kind: "tooLarge", size: 3 * 1024 * 1024 }, text("a"));
    rerender(<DiffPane />);
    expect(screen.getByText("Too large to show (3 MB).")).toBeInTheDocument();
  });

  it("says why the diff could not be read", () => {
    useChangesStore.setState({
      diff: { source, status: "failed", left: null, right: null, error: "inaccessible" },
    });
    render(<DiffPane />);

    expect(screen.getByRole("alert")).toHaveTextContent("The folder or file cannot be read.");
  });

  it("Esc gives the keyboard back to the terminal; closing the diff removes its editor", () => {
    useSessionsStore.getState().upsert({
      id: "s-1",
      projectId: "p-alpha",
      provider: "claude",
      name: null,
      cwd: "/work/alpha",
      providerSessionId: null,
      status: { state: "running" },
      tabOrder: 0,
      terminalId: "t-1",
      launchOptions: { provider: "claude", permissionMode: "default", extraArgs: [] },
      dangerous: false,
    });
    showDiff(text("old"), text("new"));
    render(<DiffPane />);
    const before = useSessionsStore.getState().focusRequest;

    act(() => {
      lastEditor().host.dispatchEvent(keydown("Escape"));
    });
    expect(useSessionsStore.getState().focusRequest).toBe(before + 1);

    act(() => {
      useChangesStore.getState().closeDiff();
    });
    expect(lastEditor().destroy).toHaveBeenCalled();
  });

  it("is translated", async () => {
    await i18n.changeLanguage("es");
    showDiff(text("old"), text("new"));
    render(<DiffPane />);

    expect(screen.getByRole("button", { name: "Lado a lado" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Cambio siguiente" })).toBeInTheDocument();
  });

  it("wraps long lines with its Wrap toggle, remembered on this machine", async () => {
    showDiff(text("old"), text("new"));
    render(<DiffPane />);
    expect(lastEditor().options.wrap).toBe(false);
    const toggle = screen.getByRole("button", { name: "Wrap long lines" });
    expect(toggle).toHaveAttribute("aria-pressed", "false");

    await userEvent.click(toggle);

    expect(lastEditor().options.wrap).toBe(true);
    expect(toggle).toHaveAttribute("aria-pressed", "true");
    expect(localStorage.getItem(preferenceKey("diffWrap"))).toContain("true");
    // A new run starts wrapped.
    resetStores();
    expect(useChangesStore.getState().diffWrap).toBe(false);
    vi.resetModules();
    const fresh = await import("@/features/changes/ui/stores/changesStore");
    expect(fresh.useChangesStore.getState().diffWrap).toBe(true);
  });

  it("Esc restores the pane first while it is maximized, the diff keeping the keyboard", () => {
    const restore = vi.fn(() => true);
    setPaneMaximizer({ toggle: vi.fn(), restore });
    setMaximizedPane("pane-1");
    showDiff(text("old"), text("new"));
    render(<DiffPane />);
    const before = useSessionsStore.getState().focusRequest;

    act(() => {
      lastEditor().host.dispatchEvent(keydown("Escape"));
    });

    expect(restore).toHaveBeenCalledTimes(1);
    expect(useSessionsStore.getState().focusRequest).toBe(before);
  });

  it("keeps showing the diff while it reloads", () => {
    useChangesStore.setState({
      diff: { source, status: "loading", left: text("old"), right: text("new"), error: null },
    });
    render(<DiffPane />);

    expect(fakeDiffEditors).toHaveLength(1);
    expect(api.readFileAtRevision).not.toHaveBeenCalled();
  });
});

describe("diff pane: the trust of its folder", () => {
  const trust = (trusted: boolean) => {
    vi.mocked(projectsApi.getFolderTrust).mockResolvedValue({ trusted, projectId: "p-alpha" });
  };
  const change = async (trusted: boolean, projectId = "p-alpha") => {
    emitProjectTrustChanged({ projectId, trusted });
    await settle();
  };
  const trustButton = () => screen.queryByRole("button", { name: "Trust the project…" });

  it("offers to trust the project of a diff that needs it, and shows the diff once trusted", async () => {
    vi.mocked(api.isChangesCommandError).mockReturnValue(true);
    trust(false);
    vi.mocked(api.readFileAtRevision).mockRejectedValue(rejection("needsTrust"));
    render(<DiffPane />);
    await act(() => useChangesStore.getState().openDiff(source));
    await settle();
    expect(trustButton()).toBeInTheDocument();
    expect(fakeDiffEditors).toHaveLength(0);

    trust(true);
    vi.mocked(api.readFileAtRevision).mockResolvedValue(text("now readable"));
    await change(true);

    expect(trustButton()).not.toBeInTheDocument();
    expect(lastEditor().options).toMatchObject({ original: "now readable" });

    trust(false);
    vi.mocked(api.readFileAtRevision).mockRejectedValue(rejection("needsTrust"));
    await change(false);
    expect(trustButton()).toBeInTheDocument();
  });

  it("keeps the view (its scroll and selection) when the diff reads the same", async () => {
    trust(true);
    vi.mocked(api.readFileAtRevision).mockResolvedValue(text("same"));
    render(<DiffPane />);
    await act(() => useChangesStore.getState().openDiff(source));
    expect(fakeDiffEditors).toHaveLength(1);
    const reads = vi.mocked(api.readFileAtRevision).mock.calls.length;

    await change(false, "p-other");
    expect(api.readFileAtRevision).toHaveBeenCalledTimes(reads);
    await change(false);

    expect(api.readFileAtRevision).toHaveBeenCalledTimes(reads * 2);
    expect(fakeDiffEditors).toHaveLength(1);
  });
});
