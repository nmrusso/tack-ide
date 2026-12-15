import { act, screen, waitFor } from "@testing-library/react";
import type userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "@/features/files/adapters/filesApi";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { useFileTreeStore } from "@/features/files/ui/stores/fileTreeStore";
import { attachShortcutDispatcher, resetShortcutHandlers } from "@/shared/shortcuts";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { renderApp } from "@/shared/testing/renderApp";
import { FileFinderDialog } from "./FileFinderDialog";

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof api>();
  return { isFilesCommandError: actual.isFilesCommandError, findFiles: vi.fn(), readFile: vi.fn() };
});

const ROOT = "/work/app";
let detach: () => void;

const ctrlShiftP = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.keyboard("{Control>}{Shift>}P{/Shift}{/Control}");
};

beforeEach(() => {
  // cmdk measures its list.
  installFakeResizeObserver();
  resetShortcutHandlers();
  detach = attachShortcutDispatcher();
  vi.mocked(api.readFile).mockResolvedValue({ kind: "text", content: "", version: { hash: "h", modifiedMs: 1 } });
  vi.mocked(api.findFiles).mockImplementation((_root, query) =>
    Promise.resolve(
      query === "nothing"
        ? []
        : [
            { name: "main.ts", path: `${ROOT}/src/main.ts`, relativePath: "src/main.ts" },
            { name: "main.rs", path: `${ROOT}/crates/x/main.rs`, relativePath: "crates/x/main.rs" },
          ],
    ),
  );
});

afterEach(() => {
  detach();
  vi.unstubAllGlobals();
});

/** The finder as the app mounts it (StrictMode). */
async function renderFinder(root: string | null = ROOT, onOpenFile?: (path: string) => void) {
  const { user } = await renderApp(() => <FileFinderDialog root={root} {...(onOpenFile ? { onOpenFile } : {})} />);
  return user;
}

describe("file finder", () => {
  it("opens with Ctrl+Shift+P and finds files by name, best first", async () => {
    const user = await renderFinder();

    await ctrlShiftP(user);
    const dialog = screen.getByRole("dialog", { name: "Find file by name" });
    // The same overlay as the command palette.
    expect(dialog).toHaveAttribute("data-slot", "command-dialog");
    const input = await screen.findByRole("combobox", { name: "Find file by name" });
    expect(input).toHaveFocus();
    expect(screen.getByRole("listbox", { name: "Matching files" })).toBeInTheDocument();
    await user.type(input, "main");

    const options = await screen.findAllByRole("option");
    expect(options.map((o) => o.textContent)).toEqual(["main.tssrc/main.ts", "main.rscrates/x/main.rs"]);
    expect(api.findFiles).toHaveBeenLastCalledWith(ROOT, "main", { showHidden: true, showIgnored: true });
  });

  it("searches with the tree's hidden and ignored toggles", async () => {
    useFileTreeStore.setState({ showHidden: false, showIgnored: true });
    const user = await renderFinder();

    await ctrlShiftP(user);
    await user.type(await screen.findByRole("combobox"), "x");

    await waitFor(() => {
      expect(api.findFiles).toHaveBeenCalledWith(ROOT, "x", { showHidden: false, showIgnored: true });
    });
  });

  it("never offers anything inside .git", async () => {
    vi.mocked(api.findFiles).mockResolvedValueOnce([
      { name: ".git", path: `${ROOT}/.git`, relativePath: ".git" },
      { name: "config", path: `${ROOT}/.git/config`, relativePath: ".git/config" },
      { name: ".env", path: `${ROOT}/.env`, relativePath: ".env" },
    ]);
    const user = await renderFinder();

    await ctrlShiftP(user);
    await user.type(await screen.findByRole("combobox"), "g");

    const options = await screen.findAllByRole("option");
    expect(options.map((o) => o.textContent)).toEqual([".env.env"]);
  });

  it("opens the chosen file with the arrows and Enter, then closes", async () => {
    const user = await renderFinder();

    await ctrlShiftP(user);
    await user.type(await screen.findByRole("combobox"), "main");
    await screen.findAllByRole("option");
    await user.keyboard("{ArrowDown}");
    expect(screen.getAllByRole("option")[1]).toHaveAttribute("aria-selected", "true");
    await user.keyboard("{Enter}");

    await waitFor(() => {
      expect(useEditorStore.getState().activePath).toBe(`${ROOT}/crates/x/main.rs`);
    });
    expect(useEditorStore.getState().pendingFocus).toBe(`${ROOT}/crates/x/main.rs`);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("moves with the arrows and stops at the ends; a click opens a match", async () => {
    const onOpenFile = vi.fn();
    const user = await renderFinder(ROOT, onOpenFile);

    await ctrlShiftP(user);
    await user.type(await screen.findByRole("combobox"), "main");
    await screen.findAllByRole("option");
    await user.keyboard("{ArrowUp}");
    expect(screen.getAllByRole("option")[0]).toHaveAttribute("aria-selected", "true");
    await user.keyboard("{ArrowDown}{ArrowDown}");
    expect(screen.getAllByRole("option")[1]).toHaveAttribute("aria-selected", "true");

    await user.click(screen.getByRole("option", { name: /^main\.ts/ }));
    expect(onOpenFile).toHaveBeenCalledWith(`${ROOT}/src/main.ts`);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("Esc closes it, the keyboard goes back to where it was, and it opens again empty", async () => {
    const user = await renderFinder();
    const before = document.createElement("button");
    document.body.append(before);
    before.focus();

    await ctrlShiftP(user);
    await user.type(await screen.findByRole("combobox"), "main");
    await screen.findAllByRole("option");
    await user.keyboard("{Escape}");

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(before).toHaveFocus();
    await ctrlShiftP(user);
    expect(await screen.findByRole("combobox")).toHaveValue("");
    expect(screen.queryAllByRole("option")).toEqual([]);
    before.remove();
  });

  it("says when nothing matches", async () => {
    const user = await renderFinder();

    await ctrlShiftP(user);
    await user.type(await screen.findByRole("combobox"), "nothing");

    expect(await screen.findByText("No matching files")).toBeInTheDocument();
  });

  it("does nothing without a root", async () => {
    const user = await renderFinder(null);

    await ctrlShiftP(user);
    await act(async () => {
      await Promise.resolve();
    });

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });
});
