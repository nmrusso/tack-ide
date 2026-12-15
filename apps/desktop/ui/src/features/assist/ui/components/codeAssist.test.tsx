import { undo } from "@codemirror/commands";
import { EditorSelection } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useCodeAssist } from "@/features/assist";
import * as assistApi from "@/features/assist/adapters/assistApi";
import { emitAssist, resetAssistApiFake } from "@/features/assist/adapters/assistApi.fake";
import { resetAssistStore } from "@/features/assist/ui/stores/assistStore";
import type { FileContentView, WorktreeFileStatusView } from "@/bindings";
import { CodeEditor, isDirty, setEditorSlots } from "@/features/files";
import { useEditorStore } from "@/features/files/testing";
import { appSettings } from "@/features/settings/testing";
import { useAppSettingsStore, useSettingsDialogStore } from "@/features/settings";
import { i18n } from "@/shared/i18n";
import { resetShortcutOverrides, setShortcutOverrides } from "@/shared/shortcuts";
import { installCodeMirrorDomStubs } from "@/shared/testing/codeMirrorDom";

vi.mock("@/features/assist/adapters/assistApi", async (importOriginal) =>
  (await import("@/features/assist/adapters/assistApi.fake")).mockAssistApi(importOriginal),
);

vi.mock("@/features/files/adapters/filesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof filesApi>();
  return { isFilesCommandError: actual.isFilesCommandError, readFile: vi.fn(), writeFile: vi.fn(), findFiles: vi.fn() };
});

vi.mock("@/features/changes/adapters/changesApi", async (importOriginal) => {
  const actual = await importOriginal<typeof changesApi>();
  return {
    isChangesCommandError: actual.isChangesCommandError,
    worktreeFileStatus: vi.fn(),
    fileLineChanges: vi.fn(),
    listChanges: vi.fn(),
    readFileAtRevision: vi.fn(),
    onChangesUpdated: vi.fn(() => Promise.resolve(() => undefined)),
  };
});

// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.
const changesApi = await vi.importMock<typeof import("@/features/changes/adapters/changesApi")>("@/features/changes/adapters/changesApi");
const filesApi = await vi.importMock<typeof import("@/features/files/adapters/filesApi")>("@/features/files/adapters/filesApi");

const ROOT = "/work/app";
const MAIN = `${ROOT}/src/main.ts`;
const DOC = "const a = 1;\nlet b = 2;\nlet c = 3;\nexport { a };\n";
const CLEAN: WorktreeFileStatusView = { root: ROOT, entries: [], truncated: false };
const text = (content: string): FileContentView => ({ kind: "text", content, version: { hash: "h1", modifiedMs: 1 } });

function editorView(): EditorView {
  const content = document.querySelector<HTMLElement>(".cm-content");
  const view = content ? EditorView.findFromDOM(content) : null;
  if (!view) throw new Error("no editor");
  return view;
}

const editorContent = () => screen.getByRole("textbox", { name: "Editor" });
const panel = () => screen.getByRole("group", { name: "Code assistant" });
const prompt = () => within(panel()).getByRole("textbox", { name: "Instruction for the assistant" });

async function renderEditor() {
  const user = userEvent.setup();
  const onEscape = vi.fn();
  render(
    <StrictMode>
      <CodeEditor root={ROOT} path={MAIN} onEscape={onEscape} />
    </StrictMode>,
  );
  await screen.findByRole("textbox", { name: "Editor" });
  return { user, onEscape };
}

/** Selects from `from` to `to` (document offsets), the way a drag does. */
function select(from: number, to = from) {
  act(() => {
    editorView().dispatch({ selection: EditorSelection.single(from, to) });
  });
}

function pressInEditor(init: KeyboardEventInit) {
  act(() => {
    fireEvent.keyDown(editorContent(), init);
  });
}

const ctrlK = { key: "k", code: "KeyK", ctrlKey: true };

/** Opens the prompt on lines 2–3 and sends `instruction`. */
async function sendOnLines2And3(user: ReturnType<typeof userEvent.setup>, instruction: string) {
  select(DOC.indexOf("b = 2"), DOC.indexOf("c = 3"));
  pressInEditor(ctrlK);
  await user.type(prompt(), `${instruction}{Enter}`);
  await waitFor(() => {
    expect(assistApi.startAssist).toHaveBeenCalled();
  });
}

