import { Channel } from "@tauri-apps/api/core";
import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it, vi } from "vitest";
import { commands, events, type SessionView_Serialize } from "../../src/bindings";
import { installBackend, sendToChannel } from "./ipc";

const view = (sessionId: string, name: string): SessionView_Serialize =>
  ({ sessionId, name }) as unknown as SessionView_Serialize;

describe("demo backend (Tauri IPC mock)", () => {
  afterEach(() => {
    clearMocks();
  });

  it("routes a bindings call to the handler named after the command, with its arguments in order", async () => {
    const renameSession = vi.fn((command: { sessionId: string; name: string }) => view(command.sessionId, command.name));
    installBackend({ renameSession }, () => undefined);

    const result = await commands.renameSession({ sessionId: "s-1", name: "checkout" });

    expect(renameSession).toHaveBeenCalledWith({ sessionId: "s-1", name: "checkout" });
    expect(result).toEqual(view("s-1", "checkout"));
  });

  it("reports a command it has no fake for and answers it with nothing", async () => {
    const onUnknown = vi.fn();
    installBackend({}, onUnknown);

    await commands.getSettings();

    expect(onUnknown).toHaveBeenCalledWith("get_settings");
  });

  it("delivers channel messages in order to the app's channel", () => {
    installBackend({}, () => undefined);
    const received: string[] = [];
    const channel = new Channel<string>((message) => received.push(message));

    sendToChannel(channel, "first");
    sendToChannel(channel, "second");

    expect(received).toEqual(["first", "second"]);
  });

  it("delivers events the demo emits to the app's listeners", async () => {
    installBackend({}, () => undefined);
    const heard: unknown[] = [];
    const unlisten = await events.previewPicked.listen((event) => {
      heard.push(event.payload);
    });

    const payload = { sessionId: "s-1" } as unknown as Parameters<typeof events.previewPicked.emit>[0];
    await events.previewPicked.emit(payload);

    expect(heard).toEqual([payload]);
    unlisten();
  });
});
