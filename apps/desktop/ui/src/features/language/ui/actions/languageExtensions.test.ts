import { LSPPlugin, showSignatureHelp, signatureHelp } from "@codemirror/lsp-client";
import { EditorState, type Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { FakeLanguageBackend, type FakeLanguageServer } from "@/features/language/adapters/lsp/languageBackend.fake";
import { LanguageConnections } from "@/features/language/adapters/lsp/languageConnections";
import { languageNotices, useLanguageNoticeStore } from "@/features/language/ui/stores/languageNoticeStore";
import { openExternal } from "@/shared/adapters/opener";
import { i18n } from "@/shared/i18n";
import { baseExtensions, languageForFence } from "@/shared/lib/codemirror/setup";
import { buildLanguageExtensions } from "./languageExtensions";
import { languageFeatures } from "../components/languageFeatures";
import { stubTextLayout } from "@/shared/testing/jsdomTextLayout";

vi.mock("@/shared/adapters/opener", () => ({ openExternal: vi.fn(() => Promise.resolve(true)) }));

const ROOT = "/work/app";
const FILE = "/work/app/src/main.ts";
const SOURCE = "const greet = 1;\nconsole.log(greet);\n";

let backend: FakeLanguageBackend;
let connections: LanguageConnections;
const views: EditorView[] = [];

beforeAll(() => {
  stubTextLayout();
});

beforeEach(() => {
  backend = new FakeLanguageBackend();
  connections = new LanguageConnections(backend, languageNotices, { clientExtensions: languageFeatures() });
});

afterEach(() => {
  for (const view of views.splice(0)) view.destroy();
});

async function openEditor(path = FILE, doc = SOURCE, editor: Extension = []): Promise<EditorView> {
  const extensions = [editor, await buildLanguageExtensions(connections, { root: ROOT, path })];
  const view = new EditorView({ state: EditorState.create({ doc, extensions }), parent: document.body });
  views.push(view);
  return view;
}

async function initialized(server: FakeLanguageServer): Promise<void> {
  await vi.waitFor(() => {
    expect(server.methods()).toContain("textDocument/didOpen");
  });
}

/** Hovers `pos` (jsdom has no layout, so the view's geometry is stubbed). */
function hover(view: EditorView, pos: number): void {
  view.posAtCoords = () => pos;
  view.coordsAtPos = () => ({ left: 0, right: 100, top: 0, bottom: 20 });
  view.coordsForChar = () => ({ left: 0, right: 100, top: 0, bottom: 20 });
  const line = view.contentDOM.querySelector(".cm-line");
  if (!line) throw new Error("no line rendered");
  line.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientX: 5, clientY: 5 }));
}