function act_emit(event: Parameters<typeof emitAssist>[0]) {
  act(() => {
    emitAssist(event);
  });
}

let restoreSlots: () => void = () => undefined;

afterEach(() => {
  restoreSlots();
});

beforeEach(() => {
  // The assistant plugged into the editor, as the workbench does.
  restoreSlots = setEditorSlots({ contribute: useCodeAssist });
  installCodeMirrorDomStubs();
  resetAssistApiFake(assistApi);
  resetAssistStore();
  resetShortcutOverrides();
  useAppSettingsStore.setState({ settings: appSettings() });
  vi.mocked(changesApi.worktreeFileStatus).mockReset().mockResolvedValue(CLEAN);
  vi.mocked(changesApi.fileLineChanges).mockReset().mockResolvedValue([]);
  vi.mocked(filesApi.readFile).mockResolvedValue(text(DOC));
});

describe("opening the assistant", () => {
  it("Ctrl+K opens the prompt under the selection, in Edit mode, with the keyboard in it", async () => {
    await renderEditor();
    select(DOC.indexOf("b = 2"), DOC.indexOf("c = 3"));

    pressInEditor(ctrlK);

    expect(panel()).toHaveTextContent("Lines 2–3");
    expect(within(panel()).getByRole("button", { name: "Edit" })).toHaveAttribute("aria-pressed", "true");
    expect(within(panel()).getByRole("button", { name: "Ask" })).toHaveAttribute("aria-pressed", "false");
    await waitFor(() => {
      expect(prompt()).toHaveFocus();
    });
    // The target lines are marked while the prompt is open.
    expect(document.querySelectorAll(".cm-assist-target")).toHaveLength(2);
  });

  it("with nothing selected it works at the cursor", async () => {
    await renderEditor();
    select(DOC.indexOf("export"));

    pressInEditor(ctrlK);

    expect(panel()).toHaveTextContent("Line 4, column 1");
  });

  it("Esc closes the prompt and gives the keyboard back to the editor, not the terminal", async () => {
    const { user, onEscape } = await renderEditor();
    pressInEditor(ctrlK);
    await waitFor(() => {
      expect(prompt()).toHaveFocus();
    });

    await user.keyboard("{Escape}");

    expect(screen.queryByRole("group", { name: "Code assistant" })).not.toBeInTheDocument();
    expect(onEscape).not.toHaveBeenCalled();
    expect(editorView().hasFocus).toBe(true);
  });

  it("answers to the binding the user gave it", async () => {
    await renderEditor();
    setShortcutOverrides({ "assist.open": ["Ctrl+Shift+Y"] });

    pressInEditor(ctrlK);
    expect(screen.queryByRole("group", { name: "Code assistant" })).not.toBeInTheDocument();

    pressInEditor({ key: "Y", code: "KeyY", ctrlKey: true, shiftKey: true });
    expect(panel()).toBeInTheDocument();
  });

  it("shows the keys of each action in its tooltip", async () => {
    await renderEditor();
    pressInEditor(ctrlK);

    expect(within(panel()).getByRole("button", { name: "Send" })).toHaveAttribute("title", "Send (Enter)");
    expect(within(panel()).getByRole("button", { name: "Close" })).toHaveAttribute("title", "Close (Esc)");
  });
});

