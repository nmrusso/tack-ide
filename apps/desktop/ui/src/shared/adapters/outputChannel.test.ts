import { beforeEach, describe, expect, it, vi } from "vitest";
import { byteOutputChannel, outputChannel } from "./outputChannel";

const mocks = vi.hoisted(() => ({ acknowledgeOutput: vi.fn() }));

vi.mock("@/bindings", () => ({
  commands: mocks,
  OUTPUT_TAKE_EVERY_BYTES: 1000,
  OUTPUT_TAKE_EVERY_MESSAGES: 4,
}));

vi.mock("@tauri-apps/api/core", () => ({
  Channel: class<T> {
    readonly id = 77;
    constructor(readonly onmessage: (value: T) => void) {}
  },
}));

const told = () => mocks.acknowledgeOutput.mock.calls.map(([command]) => command as unknown);
const chunk = (size: number) => new Uint8Array(size).buffer;

beforeEach(() => {
  mocks.acknowledgeOutput.mockReset().mockResolvedValue(undefined);
});

describe("an output channel", () => {
  it("gives a terminal's raw body as bytes", () => {
    const got: Uint8Array[] = [];
    const channel = byteOutputChannel((bytes) => got.push(bytes));

    channel.onmessage(new TextEncoder().encode("héllo").buffer);

    expect(got.map((bytes) => new TextDecoder().decode(bytes))).toEqual(["héllo"]);
  });

  it("tells the backend nothing until a batch of messages is taken, then how many in all", () => {
    const channel = byteOutputChannel((_bytes, taken) => {
      taken();
    });

    for (let n = 0; n < 3; n += 1) channel.onmessage(chunk(1));
    expect(told()).toEqual([]);
    for (let n = 0; n < 6; n += 1) channel.onmessage(chunk(1));

    expect(told()).toEqual([
      { channelId: 77, taken: 4 },
      { channelId: 77, taken: 8 },
    ]);
  });

  it("tells it sooner when the messages are large", () => {
    const channel = byteOutputChannel((_bytes, taken) => {
      taken();
    });

    channel.onmessage(chunk(600));
    expect(told()).toEqual([]);
    channel.onmessage(chunk(400));

    expect(told()).toEqual([{ channelId: 77, taken: 2 }]);
  });

  it("acknowledges only what was taken, each message once", () => {
    const waiting: (() => void)[] = [];
    const channel = byteOutputChannel((_bytes, taken) => waiting.push(taken));
    for (let n = 0; n < 4; n += 1) channel.onmessage(chunk(5000));
    expect(told()).toEqual([]);

    waiting[0]?.();
    waiting[0]?.();

    expect(told()).toEqual([{ channelId: 77, taken: 1 }]);
  });

  it("goes on after a listener that throws, its message taken", () => {
    vi.spyOn(console, "error").mockImplementation(() => undefined);
    const channel = outputChannel<string>(
      (message) => message.length,
      () => {
        throw new Error("broken");
      },
    );

    expect(() => {
      channel.onmessage("x".repeat(1000));
    }).not.toThrow();

    expect(told()).toEqual([{ channelId: 77, taken: 1 }]);
  });

  it("makes up for a call that failed with the next one", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    mocks.acknowledgeOutput.mockRejectedValueOnce(new Error("busy"));
    const channel = byteOutputChannel((_bytes, taken) => {
      taken();
    });

    channel.onmessage(chunk(1000));
    await Promise.resolve();
    channel.onmessage(chunk(1000));

    expect(told().at(-1)).toEqual({ channelId: 77, taken: 2 });
  });
});