describe("languageExtensions", () => {
  it("starts the file's server and completes the initialize handshake before opening the file", async () => {
    await openEditor();
    const server = backend.latest();
    await initialized(server);

    expect(backend.opened).toEqual([{ root: ROOT, languageId: "typescript", path: FILE }]);
    expect(server.methods()).toEqual(["initialize", "initialized", "textDocument/didOpen"]);
    expect(server.received[0]?.params).toMatchObject({ rootUri: "file:///work/app" });
    expect(server.received[2]?.params).toEqual({
      textDocument: { uri: "file:///work/app/src/main.ts", languageId: "typescript", text: SOURCE, version: 0 },
    });
  });

  it("shows the server's hover for the symbol under the pointer", async () => {
    const view = await openEditor();
    const server = backend.latest();
    server.handlers.set("textDocument/hover", () => ({
      contents: { kind: "markdown", value: "const greet: number" },
    }));
    await initialized(server);

    hover(view, 7);

    await vi.waitFor(() => {
      expect(document.querySelector(".cm-lsp-hover-tooltip")?.textContent).toContain("const greet: number");
    });
    const request = server.received.find((m) => m.method === "textDocument/hover");
    expect(request?.params).toEqual({
      textDocument: { uri: "file:///work/app/src/main.ts" },
      position: { line: 0, character: 7 },
    });
  });

  it("renders the diagnostics the server publishes", async () => {
    const view = await openEditor();
    const server = backend.latest();
    await initialized(server);

    server.notify("textDocument/publishDiagnostics", {
      uri: "file:///work/app/src/main.ts",
      diagnostics: [
        {
          range: { start: { line: 0, character: 6 }, end: { line: 0, character: 11 } },
          severity: 1,
          message: "greet is never reassigned",
        },
      ],
    });

    await vi.waitFor(() => {
      expect(view.contentDOM.querySelector(".cm-lintRange-error")?.textContent).toBe("greet");
    });
  });

  it("jumps to the definition with the registry's key (F12)", async () => {
    const view = await openEditor();
    const server = backend.latest();
    server.handlers.set("textDocument/definition", () => ({
      uri: "file:///work/app/src/main.ts",
      range: { start: { line: 0, character: 6 }, end: { line: 0, character: 11 } },
    }));
    await initialized(server);
    view.dispatch({ selection: { anchor: SOURCE.indexOf("greet", 20) } });

    view.contentDOM.dispatchEvent(new KeyboardEvent("keydown", { key: "F12", bubbles: true }));

    await vi.waitFor(() => {
      expect(view.state.selection.main.head).toBe(6);
    });
  });

  it("offers the server's completions while typing", async () => {
    const view = await openEditor();
    const server = backend.latest();
    server.handlers.set("textDocument/completion", () => ({
      isIncomplete: false,
      items: [{ label: "greeting" }],
    }));
    await initialized(server);
    view.focus();

    view.dispatch({
      changes: { from: SOURCE.length, insert: "gre" },
      selection: { anchor: SOURCE.length + 3 },
      userEvent: "input.type",
    });

    await vi.waitFor(() => {
      expect(view.dom.querySelector(".cm-completionLabel")?.textContent).toBe("greeting");
    });
  });

  it("translates the editor's LSP phrases", async () => {
    await i18n.changeLanguage("es");
    const view = await openEditor();

    expect(view.state.phrase("Find definition failed")).toBe("No se encontró la definición");
    expect(view.state.phrase("Reference list")).toBe("Referencias");
  });

  it("returns no extensions for a file with no language, without asking the backend", async () => {
    expect(await buildLanguageExtensions(connections, { root: ROOT, path: "/work/app/notes.txt" })).toEqual([]);
    expect(backend.opened).toEqual([]);
  });

  it("returns no extensions and records the notice when the server is not installed", async () => {
    backend.missing.add("rust-analyzer");

    const extensions = await buildLanguageExtensions(connections, { root: ROOT, path: "/work/app/src/lib.rs" });

    expect(extensions).toEqual([]);
    expect(backend.servers).toEqual([]);
    expect(useLanguageNoticeStore.getState().noticeFor(ROOT, "rust")).toEqual({
      status: "notInstalled",
      languageId: "rust",
      program: "rust-analyzer",
      installCommand: "install rust-analyzer",
    });
  });
});

/** Documentation as a repository's comments could write it: ordinary Markdown among hostile HTML. */
const HOSTILE = [
  "# Greets",
  "",
  "Says **hello**, see [the guide](https://example.com/guide) or [run](javascript:alert(1)).",
  "",
  "- one",
  "",
  "```typescript",
  "const a = 1;",
  "```",
  "",
  '<meta http-equiv="refresh" content="0;url=https://evil.example/">',
  '<div id="root" style="position:fixed;inset:0" class="fixed inset-0"><form action="https://evil.example/"><input name="token"></form></div>',
  '<img src="https://evil.example/x.png" onerror="window.hacked = true">',
  "<script>window.hacked = true</script>",
  '<iframe src="https://evil.example/"></iframe>',
  '<a href="javascript:alert(1)">raw</a>',
].join("\n");

const FORBIDDEN =
  "meta, form, input, img, script, iframe, [style], [id], [name], [onerror], .fixed, a[href]:not([href^='https://'])";