describe("running a request", () => {
  it("Enter sends the file, its language, the selection with its lines, the context and the instruction", async () => {
    const { user } = await renderEditor();

    await sendOnLines2And3(user, "rename b");

    expect(assistApi.startAssist).toHaveBeenCalledWith({
      mode: "edit",
      root: ROOT,
      filePath: MAIN,
      language: "typescript",
      target: { kind: "selection", startLine: 2, endLine: 3, text: "let b = 2;\nlet c = 3;" },
      contextBefore: "const a = 1;\n",
      contextAfter: "\nexport { a };\n",
      instruction: "rename b",
      mentions: [],
      followUp: null,
    });
    expect(assistApi.onAssistProgress).toHaveBeenCalled();
  });

  it("shows what the agent is doing, and Esc cancels back to the prompt with the instruction", async () => {
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");

    expect(panel()).toHaveTextContent("Claude Code is working on it…");
    act_emit({ kind: "tool", requestId: "r1", tool: "Read", target: "src/util.ts" });
    expect(within(panel()).getByRole("status")).toHaveTextContent("Reading src/util.ts");
    act_emit({ kind: "tool", requestId: "r1", tool: "Grep", target: "useB" });
    expect(within(panel()).getByRole("status")).toHaveTextContent("Searching for useB");

    await user.keyboard("{Escape}");

    expect(assistApi.cancelAssist).toHaveBeenCalledWith("r1");
    expect(prompt()).toHaveValue("rename b");
  });

  it("streams the code of an Edit without the answer's marker lines", async () => {
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");

    act_emit({ kind: "text", requestId: "r1", text: "<<<TACK-CODE-BEGIN-n0nce>>>\nlet count = 2;\n<<<TACK-CODE-END-n0nce>>>\n" });

    expect(panel()).toHaveTextContent("let count = 2;");
    expect(panel()).not.toHaveTextContent("TACK-CODE");
  });

  it("cancels with its button too", async () => {
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");

    await user.click(within(panel()).getByRole("button", { name: "Cancel" }));

    expect(assistApi.cancelAssist).toHaveBeenCalledWith("r1");
  });

  it("runs on the provider picked for this request", async () => {
    const { user } = await renderEditor();
    pressInEditor(ctrlK);

    const provider = within(panel()).getByRole("combobox", { name: "Run on" });
    expect(provider).toHaveTextContent("Claude Code (Settings)");
    await user.click(provider);
    await user.click(screen.getByRole("option", { name: "Codex" }));
    await user.type(prompt(), "explain{Enter}");

    await waitFor(() => {
      expect(assistApi.startAssist).toHaveBeenCalledWith(expect.objectContaining({ provider: "codex" }));
    });
  });

  it("Ask mode sends a question", async () => {
    const { user } = await renderEditor();
    pressInEditor(ctrlK);

    await user.click(within(panel()).getByRole("button", { name: "Ask" }));
    expect(prompt()).toHaveAttribute("placeholder", "Ask about this code… (@ adds a file)");
    await user.type(prompt(), "what is a?{Enter}");

    await waitFor(() => {
      expect(assistApi.startAssist).toHaveBeenCalledWith(expect.objectContaining({ mode: "ask", instruction: "what is a?" }));
    });
  });
});

describe("@ mentions", () => {
  it("completes paths of the project and sends them as context", async () => {
    vi.mocked(assistApi.findMentionCandidates).mockResolvedValue(["src/util.ts", "src/utils/index.ts"]);
    const { user } = await renderEditor();
    pressInEditor(ctrlK);

    await user.type(prompt(), "use @ut");
    const option = await within(panel()).findByRole("option", { name: "src/util.ts" });
    expect(assistApi.findMentionCandidates).toHaveBeenLastCalledWith(ROOT, "ut");
    expect(option).toHaveAttribute("aria-selected", "true");

    await user.keyboard("{ArrowDown}{ArrowUp}{Enter}");
    expect(prompt()).toHaveValue("use @src/util.ts ");
    expect(within(panel()).queryByRole("listbox")).not.toBeInTheDocument();

    await user.type(prompt(), "here{Enter}");
    await waitFor(() => {
      expect(assistApi.startAssist).toHaveBeenCalledWith(
        expect.objectContaining({ instruction: "use @src/util.ts here", mentions: ["src/util.ts"] }),
      );
    });
  });

  it("Esc closes the list without closing the prompt", async () => {
    vi.mocked(assistApi.findMentionCandidates).mockResolvedValue(["src/util.ts"]);
    const { user } = await renderEditor();
    pressInEditor(ctrlK);
    await user.type(prompt(), "@u");
    await within(panel()).findByRole("listbox");

    await user.keyboard("{Escape}");

    expect(within(panel()).queryByRole("listbox")).not.toBeInTheDocument();
    expect(panel()).toBeInTheDocument();
  });
});

