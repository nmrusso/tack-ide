import { beforeEach, describe, expect, it, vi } from "vitest";
import type { LanguageServerOutput } from "@/bindings";
import { isLanguageCommandError, tauriLanguageBackend } from "./languageApi";
import { LanguageServerTransport } from "./lsp/languageServerTransport";

const mocks = vi.hoisted(() => ({
  openLanguageDocument: vi.fn(),
  connectLanguageServer: vi.fn(),
  closeLanguageDocument: vi.fn(),
  sendToLanguageServer: vi.fn(),
  acknowledgeOutput: vi.fn(),
}));

vi.mock("@/bindings", () => ({
  commands: mocks,
  OUTPUT_TAKE_EVERY_BYTES: 1000,
  OUTPUT_TAKE_EVERY_MESSAGES: 4,
}));

vi.mock("@tauri-apps/api/core", () => ({
  Channel: class<T> {
    readonly id = 9;
    constructor(readonly onmessage: (value: T) => void) {}
  },
}));

beforeEach(() => {
  for (const mock of Object.values(mocks)) mock.mockReset();
});

describe("tauriLanguageBackend", () => {
  it("opens and closes a document with the same path", async () => {
    mocks.openLanguageDocument.mockResolvedValue({ status: "unsupported", languageId: "rust" });
    mocks.closeLanguageDocument.mockResolvedValue(null);
    const document = { root: "/w", languageId: "rust", path: "/w/src/lib.rs" };

    expect(await tauriLanguageBackend.openDocument(document)).toEqual({ status: "unsupported", languageId: "rust" });
    await tauriLanguageBackend.closeDocument("srv-1", document.path);

    expect(mocks.openLanguageDocument).toHaveBeenCalledWith(document);
    expect(mocks.closeLanguageDocument).toHaveBeenCalledWith({ serverId: "srv-1", path: "/w/src/lib.rs" });
  });

  it("connects to a server with a channel that forwards its output", async () => {
    mocks.connectLanguageServer.mockResolvedValue(null);
    const outputs: LanguageServerOutput[] = [];

    await tauriLanguageBackend.connect("srv-1", (output) => outputs.push(output));

    const [command, channel] = mocks.connectLanguageServer.mock.calls[0] as [
      unknown,
      { onmessage: (o: LanguageServerOutput) => void },
    ];
    expect(command).toEqual({ serverId: "srv-1" });
    channel.onmessage({ kind: "message", message: "{}" });
    expect(outputs).toEqual([{ kind: "message", message: "{}" }]);
  });

  it("tells the backend what it read, so a server that answers a lot goes on", async () => {
    mocks.connectLanguageServer.mockResolvedValue(null);
    mocks.acknowledgeOutput.mockResolvedValue(undefined);
    await tauriLanguageBackend.connect("srv-1", () => undefined);
    const [, channel] = mocks.connectLanguageServer.mock.calls[0] as [
      unknown,
      { onmessage: (o: LanguageServerOutput) => void },
    ];

    channel.onmessage({ kind: "message", message: "{}" });
    expect(mocks.acknowledgeOutput).not.toHaveBeenCalled();
    channel.onmessage({ kind: "message", message: "x".repeat(1000) });

    expect(mocks.acknowledgeOutput).toHaveBeenCalledWith({ channelId: 9, taken: 2 });
  });

  it("sends a message body to the server", async () => {
    mocks.sendToLanguageServer.mockResolvedValue(null);

    await tauriLanguageBackend.send("srv-1", '{"jsonrpc":"2.0"}');

    expect(mocks.sendToLanguageServer).toHaveBeenCalledWith({ serverId: "srv-1", message: '{"jsonrpc":"2.0"}' });
  });

  it("recognizes the backend's typed errors", () => {
    expect(isLanguageCommandError({ kind: "notRunning", message: "gone" })).toBe(true);
    expect(isLanguageCommandError({ kind: "other", message: "x" })).toBe(false);
    expect(isLanguageCommandError(new Error("x"))).toBe(false);
  });
});

describe("LanguageServerTransport", () => {
  it("passes sends to its owner and server messages to subscribers in order", () => {
    const sent: string[] = [];
    const transport = new LanguageServerTransport((m) => sent.push(m));
    const received: string[] = [];
    const handler = (m: string) => received.push(m);

    transport.subscribe(handler);
    transport.send("a");
    transport.deliver("1");
    transport.deliver("2");
    transport.unsubscribe(handler);
    transport.deliver("3");

    expect(sent).toEqual(["a"]);
    expect(received).toEqual(["1", "2"]);
  });
});