function expectSafeDocumentation(documentation: Element | null): void {
  if (!documentation) throw new Error("no documentation shown");
  expect(documentation.querySelector(FORBIDDEN)).toBeNull();
  expect(documentation.querySelector("h1")?.textContent).toBe("Greets");
  expect(documentation.querySelector("strong")?.textContent).toBe("hello");
  expect(documentation.querySelector("li")?.textContent).toBe("one");
  expect(documentation.querySelector("a[href]")?.getAttribute("href")).toBe("https://example.com/guide");
  expect(documentation.querySelector("pre .tok-keyword")?.textContent).toBe("const");
}

describe("language server documentation", () => {
  async function openHighlighted(): Promise<EditorView> {
    const language = await languageForFence("typescript")?.load();
    if (!language) throw new Error("no TypeScript support");
    const view = await openEditor(FILE, SOURCE, [baseExtensions, language]);
    await initialized(backend.latest());
    return view;
  }

  async function hoverDocumentation(view: EditorView, contents: unknown): Promise<HTMLElement> {
    backend.latest().handlers.set("textDocument/hover", () => ({ contents }));
    hover(view, 7);
    return vi.waitFor(() => {
      const tooltip = view.dom.querySelector<HTMLElement>(".cm-lsp-hover-tooltip");
      if (!tooltip) throw new Error("no hover shown");
      return tooltip;
    });
  }

  beforeEach(() => {
    vi.mocked(openExternal).mockClear();
  });

  it.each([
    ["markup content", { kind: "markdown", value: HOSTILE }],
    ["a marked string", HOSTILE],
    ["a list of marked strings", [{ language: "typescript", value: "const greet: number" }, HOSTILE]],
  ])("shows a hover given as %s without its raw HTML", async (_name, contents) => {
    const view = await openHighlighted();

    expectSafeDocumentation(await hoverDocumentation(view, contents));
  });

  it("escapes a code-only hover, which lsp-client does not pass to the sanitizer", async () => {
    const view = await openHighlighted();
    const value = 'const a = "<img src=x onerror=alert(1)>";';

    for (const language of ["typescript", "unknown"]) {
      const tooltip = await hoverDocumentation(view, [{ language, value }]);
      expect(tooltip.textContent).toBe(value);
      expect(tooltip.querySelector("img")).toBeNull();
      view.dispatch({ changes: { from: 0, insert: " " } });
      await vi.waitFor(() => {
        expect(view.dom.querySelector(".cm-lsp-hover-tooltip")).toBeNull();
      });
    }
  });

  it("shows a completion's documentation without its raw HTML", async () => {
    const view = await openHighlighted();
    backend.latest().handlers.set("textDocument/completion", () => ({
      isIncomplete: false,
      items: [{ label: "greeting", documentation: { kind: "markdown", value: HOSTILE } }],
    }));
    view.focus();
    // Past `greet`, which TypeScript's own completion would offer first.
    view.dispatch({
      changes: { from: SOURCE.length, insert: "greeti" },
      selection: { anchor: SOURCE.length + 6 },
      userEvent: "input.type",
    });

    await vi.waitFor(() => {
      expectSafeDocumentation(view.dom.querySelector(".cm-lsp-completion-documentation"));
    });
  });

  it("sanitizes whatever else renders through the client's docToHTML (signature help)", async () => {
    const view = await openHighlighted();
    const element = document.createElement("div");

    element.innerHTML = LSPPlugin.get(view)?.docToHTML({ kind: "markdown", value: HOSTILE }) ?? "";

    expectSafeDocumentation(element);
  });

  /** Above the limits: each took `marked` seconds, or its whole stack, at a larger size. */
  const COSTLY: [string, string][] = [
    ["nested quotes", `${">".repeat(2_000)}x <img src=x>`],
    ["nested emphasis", `${"*a **b ".repeat(5_700)}<img src=x>`],
  ];

  /** Compared as a boolean: a failure would print both texts. */
  const expectAsWritten = (element: Element | null, value: string) => {
    expect(element?.textContent === value).toBe(true);
  };

  it.each(COSTLY)("shows a hover with %s as it was written, without parsing it", async (_name, value) => {
    const view = await openHighlighted();

    for (const contents of [{ kind: "markdown", value }, value, [value]]) {
      const tooltip = await hoverDocumentation(view, contents);
      expectAsWritten(tooltip, value);
      expect(tooltip.childElementCount).toBe(0);
      view.dispatch({ changes: { from: 0, insert: " " } });
      await vi.waitFor(() => {
        expect(view.dom.querySelector(".cm-lsp-hover-tooltip")).toBeNull();
      });
    }
  });

  it.each(COSTLY)("shows a completion's documentation with %s as it was written", async (_name, value) => {
    const view = await openHighlighted();
    backend.latest().handlers.set("textDocument/completion", () => ({
      isIncomplete: false,
      items: [{ label: "greeting", documentation: { kind: "markdown", value } }],
    }));
    view.focus();
    view.dispatch({
      changes: { from: SOURCE.length, insert: "greeti" },
      selection: { anchor: SOURCE.length + 6 },
      userEvent: "input.type",
    });

    await vi.waitFor(() => {
      expectAsWritten(view.dom.querySelector(".cm-lsp-completion-documentation"), value);
    });
  });

  it.each(COSTLY)("shows a signature's documentation with %s as it was written", async (_name, value) => {
    const view = await openEditor(FILE, SOURCE, signatureHelp());
    await initialized(backend.latest());
    backend.latest().handlers.set("textDocument/signatureHelp", () => ({
      signatures: [{ label: "greet(name)", documentation: { kind: "markdown", value } }],
    }));

    showSignatureHelp(view);

    await vi.waitFor(() => {
      expectAsWritten(view.dom.querySelector(".cm-lsp-signature-documentation"), value);
    });
  });

  it("shows documentation as it was written when the parser fails, and says so without quoting it", async () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const view = await openHighlighted();
    const plugin = LSPPlugin.get(view);
    const value = "**bold** <img src=x>\n\n```typescript\nconst a = 1;\n```";
    vi.spyOn(view.state, "facet").mockImplementationOnce(() => {
      throw new RangeError(`too deep: ${value}`);
    });
    const element = document.createElement("div");

    element.innerHTML = plugin?.docToHTML({ kind: "markdown", value }) ?? "";

    expect(element.textContent).toBe(value.replaceAll("\n", ""));
    expect(element.querySelector("strong, pre, img")).toBeNull();
    expect(warn.mock.calls).toEqual([["cannot render a language server's documentation", "RangeError"]]);
  });

  it("renders long documentation, with its code not highlighted", async () => {
    const view = await openHighlighted();
    const value = `# Guide\n\n\`\`\`typescript\nconst a = 1;\n\`\`\`\n\n${"Some words.\n\n".repeat(400)}`;

    const tooltip = await hoverDocumentation(view, { kind: "markdown", value });

    expect(tooltip.querySelector("h1")?.textContent).toBe("Guide");
    expect(tooltip.querySelector("pre")?.textContent).toContain("const a = 1;");
    expect(tooltip.querySelector("pre span")).toBeNull();
  });

  it.each([
    ["click", 0],
    ["click", 1],
    ["auxclick", 1],
  ])("opens a link in the browser on %s with button %i, never in the window", async (type, button) => {
    const view = await openHighlighted();
    const tooltip = await hoverDocumentation(view, { kind: "markdown", value: "[**guide**](https://example.com/guide)" });
    const event = new MouseEvent(type, { button, bubbles: true, cancelable: true });

    tooltip.querySelector("a strong")?.dispatchEvent(event);

    expect(event.defaultPrevented).toBe(true);
    expect(openExternal).toHaveBeenCalledExactlyOnceWith("https://example.com/guide");
  });

  it("keeps the keyboard in the editor when a link is pressed, and leaves the right button alone", async () => {
    const view = await openHighlighted();
    const tooltip = await hoverDocumentation(view, { kind: "markdown", value: "[guide](https://example.com/guide)" });
    const link = tooltip.querySelector("a");
    const press = new MouseEvent("mousedown", { bubbles: true, cancelable: true });

    link?.dispatchEvent(press);
    link?.dispatchEvent(new MouseEvent("auxclick", { button: 2, bubbles: true, cancelable: true }));

    expect(press.defaultPrevented).toBe(true);
    expect(openExternal).not.toHaveBeenCalled();
  });
});
