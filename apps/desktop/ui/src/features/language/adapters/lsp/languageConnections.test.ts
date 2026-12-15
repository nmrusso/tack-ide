import { findReferences, serverDiagnostics, type LSPClient } from "@codemirror/lsp-client";
import { Compartment, EditorState, StateEffect, type Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import type { LanguageDocument } from "../../domain/types";
import { FakeLanguageBackend, FakeLanguageNotices, type FakeLanguageServer } from "./languageBackend.fake";
import { LanguageConnections } from "./languageConnections";
import { stubTextLayout } from "@/shared/testing/jsdomTextLayout";

const ROOT = "/work/app";
const MAIN: LanguageDocument = { root: ROOT, languageId: "typescript", path: "/work/app/src/main.ts" };
const APP: LanguageDocument = { root: ROOT, languageId: "typescriptreact", path: "/work/app/src/App.tsx" };

let backend: FakeLanguageBackend;
let notices: FakeLanguageNotices;
let connections: LanguageConnections;
const views: EditorView[] = [];

beforeAll(() => {
  stubTextLayout();
});

beforeEach(() => {
  backend = new FakeLanguageBackend();
  notices = new FakeLanguageNotices();
  connections = new LanguageConnections(backend, notices, { clientExtensions: [serverDiagnostics()] });
});

afterEach(() => {
  vi.useRealTimers();
  for (const view of views.splice(0)) view.destroy();
});

async function open(file: LanguageDocument, doc = "let a = 1;\n"): Promise<EditorView> {
  const plugin: Extension | null = await connections.pluginFor(file);
  if (!plugin) throw new Error("no plugin");
  const view = new EditorView({ state: EditorState.create({ doc, extensions: plugin }), parent: document.body });
  views.push(view);
  return view;
}

async function didOpen(server: FakeLanguageServer, count = 1): Promise<void> {
  await vi.waitFor(() => {
    expect(server.methods().filter((m) => m === "textDocument/didOpen")).toHaveLength(count);
  });
}

function clientOf(view: EditorView): LSPClient {
  const client = connections.clientFor(view);
  if (!client) throw new Error("view has no client");
  return client;
}

describe("LanguageConnections", () => {
  it("shares one client and one handshake for the languages of the same server", async () => {
    const main = await open(MAIN);
    const app = await open(APP);
    const server = backend.latest();
    await didOpen(server, 2);

    expect(backend.servers).toHaveLength(1);
    expect(clientOf(main)).toBe(clientOf(app));
    expect(server.methods().filter((m) => m === "initialize")).toHaveLength(1);
    expect(backend.opened).toEqual([MAIN, APP]);
  });

  it("gives each root its own server and client", async () => {
    const main = await open(MAIN);
    const other = await open({ ...MAIN, root: "/work/wt", path: "/work/wt/src/main.ts" });

    expect(backend.servers.map((s) => s.root)).toEqual([ROOT, "/work/wt"]);
    expect(clientOf(main)).not.toBe(clientOf(other));
  });

  it("connects once per server: a second document reuses the client and its channel", async () => {
    const main = await open(MAIN);
    await open(APP);
    const server = backend.latest();
    server.handlers.set("textDocument/hover", () => ({ contents: "a: number" }));
    await didOpen(server, 2);

    const result = await clientOf(main).request("textDocument/hover", {
      textDocument: { uri: "file:///work/app/src/main.ts" },
      position: { line: 0, character: 4 },
    });

    expect(result).toEqual({ contents: "a: number" });
    expect(backend.connects).toEqual([server.id]);
  });

  it("gives a file that is open the same plugin when asked again", async () => {
    const view = await open(MAIN);
    const server = backend.latest();
    await didOpen(server);

    const again = await connections.pluginFor(MAIN);
    view.dispatch({ effects: StateEffect.reconfigure.of(again ?? []) });

    expect(server.methods()).toEqual(["initialize", "initialized", "textDocument/didOpen"]);
    expect(backend.closed).toEqual([]);
    expect(await connections.pluginFor(APP)).not.toBe(again);
  });

  it("reports an untrusted folder, and connects the file once the folder is trusted", async () => {
    backend.trust(ROOT, false);

    expect(await connections.pluginFor(MAIN)).toBeNull();
    expect(notices.noticeFor(ROOT, "typescript")).toEqual({
      status: "untrusted",
      languageId: "typescript",
      program: "typescript-language-server",
    });
    expect(backend.servers).toEqual([]);

    backend.trust(ROOT, true);
    await open(MAIN);

    await didOpen(backend.latest());
    expect(notices.noticeFor(ROOT, "typescript")).toBeNull();
  });

  it("takes what the server showed away with the trust, and connects again when it returns", async () => {
    // As in the app's editor: only the language extensions come and go, not what they added.
    const language = new Compartment();
    const plugin = (await connections.pluginFor(MAIN)) ?? [];
    const view = new EditorView({
      state: EditorState.create({ doc: "let a = 1;\n", extensions: language.of(plugin) }),
      parent: document.body,
    });
    views.push(view);
    const first = backend.latest();
    await didOpen(first);
    const uri = "file:///work/app/src/main.ts";
    const range = { start: { line: 0, character: 4 }, end: { line: 0, character: 5 } };
    first.notify("textDocument/publishDiagnostics", { uri, diagnostics: [{ range, message: "unused" }] });
    first.handlers.set("textDocument/references", () => [{ uri, range }]);
    findReferences(view);
    await vi.waitFor(() => {
      expect(view.dom.querySelector(".cm-lsp-reference-panel")).not.toBeNull();
    });
    expect(view.contentDOM.querySelector(".cm-lintRange")).not.toBeNull();

    backend.trust(ROOT, false);
    expect(await connections.pluginFor(MAIN)).toBeNull();
    view.dispatch({ effects: language.reconfigure([]) });

    expect(view.contentDOM.querySelector(".cm-lintRange")).toBeNull();
    expect(view.dom.querySelector(".cm-lsp-reference-panel")).toBeNull();
    expect(connections.clientFor(view)).toBeNull();

    backend.trust(ROOT, true);
    view.dispatch({ effects: language.reconfigure((await connections.pluginFor(MAIN)) ?? []) });

    const second = backend.latest();
    expect(second).not.toBe(first);
    await didOpen(second);
  });

  it("after a webview reload, opening the editors again reattaches to the running server", async () => {
    await open(MAIN);
    const server = backend.latest();
    await didOpen(server);

    connections = new LanguageConnections(backend, notices); // the reloaded webview starts from scratch
    await open(MAIN);

    expect(backend.servers).toHaveLength(1);
    expect(backend.connects).toEqual([server.id, server.id]);
    await didOpen(server, 2);
  });

  it("ensures the server again on the next use after it exited, then replays the request", async () => {
    const view = await open(MAIN);
    const first = backend.latest();
    await didOpen(first);

    backend.handlers.set("textDocument/hover", () => ({ contents: "fresh" }));
    first.exit();
    const hover = clientOf(view).request("textDocument/hover", {
      textDocument: { uri: "file:///work/app/src/main.ts" },
      position: { line: 0, character: 4 },
    });

    expect(await hover).toEqual({ contents: "fresh" });
    const second = backend.latest();
    expect(second.id).not.toBe(first.id);
    expect(second.methods()).toEqual([
      "initialize",
      "initialized",
      "textDocument/didOpen",
      "textDocument/hover",
    ]);
    expect(backend.opened).toEqual([MAIN, MAIN]);
  });

  it("re-registers every open document after a reconnect", async () => {
    const main = await open(MAIN);
    await open(APP);
    const first = backend.latest();
    await didOpen(first, 2);

    first.exit();
    clientOf(main).notification("workspace/didChangeConfiguration", { settings: {} });

    await vi.waitFor(() => {
      expect(backend.servers).toHaveLength(2);
    });
    const second = backend.latest();
    await didOpen(second, 2);
    await vi.waitFor(() => {
      expect(backend.opened).toEqual([MAIN, APP, MAIN, APP]);
    });
    // Messages meant for the dead server are not replayed: the new one gets a fresh didOpen instead.
    expect(second.methods()).not.toContain("workspace/didChangeConfiguration");
  });

  it("does not start anything after an exit until the editor uses the server", async () => {
    await open(MAIN);
    const first = backend.latest();
    await didOpen(first);

    vi.useFakeTimers();
    first.exit();
    // Every timer the exit could have scheduled runs, and every promise it chained settles.
    await vi.runAllTimersAsync();

    expect(backend.servers).toHaveLength(1);
  });

  it("closing the last editor of a server that exited does not start it again", async () => {
    const view = await open(MAIN);
    const first = backend.latest();
    await didOpen(first);

    vi.useFakeTimers();
    first.exit();
    view.destroy();
    await vi.runAllTimersAsync();

    expect(backend.servers).toHaveLength(1);
    expect(backend.opened).toEqual([MAIN]);
  });

  it("tells the backend when an editor closes its document", async () => {
    const view = await open(MAIN);
    const server = backend.latest();
    await didOpen(server);

    view.destroy();

    await vi.waitFor(() => {
      expect(server.methods()).toContain("textDocument/didClose");
    });
    expect(backend.closed).toEqual([{ serverId: server.id, path: MAIN.path }]);
  });

  it("forgets a server that exits with no document open: the next file starts a new client", async () => {
    const view = await open(MAIN);
    const first = backend.latest();
    await didOpen(first);
    const firstClient = clientOf(view);
    view.destroy();
    first.exit();

    const again = await open(MAIN);

    expect(clientOf(again)).not.toBe(firstClient);
    await didOpen(backend.latest());
  });

  it("records the missing server and clears the notice once it is installed", async () => {
    backend.missing.add("typescript-language-server");
    expect(await connections.pluginFor(MAIN)).toBeNull();
    expect(notices.noticeFor(ROOT, "typescript")?.status).toBe("notInstalled");

    backend.missing.clear();
    await open(MAIN);

    expect(notices.noticeFor(ROOT, "typescript")).toBeNull();
  });

  it("records an unsupported language without starting anything", async () => {
    expect(await connections.pluginFor({ root: ROOT, languageId: "markdown", path: "/work/app/README.md" })).toBeNull();

    expect(notices.noticeFor(ROOT, "markdown")).toEqual({
      status: "unsupported",
      languageId: "markdown",
    });
  });

  it("reports no plugin when the backend rejects", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.spyOn(backend, "openDocument").mockRejectedValue({ kind: "invalidInput", message: "relative root" });

    expect(await connections.pluginFor({ ...MAIN, root: "relative" })).toBeNull();
  });
});
