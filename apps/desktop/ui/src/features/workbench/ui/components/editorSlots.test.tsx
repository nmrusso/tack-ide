import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CodeEditor, setEditorSlots } from "@/features/files";
import { installCodeMirrorDomStubs } from "@/shared/testing/codeMirrorDom";
import { EDITOR_SLOTS } from "./editorSlots";

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => ({
  ...(await (await import("@/features/files/adapters/filesApi.fake")).mockFilesApi(importOriginal)),
  readFile: vi.fn(async () => (await import("@/features/files/testing")).textFile("const a = 1;\n")),
}));
vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) => ({
  ...(await (await import("@/features/changes/adapters/changesApi.fake")).mockChangesApi(importOriginal)),
  worktreeFileStatus: vi.fn(() =>
    Promise.resolve({ root: "/work/app", entries: [{ path: "src/main.ts", status: "modified", staged: false }], truncated: false }),
  ),
  fileLineChanges: vi.fn(() => Promise.resolve([{ kind: "modified", startLine: 1, endLine: 1 }])),
}));
vi.mock("@/features/assist/adapters/assistApi");

const ROOT = "/work/app";
const MAIN = `${ROOT}/src/main.ts`;

let restoreSlots: () => void = () => undefined;

beforeEach(() => {
  installCodeMirrorDomStubs();
  restoreSlots = setEditorSlots(EDITOR_SLOTS);
});

afterEach(() => {
  restoreSlots();
});

describe("what the workbench plugs into the code editor", () => {
  it("the changes' gutter marks the changed lines and Ctrl+K opens the code assistant", async () => {
    render(
      <StrictMode>
        <CodeEditor root={ROOT} path={MAIN} />
      </StrictMode>,
    );
    const editor = await screen.findByRole("textbox", { name: "Editor" });

    await waitFor(() => {
      expect(document.querySelector(".cm-git-marker.cm-git-modified")).toBeInTheDocument();
    });

    act(() => {
      fireEvent.keyDown(editor, { key: "k", code: "KeyK", ctrlKey: true });
    });
    expect(await screen.findByRole("group", { name: "Code assistant" })).toBeInTheDocument();
  });
});