describe("an Edit result", () => {
  it("shows as a diff over the selection; Ctrl+Enter puts it in the buffer (undoable, unsaved)", async () => {
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");

    act_emit({ kind: "done", requestId: "r1", replacement: "let count = 2;\nlet c = 3;", markdown: null });

    expect(document.querySelectorAll(".cm-assist-removed")).toHaveLength(2);
    expect(within(panel()).getByRole("region", { name: "Proposed code" })).toHaveTextContent("let count = 2;");
    expect(within(panel()).getByRole("button", { name: "Accept" })).toHaveAttribute("title", "Accept (Ctrl+Enter)");
    expect(editorView().state.doc.toString()).toBe(DOC);

    await user.keyboard("{Control>}{Enter}{/Control}");

    expect(editorView().state.doc.toString()).toBe("const a = 1;\nlet count = 2;\nlet c = 3;\nexport { a };\n");
    expect(screen.queryByRole("group", { name: "Code assistant" })).not.toBeInTheDocument();
    expect(document.querySelectorAll(".cm-assist-removed")).toHaveLength(0);
    expect(editorView().hasFocus).toBe(true);
    const file = useEditorStore.getState().files.find((f) => f.path === MAIN);
    expect(file && isDirty(file)).toBe(true);

    act(() => {
      undo(editorView());
    });
    expect(editorView().state.doc.toString()).toBe(DOC);
  });

  it("Esc rejects it: the buffer stays as it was", async () => {
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");
    act_emit({ kind: "done", requestId: "r1", replacement: "nope", markdown: null });

    await user.keyboard("{Escape}");

    expect(editorView().state.doc.toString()).toBe(DOC);
    expect(screen.queryByRole("group", { name: "Code assistant" })).not.toBeInTheDocument();
    expect(document.querySelectorAll(".cm-assist-removed")).toHaveLength(0);
  });

  it("is accepted or rejected from the editor too", async () => {
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");
    act_emit({ kind: "done", requestId: "r1", replacement: "let x = 2;\nlet c = 3;", markdown: null });
    act(() => {
      editorView().focus();
    });

    pressInEditor({ key: "Enter", ctrlKey: true });

    expect(editorView().state.doc.toString()).toContain("let x = 2;");
  });

  it("with no selection, is a block added at the cursor", async () => {
    const { user } = await renderEditor();
    select(DOC.indexOf("export"));
    pressInEditor(ctrlK);
    await user.type(prompt(), "add d{Enter}");
    await waitFor(() => {
      expect(assistApi.startAssist).toHaveBeenCalledWith(
        expect.objectContaining({ target: { kind: "cursor", line: 4, column: 1 } }),
      );
    });

    act_emit({ kind: "done", requestId: "r1", replacement: "let d = 4;\n", markdown: null });

    expect(document.querySelectorAll(".cm-assist-removed")).toHaveLength(0);
    expect(within(panel()).getByRole("region", { name: "Code to insert at the cursor" })).toHaveTextContent("let d = 4;");
    await user.click(within(panel()).getByRole("button", { name: "Accept" }));
    expect(editorView().state.doc.toString()).toBe("const a = 1;\nlet b = 2;\nlet c = 3;\nlet d = 4;\nexport { a };\n");
  });

  it("is refined with a follow-up that carries the previous attempt", async () => {
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");
    act_emit({ kind: "done", requestId: "r1", replacement: "let count = 2;\nlet c = 3;", markdown: null });

    await user.type(within(panel()).getByRole("textbox", { name: "Follow-up" }), "call it total{Enter}");

    await waitFor(() => {
      expect(assistApi.startAssist).toHaveBeenLastCalledWith(
        expect.objectContaining({
          instruction: "call it total",
          followUp: { previousInstruction: "rename b", previousAnswer: "let count = 2;\nlet c = 3;" },
        }),
      );
    });
    expect(panel()).toHaveTextContent("working on it");
  });
});

