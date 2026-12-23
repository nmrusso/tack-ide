import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ChangesUpdatedEvent, DirectoryEntryView, FilesChangedEvent, WorktreeFileStatusView } from "@/bindings";
import { useGitDecorations } from "@/features/changes";
import { REFRESH_DELAY_MS } from "@/features/changes/testing";
import * as api from "@/features/files/adapters/filesApi";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import {
  attachShortcutDispatcher,
  registerShortcutHandler,
  resetShortcutHandlers,
  resetShortcutOverrides,
  setShortcutOverrides,
} from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { FileTreePanel } from "./FileTreePanel";

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return {
    isFilesCommandError: actual.isFilesCommandError,
    listDirectory: vi.fn(),
    readFile: vi.fn(),
    createFile: vi.fn(),
    createDirectory: vi.fn(),
    renameEntry: vi.fn(),
    moveEntry: vi.fn(),
    duplicateEntry: vi.fn(),
    deleteEntry: vi.fn(),
    revealInSystem: vi.fn(),
    copyText: vi.fn(),
    watchRoot: vi.fn(),
    unwatchRoot: vi.fn(),
    onFilesChanged: vi.fn(),
  };
});

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof changesApi>();
  return {
    isChangesCommandError: actual.isChangesCommandError,
    worktreeFileStatus: vi.fn(),
    onChangesUpdated: vi.fn(),
  };
});

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");

const ROOT = "/work/app";

const entry = (path: string, kind: "file" | "directory", extra: Partial<DirectoryEntryView> = {}) => ({
  name: path.slice(path.lastIndexOf("/") + 1),
  path,
  kind,
  symlink: false,
  hidden: false,
  ignored: false,
  size: kind === "file" ? 10 : 0,
  ...extra,
});

let disk: Record<string, DirectoryEntryView[]>;
let emitChange: (event: FilesChangedEvent) => void;
let emitChangesUpdated: ((event: ChangesUpdatedEvent) => void) | undefined;

const CLEAN: WorktreeFileStatusView = { root: ROOT, entries: [], truncated: false };
let detachDispatcher: (() => void) | undefined;

function tree() {
  return screen.getByRole("tree", { name: "Files" });
}
const item = (name: string) => within(tree()).getByRole("treeitem", { name });
const press = (key: string, init: KeyboardEventInit = {}) => {
  fireEvent.keyDown(tree(), { key, ...init });
};

type PanelProps = Parameters<typeof FileTreePanel>[0];

/** The tree as the workbench shows it: colored by its worktree's git status (from changes). */
function ColoredPanel(props: PanelProps) {
  return <FileTreePanel {...props} decorations={useGitDecorations(props.root)} />;
}

async function renderPanel(props: Partial<PanelProps> = {}) {
  const onOpenFile = vi.fn();
  const onEscape = vi.fn();
  render(<ColoredPanel root={ROOT} onOpenFile={onOpenFile} onEscape={onEscape} {...props} />);
  await screen.findByRole("treeitem", { name: "src" });
  return { onOpenFile, onEscape };
}

beforeEach(() => {
  localStorage.clear();
  resetShortcutHandlers();
  installFakeResizeObserver();
  // jsdom lays nothing out: give the tree's scroll box a height so the virtualizer renders rows.
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(600);
  vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockReturnValue(300);
  disk = {
    [ROOT]: [entry(`${ROOT}/src`, "directory"), entry(`${ROOT}/README.md`, "file")],
    [`${ROOT}/src`]: [entry(`${ROOT}/src/main.ts`, "file")],
  };
  vi.mocked(api.listDirectory).mockImplementation((_root, path) => Promise.resolve(disk[path] ?? []));
  vi.mocked(api.watchRoot).mockResolvedValue(ROOT);
  vi.mocked(api.unwatchRoot).mockResolvedValue(undefined);
  vi.mocked(api.onFilesChanged).mockImplementation((listener) => {
    emitChange = listener;
    return Promise.resolve(() => undefined);
  });
  vi.mocked(changesApi.worktreeFileStatus).mockResolvedValue(CLEAN);
  vi.mocked(changesApi.onChangesUpdated).mockImplementation((listener) => {
    emitChangesUpdated = listener;
    return Promise.resolve(() => {
      emitChangesUpdated = undefined;
    });
  });
});

afterEach(() => {
  resetShortcutOverrides();
  detachDispatcher?.();
  detachDispatcher = undefined;
  vi.unstubAllGlobals();
});

describe("file tree panel", () => {
  it("lists the root with a fixed icon per entry, folders first", async () => {
    await renderPanel();

    const names = within(tree()).getAllByRole("treeitem").map((row) => row.textContent);
    expect(names).toEqual(["src", "README.md"]);
    expect(item("src").querySelector("img")).toHaveAttribute("data-icon", "folder-src");
    expect(item("README.md").querySelector("img")).toHaveAttribute("data-icon", "readme");
    expect(api.listDirectory).toHaveBeenCalledWith(ROOT, ROOT, { showHidden: true, showIgnored: true });
  });

  it("shows dot-files as usual and git-ignored entries dimmed", async () => {
    disk[ROOT] = [
      entry(`${ROOT}/src`, "directory"),
      entry(`${ROOT}/.env`, "file", { hidden: true, ignored: true }),
      entry(`${ROOT}/.gitignore`, "file", { hidden: true }),
      entry(`${ROOT}/dist`, "directory", { ignored: true }),
    ];
    await renderPanel();

    expect(item(".env")).toHaveAttribute("data-ignored", "true");
    expect(item("dist")).toHaveAttribute("data-ignored", "true");
    expect(item(".gitignore")).not.toHaveAttribute("data-ignored");
  });

  it("colors files by git status and marks folders that contain changes", async () => {
    disk[ROOT] = [
      entry(`${ROOT}/src`, "directory"),
      entry(`${ROOT}/docs`, "directory"),
      entry(`${ROOT}/README.md`, "file"),
      entry(`${ROOT}/new.ts`, "file"),
      entry(`${ROOT}/merge.ts`, "file"),
      entry(`${ROOT}/moved.ts`, "file"),
      entry(`${ROOT}/clean.ts`, "file"),
    ];
    vi.mocked(changesApi.worktreeFileStatus).mockResolvedValue({
      root: ROOT,
      entries: [
        { path: "README.md", status: "modified", staged: true },
        { path: "docs/gone.md", status: "deleted", staged: false },
        { path: "merge.ts", status: "conflicted", staged: false },
        { path: "moved.ts", status: "renamed", staged: true },
        { path: "new.ts", status: "untracked", staged: false },
        { path: "src/main.ts", status: "modified", staged: false },
      ],
      truncated: false,
    });
    await renderPanel();

    await waitFor(() => {
      expect(item("README.md")).toHaveAttribute("data-git-status", "modified");
    });
    expect(changesApi.worktreeFileStatus).toHaveBeenCalledWith(ROOT);
    expect(item("README.md")).toHaveAttribute("title", "Modified (staged)");
    expect(item("new.ts")).toHaveAttribute("data-git-status", "added");
    expect(item("new.ts")).toHaveAttribute("title", "Untracked");
    expect(item("merge.ts")).toHaveAttribute("data-git-status", "conflicted");
    expect(item("moved.ts")).toHaveAttribute("data-git-status", "modified");
    expect(item("clean.ts")).not.toHaveAttribute("data-git-status");
    expect(item("src")).toHaveAttribute("data-git-status", "modified");
    expect(item("src")).toHaveAttribute("title", "Contains changes");
    expect(item("docs")).toHaveAttribute("data-git-status", "modified");
    expect(within(tree()).queryByRole("treeitem", { name: "gone.md" })).toBeNull();
  });

  it("reads the colors again when the worktree's changes may be different", async () => {
    await renderPanel();
    await waitFor(() => {
      expect(emitChangesUpdated).toBeDefined();
    });
    expect(item("README.md")).not.toHaveAttribute("data-git-status");
    vi.mocked(changesApi.worktreeFileStatus).mockResolvedValue({
      root: ROOT,
      entries: [{ path: "README.md", status: "modified", staged: false }],
      truncated: false,
    });

    act(() => {
      emitChangesUpdated?.({ root: ROOT, repository: `${ROOT}/.git`, reasons: ["workingTree"] });
    });

    await waitFor(
      () => {
        expect(item("README.md")).toHaveAttribute("data-git-status", "modified");
      },
      { timeout: REFRESH_DELAY_MS * 10 },
    );
  });

  it("expands a folder lazily on click and opens a file on click without taking the focus", async () => {
    const user = userEvent.setup();
    const { onOpenFile } = await renderPanel();

    await user.click(item("src"));
    expect(await screen.findByRole("treeitem", { name: "main.ts" })).toHaveAttribute("aria-level", "2");
    expect(item("src")).toHaveAttribute("aria-expanded", "true");
    expect(item("src").querySelector("img")).toHaveAttribute("data-icon", "folder-src-open");

    await user.click(item("main.ts"));
    expect(onOpenFile).toHaveBeenCalledWith(`${ROOT}/src/main.ts`, { focus: false });

    await user.dblClick(item("main.ts"));
    expect(onOpenFile).toHaveBeenLastCalledWith(`${ROOT}/src/main.ts`, { focus: true });
  });

  it("toggles hidden and ignored entries", async () => {
    const user = userEvent.setup();
    await renderPanel();

    await user.click(screen.getByRole("button", { name: "Hide hidden files" }));
    expect(api.listDirectory).toHaveBeenLastCalledWith(ROOT, ROOT, { showHidden: false, showIgnored: true });
    expect(screen.getByRole("button", { name: "Show hidden files" })).toHaveAttribute("aria-pressed", "false");

    await user.click(screen.getByRole("button", { name: "Hide ignored files" }));
    expect(api.listDirectory).toHaveBeenLastCalledWith(ROOT, ROOT, { showHidden: false, showIgnored: false });
  });

  it("moves the selection with the arrows and opens with Enter, focusing the editor", async () => {
    const { onOpenFile } = await renderPanel();
    tree().focus();

    press("ArrowDown");
    press("ArrowDown");
    expect(item("README.md")).toHaveAttribute("aria-selected", "true");
    expect(tree()).toHaveAttribute("aria-activedescendant", item("README.md").id);

    press("Enter");
    expect(onOpenFile).toHaveBeenCalledWith(`${ROOT}/README.md`, { focus: true });
  });

  it("goes back to the terminal on Esc", async () => {
    const { onEscape } = await renderPanel();
    press("Escape");
    expect(onEscape).toHaveBeenCalledTimes(1);
  });

  it("creates a file in the selected folder with Ctrl+N and opens it", async () => {
    const user = userEvent.setup();
    const { onOpenFile } = await renderPanel();
    vi.mocked(api.createFile).mockResolvedValue({ name: "a.ts", path: `${ROOT}/src/a.ts`, kind: "file" });
    await user.click(item("src"));

    press("n", { ctrlKey: true });
    const input = await screen.findByRole("textbox", { name: "New file name" });
    await waitFor(() => {
      expect(input).toHaveFocus();
    });
    await user.type(input, "a.ts{Enter}");

    expect(api.createFile).toHaveBeenCalledWith(ROOT, `${ROOT}/src`, "a.ts");
    await waitFor(() => {
      expect(onOpenFile).toHaveBeenCalledWith(`${ROOT}/src/a.ts`, { focus: true });
    });
  });

  it("creates a folder at the root with Ctrl+Shift+N; Esc cancels without leaving the tree", async () => {
    const user = userEvent.setup();
    const { onEscape } = await renderPanel();
    vi.mocked(api.createDirectory).mockResolvedValue({ name: "lib", path: `${ROOT}/lib`, kind: "directory" });

    press("N", { ctrlKey: true, shiftKey: true });
    await user.type(await screen.findByRole("textbox", { name: "New folder name" }), "lib{Enter}");
    expect(api.createDirectory).toHaveBeenCalledWith(ROOT, ROOT, "lib");

    press("N", { ctrlKey: true, shiftKey: true });
    await user.type(await screen.findByRole("textbox", { name: "New folder name" }), "x{Escape}");
    expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
    expect(api.createDirectory).toHaveBeenCalledTimes(1);
    expect(onEscape).not.toHaveBeenCalled();
  });

  it("renames with F2 without renaming the session, and open editors follow", async () => {
    const user = userEvent.setup();
    const onPathMoved = vi.fn();
    await renderPanel({ onPathMoved });
    detachDispatcher = attachShortcutDispatcher();
    const renameSession = vi.fn();
    registerShortcutHandler("session.rename", renameSession);
    vi.mocked(api.renameEntry).mockResolvedValue({ name: "GUIDE.md", path: `${ROOT}/GUIDE.md`, kind: "file" });
    await user.click(item("README.md"));

    await user.keyboard("{F2}");
    const input = await screen.findByRole("textbox", { name: "New name for README.md" });
    expect(input).toHaveValue("README.md");
    await user.clear(input);
    await user.type(input, "GUIDE.md{Enter}");

    expect(api.renameEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/README.md`, "GUIDE.md");
    await waitFor(() => {
      expect(onPathMoved).toHaveBeenCalledWith(`${ROOT}/README.md`, `${ROOT}/GUIDE.md`);
    });
    expect(renameSession).not.toHaveBeenCalled();
  });

  it("deletes a file with Del straight to the trash, and asks first for a folder", async () => {
    const user = userEvent.setup();
    await renderPanel();
    vi.mocked(api.deleteEntry).mockResolvedValue(undefined);

    await user.click(item("README.md"));
    await user.keyboard("{Delete}");
    expect(api.deleteEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/README.md`);

    await user.click(item("src"));
    await user.keyboard("{Delete}");
    const dialog = await screen.findByRole("alertdialog");
    expect(dialog).toHaveTextContent("Move “src” to the trash?");
    await user.click(within(dialog).getByRole("button", { name: "Cancel" }));
    expect(api.deleteEntry).toHaveBeenCalledTimes(1);

    tree().focus();
    await user.keyboard("{Delete}");
    await user.click(within(await screen.findByRole("alertdialog")).getByRole("button", { name: "Move to trash" }));
    expect(api.deleteEntry).toHaveBeenLastCalledWith(ROOT, `${ROOT}/src`);
  });

  it("duplicates with Ctrl+D", async () => {
    const user = userEvent.setup();
    await renderPanel();
    vi.mocked(api.duplicateEntry).mockResolvedValue({
      name: "README copy.md",
      path: `${ROOT}/README copy.md`,
      kind: "file",
    });

    await user.click(item("README.md"));
    await user.keyboard("{Control>}d{/Control}");

    expect(api.duplicateEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/README.md`);
  });

  it("does not run tree shortcuts while the focus is elsewhere (the terminal)", async () => {
    const user = userEvent.setup();
    await renderPanel();
    detachDispatcher = attachShortcutDispatcher();
    const terminal = document.createElement("textarea");
    terminal.setAttribute("aria-label", "terminal input");
    document.body.appendChild(terminal);
    await user.click(item("README.md"));

    terminal.focus();
    await user.keyboard("{Control>}d{/Control}{Control>}n{/Control}{Delete}{F2}{Control>}{Shift>}N{/Shift}{/Control}");

    expect(api.duplicateEntry).not.toHaveBeenCalled();
    expect(api.deleteEntry).not.toHaveBeenCalled();
    expect(screen.queryByRole("textbox", { name: /name/ })).not.toBeInTheDocument();
    terminal.remove();
  });

  it("shows the toolbar's current keys in its tooltips, and the label alone when unbound", async () => {
    await renderPanel();
    const newFile = screen.getByRole("button", { name: "New file" });
    const newFolder = screen.getByRole("button", { name: "New folder" });
    expect(newFile).toHaveAttribute("title", "New file (Ctrl+N)");

    act(() => {
      setShortcutOverrides({ "files.newFile": ["Ctrl+Alt+N"], "files.newFolder": [] });
    });

    expect(newFile).toHaveAttribute("title", "New file (Ctrl+Alt+N)");
    expect(newFolder).toHaveAttribute("title", "New folder");
  });

  it("offers every action in the context menu, with its shortcut", async () => {
    const user = userEvent.setup();
    await renderPanel();
    vi.mocked(api.copyText).mockResolvedValue(undefined);
    vi.mocked(api.revealInSystem).mockResolvedValue(undefined);
    await user.click(item("src"));
    await screen.findByRole("treeitem", { name: "main.ts" });

    fireEvent.contextMenu(item("main.ts"));
    const menu = await screen.findByRole("menu");
    const labels = within(menu).getAllByRole("menuitem").map((m) => m.textContent);
    expect(labels).toEqual([
      "New fileCtrlN",
      "New folderCtrlShiftN",
      "RenameF2",
      "DuplicateCtrlD",
      "DeleteDel",
      "Copy path",
      "Copy relative path",
      "Show in file manager",
    ]);
    await user.click(within(menu).getByRole("menuitem", { name: "Copy relative path" }));
    expect(api.copyText).toHaveBeenCalledWith("src/main.ts");

    fireEvent.contextMenu(item("main.ts"));
    await user.click(within(await screen.findByRole("menu")).getByRole("menuitem", { name: "Copy path" }));
    expect(api.copyText).toHaveBeenLastCalledWith(`${ROOT}/src/main.ts`);

    fireEvent.contextMenu(item("main.ts"));
    await user.click(within(await screen.findByRole("menu")).getByRole("menuitem", { name: "Show in file manager" }));
    expect(api.revealInSystem).toHaveBeenCalledWith(ROOT, `${ROOT}/src/main.ts`);

    fireEvent.contextMenu(item("main.ts"));
    await user.click(within(await screen.findByRole("menu")).getByRole("menuitem", { name: /^Rename/ }));
    const renameInput = await screen.findByRole("textbox", { name: "New name for main.ts" });
    await waitFor(() => {
      expect(renameInput).toHaveFocus();
    });
  });

  it("moves an entry into a folder by drag and drop", async () => {
    const onPathMoved = vi.fn();
    await renderPanel({ onPathMoved });
    vi.mocked(api.moveEntry).mockResolvedValue({ name: "README.md", path: `${ROOT}/src/README.md`, kind: "file" });
    const dataTransfer = { setData: vi.fn(), effectAllowed: "", dropEffect: "" };

    fireEvent.dragStart(item("README.md"), { dataTransfer });
    fireEvent.dragOver(item("src"), { dataTransfer });
    expect(item("src").className).toMatch(/ring-1/);
    fireEvent.drop(item("src"), { dataTransfer });

    expect(api.moveEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/README.md`, `${ROOT}/src`);
    await waitFor(() => {
      expect(onPathMoved).toHaveBeenCalledWith(`${ROOT}/README.md`, `${ROOT}/src/README.md`);
    });
  });

  it("does not drop an entry where it already is", async () => {
    await renderPanel();
    const dataTransfer = { setData: vi.fn(), effectAllowed: "", dropEffect: "" };

    fireEvent.dragStart(item("README.md"), { dataTransfer });
    fireEvent.drop(item("README.md"), { dataTransfer });

    expect(api.moveEntry).not.toHaveBeenCalled();
  });

  describe("only changes", () => {
    const filter = () => screen.getByRole("button", { name: "Only changes" });
    const names = () => within(tree()).queryAllByRole("treeitem").map((row) => row.textContent);
    const status = (entries: WorktreeFileStatusView["entries"], extra: Partial<WorktreeFileStatusView> = {}) => {
      vi.mocked(changesApi.worktreeFileStatus).mockResolvedValue({ root: ROOT, entries, truncated: false, ...extra });
    };
    const CHANGES: WorktreeFileStatusView["entries"] = [
      { path: "docs/gone.md", status: "deleted", staged: false },
      { path: "lib/deep/new.ts", status: "untracked", staged: false },
      { path: "src/main.ts", status: "modified", staged: false },
      { path: "z.ts", status: "conflicted", staged: false },
    ];
    /** The filter is on and its rows are the changes'. */
    async function renderFiltered(props: Partial<PanelProps> = {}) {
      status(CHANGES);
      const rendered = await renderPanel(props);
      fireEvent.click(filter());
      await screen.findByRole("treeitem", { name: "new.ts" });
      return rendered;
    }

    it("lists only the changed files with their folders, expanded and colored, without listing a folder (S6)", async () => {
      status(CHANGES);
      await renderPanel();
      expect(filter()).toHaveAttribute("aria-pressed", "false");
      expect(filter()).toHaveAttribute("title", "Show only the changed files");
      vi.mocked(api.listDirectory).mockClear();

      fireEvent.click(filter());

      await screen.findByRole("treeitem", { name: "new.ts" });
      expect(names()).toEqual(["lib", "deep", "new.ts", "src", "main.ts", "z.ts"]);
      expect(item("new.ts")).toHaveAttribute("data-git-status", "added");
      expect(item("new.ts")).toHaveAttribute("aria-level", "3");
      expect(item("main.ts")).toHaveAttribute("data-git-status", "modified");
      expect(item("z.ts")).toHaveAttribute("data-git-status", "conflicted");
      expect(item("lib")).toHaveAttribute("aria-expanded", "true");
      expect(filter()).toHaveAttribute("aria-pressed", "true");
      expect(filter()).toHaveAttribute("title", "Show all the files");
      expect(api.listDirectory).not.toHaveBeenCalled();
    });

    it("turns off the hidden and ignored toggles, which do not apply", async () => {
      await renderFiltered();
      expect(screen.getByRole("button", { name: "Hide hidden files" })).toBeDisabled();
      expect(screen.getByRole("button", { name: "Hide ignored files" })).toBeDisabled();

      fireEvent.click(filter());
      expect(screen.getByRole("button", { name: "Hide hidden files" })).toBeEnabled();
    });

    it("opens the normal file on click (S7)", async () => {
      const { onOpenFile } = await renderFiltered();

      fireEvent.click(item("main.ts"));

      expect(onOpenFile).toHaveBeenCalledWith(`${ROOT}/src/main.ts`, { focus: false });
    });

    it("follows the status, and says when nothing is changed (S8)", async () => {
      await renderFiltered();
      const announce = () => {
        act(() => {
          emitChangesUpdated?.({ root: ROOT, repository: `${ROOT}/.git`, reasons: ["workingTree"] });
        });
      };
      status([{ path: "other.ts", status: "added", staged: true }]);
      announce();
      await waitFor(
        () => {
          expect(names()).toEqual(["other.ts"]);
        },
        { timeout: REFRESH_DELAY_MS * 10 },
      );

      status([]);
      announce();
      expect(await screen.findByText("No changed files to show", {}, { timeout: REFRESH_DELAY_MS * 10 })).toBeVisible();
      expect(names()).toEqual([]);
    });

    it("shows the changes of the worktree the context moves to (S8)", async () => {
      const other = "/work/other";
      vi.mocked(changesApi.worktreeFileStatus).mockImplementation((directory) =>
        Promise.resolve({
          root: directory,
          entries: [{ path: directory === other ? "there.ts" : "here.ts", status: "added", staged: false }],
          truncated: false,
        }),
      );
      const { rerender } = render(<ColoredPanel root={ROOT} contextKey="s1" visibilityKey="p1" />);
      fireEvent.click(filter());
      await screen.findByRole("treeitem", { name: "here.ts" });

      rerender(<ColoredPanel root={other} contextKey="s1" visibilityKey="p1" />);

      await screen.findByRole("treeitem", { name: "there.ts" });
      expect(names()).toEqual(["there.ts"]);
    });

    it("gives the full tree back as it was, whatever was collapsed meanwhile (S9)", async () => {
      status(CHANGES);
      await renderPanel();
      fireEvent.click(item("src"));
      await screen.findByRole("treeitem", { name: "main.ts" });

      fireEvent.click(filter());
      await screen.findByRole("treeitem", { name: "new.ts" });
      fireEvent.click(item("src"));
      expect(names()).toEqual(["lib", "deep", "new.ts", "src", "z.ts"]);
      fireEvent.click(filter());

      expect(names()).toEqual(["src", "main.ts", "README.md"]);
    });

    it("says it is reading until the status is read, and that there is none outside git", async () => {
      let fail: (error: unknown) => void = () => undefined;
      vi.mocked(changesApi.worktreeFileStatus).mockImplementation(
        () =>
          new Promise((_resolve, reject) => {
            fail = reject;
          }),
      );
      await renderPanel();
      fireEvent.click(filter());
      expect(within(tree()).getByText("Loading…")).toBeVisible();

      await act(async () => {
        fail({ kind: "notARepository", message: "not a git repository" });
        await Promise.resolve();
      });

      expect(await within(tree()).findByText(/Git has no status for this folder/)).toBeVisible();
      expect(screen.queryByText("No changed files to show")).toBeNull();
      fireEvent.click(filter());
      expect(names()).toEqual(["src", "README.md"]);
    });

    it("says when the list of changes was cut, only while it filters", async () => {
      const cut = /Too many changes/;
      status(CHANGES, { truncated: true });
      await renderPanel();
      expect(screen.queryByText(cut)).toBeNull();

      fireEvent.click(filter());

      expect(await screen.findByText(cut)).toBeVisible();
    });

    it("moves, collapses and expands with the arrows", async () => {
      await renderFiltered();
      tree().focus();

      press("ArrowDown");
      press("ArrowLeft");
      expect(names()).toEqual(["lib", "src", "main.ts", "z.ts"]);
      press("ArrowRight");
      expect(names()).toContain("new.ts");
      press("ArrowDown");
      press("ArrowDown");
      expect(item("new.ts")).toHaveAttribute("aria-selected", "true");
      press("ArrowLeft");
      expect(item("deep")).toHaveAttribute("aria-selected", "true");
    });

    it("renames, deletes, moves and creates on its rows", async () => {
      const user = userEvent.setup();
      const onPathMoved = vi.fn();
      const { onOpenFile } = await renderFiltered({ onPathMoved });
      vi.mocked(api.renameEntry).mockResolvedValue({ name: "app.ts", path: `${ROOT}/src/app.ts`, kind: "file" });
      vi.mocked(api.deleteEntry).mockResolvedValue(undefined);
      vi.mocked(api.moveEntry).mockResolvedValue({ name: "z.ts", path: `${ROOT}/src/z.ts`, kind: "file" });
      vi.mocked(api.createFile).mockResolvedValue({ name: "b.ts", path: `${ROOT}/lib/deep/b.ts`, kind: "file" });

      await user.click(item("main.ts"));
      await user.keyboard("{F2}");
      const input = await screen.findByRole("textbox", { name: "New name for main.ts" });
      await user.clear(input);
      await user.type(input, "app.ts{Enter}");
      expect(api.renameEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/src/main.ts`, "app.ts");

      const dataTransfer = { setData: vi.fn(), effectAllowed: "", dropEffect: "" };
      fireEvent.dragStart(item("z.ts"), { dataTransfer });
      fireEvent.drop(item("src"), { dataTransfer });
      expect(api.moveEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/z.ts`, `${ROOT}/src`);

      fireEvent.contextMenu(item("z.ts"));
      await user.click(within(await screen.findByRole("menu")).getByRole("menuitem", { name: /^Delete/ }));
      expect(api.deleteEntry).toHaveBeenCalledWith(ROOT, `${ROOT}/z.ts`);

      // Collapsed by the click: the new file's folder opens for its name.
      await user.click(item("deep"));
      expect(names()).not.toContain("new.ts");
      await user.keyboard("{Control>}n{/Control}");
      await user.type(await screen.findByRole("textbox", { name: "New file name" }), "b.ts{Enter}");
      expect(api.createFile).toHaveBeenCalledWith(ROOT, `${ROOT}/lib/deep`, "b.ts");
      await waitFor(() => {
        expect(onOpenFile).toHaveBeenCalledWith(`${ROOT}/lib/deep/b.ts`, { focus: true });
      });
      expect(names()).toContain("new.ts");

      fireEvent.click(filter());
      expect(item("src")).toHaveAttribute("aria-expanded", "false");
    });
  });

  it("shows why an operation failed", async () => {
    const user = userEvent.setup();
    await renderPanel();
    vi.mocked(api.duplicateEntry).mockRejectedValue({ kind: "io", message: "disk full" });

    await user.click(item("README.md"));
    await user.keyboard("{Control>}d{/Control}");

    expect(await screen.findByRole("alert")).toHaveTextContent("The file system refused");
  });

  it("refreshes on outside changes and reloads open files under the root", async () => {
    await renderPanel();
    await waitFor(() => {
      expect(api.watchRoot).toHaveBeenCalledWith(ROOT);
    });
    const externalChange = vi.spyOn(useEditorStore.getState(), "externalChange");
    useEditorStore.setState({ externalChange });
    disk[ROOT] = [...(disk[ROOT] ?? []), entry(`${ROOT}/NEW.md`, "file")];

    await act(async () => {
      emitChange({ root: ROOT, paths: [`${ROOT}/NEW.md`] });
      await Promise.resolve();
    });

    expect(await screen.findByRole("treeitem", { name: "NEW.md" })).toBeInTheDocument();
    expect(externalChange).toHaveBeenCalledWith(ROOT, [`${ROOT}/NEW.md`]);
  });

  it("stops watching when unmounted", async () => {
    const { unmount } = render(<FileTreePanel root={ROOT} />);
    await waitFor(() => {
      expect(api.watchRoot).toHaveBeenCalled();
    });
    await act(async () => {
      await Promise.resolve();
    });
    unmount();
    expect(api.unwatchRoot).toHaveBeenCalledWith(ROOT);
  });
});