describe("an Ask answer", () => {
  async function ask(user: ReturnType<typeof userEvent.setup>) {
    select(DOC.indexOf("let b"), DOC.indexOf("let b") + "let b = 2;".length);
    pressInEditor(ctrlK);
    await user.click(within(panel()).getByRole("button", { name: "Ask" }));
    await user.type(prompt(), "what?{Enter}");
    await waitFor(() => {
      expect(assistApi.startAssist).toHaveBeenCalled();
    });
  }

  it("streams as Markdown, then its code blocks replace the selection", async () => {
    const { user } = await renderEditor();
    await ask(user);

    act_emit({ kind: "text", requestId: "r1", text: "It is **two**" });
    expect(within(panel()).getByText("two").tagName).toBe("STRONG");

    act_emit({ kind: "done", requestId: "r1", replacement: null, markdown: "It is **two**.\n\n```ts\nlet b = 22;\n```\n" });
    const answer = within(panel()).getByRole("region", { name: "Answer" });
    expect(answer).toHaveTextContent("It is two.");

    await user.click(within(answer).getByRole("button", { name: "Replace selection" }));

    expect(editorView().state.doc.toString()).toBe("const a = 1;\nlet b = 22;\nlet c = 3;\nexport { a };\n");
    expect(screen.queryByRole("group", { name: "Code assistant" })).not.toBeInTheDocument();
  });

  it("inserts a code block at the cursor", async () => {
    const { user } = await renderEditor();
    await ask(user);
    act_emit({ kind: "done", requestId: "r1", replacement: null, markdown: "Use:\n\n```\n// note\n```\n" });
    select(0);

    await user.click(within(panel()).getByRole("button", { name: "Insert at cursor" }));

    // At the start of a line, the block keeps its own line.
    expect(editorView().state.doc.toString()).toBe(`// note\n${DOC}`);
  });

  it("has no Replace selection without a selection, and closes with Esc", async () => {
    const { user } = await renderEditor();
    pressInEditor(ctrlK);
    await user.click(within(panel()).getByRole("button", { name: "Ask" }));
    await user.type(prompt(), "what?{Enter}");
    await waitFor(() => {
      expect(assistApi.startAssist).toHaveBeenCalled();
    });
    act_emit({ kind: "done", requestId: "r1", replacement: null, markdown: "```\nx\n```" });

    expect(within(panel()).queryByRole("button", { name: "Replace selection" })).not.toBeInTheDocument();
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("group", { name: "Code assistant" })).not.toBeInTheDocument();
  });
});

describe("errors", () => {
  it("say what to do when the CLI is not logged in, and Try again sends it again", async () => {
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");

    act_emit({ kind: "error", requestId: "r1", error: "notAuthenticated", message: "Not logged in." });

    const alert = within(panel()).getByRole("alert");
    expect(alert).toHaveTextContent(
      "Claude Code is not logged in. Run “claude” in a terminal and log in with /login, then try again.",
    );
    expect(alert).toHaveTextContent("Not logged in.");
    await user.click(within(panel()).getByRole("button", { name: "Try again" }));
    expect(assistApi.startAssist).toHaveBeenCalledTimes(2);
  });

  it("offer the Assistant settings when the CLI is missing", async () => {
    vi.mocked(assistApi.startAssist).mockRejectedValueOnce({ kind: "cliMissing", message: "claude: not found" });
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");

    expect(await within(panel()).findByRole("alert")).toHaveTextContent("Claude Code is not installed");
    await user.click(within(panel()).getByRole("button", { name: "Assistant settings" }));

    expect(useSettingsDialogStore.getState()).toMatchObject({ open: true, section: "assistant" });
  });

  it("name the provider that ran and the limits to wait for", async () => {
    const { user } = await renderEditor();
    await sendOnLines2And3(user, "rename b");

    act_emit({ kind: "error", requestId: "r1", error: "rateLimited", message: "" });

    expect(within(panel()).getByRole("alert")).toHaveTextContent("Claude Code reached its usage limit. Try again later");
    await user.click(within(panel()).getByRole("button", { name: "Edit the instruction" }));
    expect(prompt()).toHaveValue("rename b");
  });
});

describe("in Spanish", () => {
  it("shows the prompt and the result in the user's language", async () => {
    await i18n.changeLanguage("es");
    const { user } = await renderEditor();
    select(DOC.indexOf("b = 2"), DOC.indexOf("c = 3"));
    pressInEditor(ctrlK);

    const group = screen.getByRole("group", { name: "Asistente de código" });
    expect(group).toHaveTextContent("Líneas 2–3");
    await user.type(within(group).getByRole("textbox", { name: "Instrucción para el asistente" }), "renombra{Enter}");
    act_emit({ kind: "done", requestId: "r1", replacement: "x", markdown: null });

    expect(within(group).getByRole("button", { name: "Aceptar" })).toHaveAttribute("title", "Aceptar (Ctrl+Enter)");
    expect(within(group).getByRole("button", { name: "Rechazar" })).toBeInTheDocument();
  });
});
