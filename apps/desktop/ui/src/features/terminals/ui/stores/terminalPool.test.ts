import { beforeEach, describe, expect, it, vi } from "vitest";
import { attachShortcutDispatcher, registerShortcutHandler, resetShortcutHandlers } from "@/shared/shortcuts";
import * as api from "@/features/terminals/adapters/terminalsApi";
import {
  attachTerminal,
  connectTerminal,
  detachTerminal,
  disposeTerminal,
  fitTerminal,
  focusTerminal,
  focusedTerminalKey,
  markTerminalStart,
  PENDING_OUTPUT_LIMIT,
  prepareTerminal,
  previousTerminalItem,
  printTerminalNotice,
  receivesOutput,
  resetTerminalPool,
  restartTerminal,
  setTerminalAppearance,
  selectAllInTerminal,
  setTerminalInput,
  terminalLines,
  terminalSelection,
} from "./terminalPool";
import { DEFAULT_APPEARANCE } from "../../domain/terminalAppearance";
import { fakeXtermSetup, fakeXterms, type FakeXterm } from "../../adapters/xtermFactory.fake";
import { flushPromises } from "@/shared/testing/settle";

vi.mock("@/features/terminals/adapters/terminalsApi");
vi.mock("../../adapters/xtermFactory", async () => {
  const fake = await import("../../adapters/xtermFactory.fake");
  return { createXterm: fake.createFakeXterm };
});

const bytes = (text: string) => new TextEncoder().encode(text);

function xterm(index: number): FakeXterm {
  const found = fakeXterms[index];
  if (!found) throw new Error(`no xterm #${index}`);
  return found;
}

/** A terminal for `key`, shown in a host, whose PTY is `terminalId` and running. */
function runningTerminal(key: string, terminalId: string | null): FakeXterm {
  const pending = prepareTerminal();
  pending.adopt(key, terminalId);
  attachTerminal(key, document.createElement("div"));
  fitTerminal(key);
  setTerminalInput(key, "send");
  const found = fakeXterms.at(-1);
  if (!found) throw new Error("no xterm");
  return found;
}

beforeEach(() => {
  resetTerminalPool();
  resetShortcutHandlers();
  fakeXterms.length = 0;
  fakeXtermSetup.nextSize = null;
  vi.mocked(api.writeTerminal).mockResolvedValue(undefined);
  vi.mocked(api.resizeTerminal).mockResolvedValue(undefined);
});

describe("terminal pool", () => {
  it("applies a new appearance to every terminal, live, and refits only the shown ones", async () => {
    const shown = runningTerminal("s-1", "t-1");
    const host = document.createElement("div");
    attachTerminal("s-2", host);
    detachTerminal("s-2", host);
    const parked = xterm(1);
    shown.nextSize = { cols: 100, rows: 30 };
    shown.fit.mockClear();
    parked.fit.mockClear();
    vi.mocked(api.resizeTerminal).mockClear();

    const bigger = { ...DEFAULT_APPEARANCE, fontSize: 18 };
    setTerminalAppearance(bigger);

    expect(shown.setAppearance).toHaveBeenCalledWith(bigger);
    expect(parked.setAppearance).toHaveBeenCalledWith(bigger);
    expect(shown.fit).toHaveBeenCalledTimes(1);
    expect(parked.fit).not.toHaveBeenCalled();
    await flushPromises();
    expect(api.resizeTerminal).toHaveBeenCalledWith("t-1", 100, 30);
  });

  it("creates terminals with the latest appearance", () => {
    const appearance = { ...DEFAULT_APPEARANCE, fontFamily: "Iosevka Term" };
    setTerminalAppearance(appearance);

    attachTerminal("s-1", document.createElement("div"));

    expect(xterm(0).appearance).toBe(appearance);
  });

  it("keeps output that arrives before the session is known and shows it once adopted", () => {
    const pending = prepareTerminal();
    pending.write(bytes("hello "));

    expect(fakeXterms).toHaveLength(0);
    pending.adopt("s-1", "t-1");
    pending.write(bytes("world"));

    expect(fakeXterms).toHaveLength(1);
    expect(xterm(0).written()).toBe("hello world");
  });

  it("starts new terminals at the grid of the last one shown (80×24 before any)", () => {
    expect(prepareTerminal()).toMatchObject({ cols: 80, rows: 24 });

    fakeXtermSetup.nextSize = { cols: 132, rows: 40 };
    runningTerminal("s-1", "t-1");

    expect(prepareTerminal()).toMatchObject({ cols: 132, rows: 40 });
  });

  it("reuses the xterm a view already attached when the session is adopted afterwards", () => {
    const host = document.createElement("div");
    attachTerminal("s-1", host);
    const pending = prepareTerminal();
    pending.write(bytes("early"));

    pending.adopt("s-1", "t-1");

    expect(fakeXterms).toHaveLength(1);
    expect(xterm(0).written()).toBe("early");
    expect(host).toContainElement(xterm(0).parent);
  });

  it("drops the output of a start that failed", () => {
    const pending = prepareTerminal();
    pending.write(bytes("x"));
    pending.discard();
    pending.write(bytes("y"));

    expect(fakeXterms).toHaveLength(0);
  });

  it("keeps the instance (and its element) across detach and re-attach: one open, no dispose", () => {
    const first = document.createElement("div");
    const second = document.createElement("div");
    attachTerminal("s-1", first);
    attachTerminal("s-1", second);

    expect(fakeXterms).toHaveLength(1);
    expect(second).toContainElement(xterm(0).parent);
    expect(xterm(0).dispose).not.toHaveBeenCalled();
  });

  it("moves the same element between hosts (re-parenting), never a new xterm", () => {
    const left = document.createElement("div");
    const right = document.createElement("div");
    attachTerminal("s-1", left);
    const element = xterm(0).parent;

    attachTerminal("s-1", right);
    detachTerminal("s-1", left); // the old host lets go after the new one took it: a no-op

    expect(right.firstElementChild).toBe(element);
    expect(left).toBeEmptyDOMElement();
    expect(xterm(0).open).toHaveBeenCalledTimes(1);
  });

  it("parks a terminal no view shows, hidden and still alive, and gives its WebGL context back", () => {
    const host = document.createElement("div");
    document.body.appendChild(host);
    attachTerminal("s-1", host);
    expect(xterm(0).webgl).toBe(true);

    detachTerminal("s-1", host);

    const parked = document.querySelector("[data-terminal-parking]");
    expect(parked).not.toBeNull();
    expect(parked).toHaveAttribute("hidden");
    expect(parked).toContainElement(xterm(0).parent);
    expect(xterm(0).webgl).toBe(false);
    expect(xterm(0).dispose).not.toHaveBeenCalled();

    attachTerminal("s-1", host);
    expect(host).toContainElement(xterm(0).parent);
    expect(xterm(0).webgl).toBe(true);
    host.remove();
  });

  it("sends typed input to its PTY", () => {
    const term = runningTerminal("s-1", "t-1");

    term.type("ls\r");

    expect(api.writeTerminal).toHaveBeenCalledWith("t-1", "ls\r");
  });

  it("keeps what is typed while starting and sends it once running", async () => {
    const pending = prepareTerminal();
    pending.adopt("s-1", "t-1");
    attachTerminal("s-1", document.createElement("div"));
    setTerminalInput("s-1", "buffer");

    xterm(0).type("e");
    xterm(0).type("cho\r");
    expect(api.writeTerminal).not.toHaveBeenCalled();

    setTerminalInput("s-1", "send");
    await flushPromises();

    expect(vi.mocked(api.writeTerminal).mock.calls).toEqual([["t-1", "echo\r"]]);
  });

  it("sends input in order, one write at a time, batching what is typed meanwhile", async () => {
    const term = runningTerminal("s-1", "t-1");
    const pending: { resolve: () => void; reject: (error: unknown) => void }[] = [];
    vi.mocked(api.writeTerminal).mockImplementation(
      () =>
        new Promise<void>((resolve, reject) => {
          pending.push({ resolve, reject });
        }),
    );
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const calls = () => vi.mocked(api.writeTerminal).mock.calls.map(([, data]) => data);

    term.type("a");
    term.type("b");
    term.type("c");
    expect(calls()).toEqual(["a"]);

    pending[0]?.reject({ kind: "pty", message: "busy" });
    await flushPromises();
    expect(calls()).toEqual(["a", "bc"]);

    term.type("d");
    pending[1]?.resolve();
    await flushPromises();
    expect(calls()).toEqual(["a", "bc", "d"]);
  });

  it("drops input once the process ended", () => {
    const term = runningTerminal("s-1", "t-1");
    setTerminalInput("s-1", "drop");

    term.type("ignored");

    expect(api.writeTerminal).not.toHaveBeenCalled();
  });

  it("cannot send input without a terminal id: drops it and warns once", () => {
    const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const term = runningTerminal("s-1", null);

    term.type("a");
    term.type("b");

    expect(api.writeTerminal).not.toHaveBeenCalled();
    expect(warn).toHaveBeenCalledTimes(1);
  });

  it("tells the PTY its size only when cols/rows change, and again after a failed resize", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const term = runningTerminal("s-1", "t-1");
    vi.mocked(api.resizeTerminal).mockClear();

    fitTerminal("s-1");
    expect(api.resizeTerminal).not.toHaveBeenCalled();

    vi.mocked(api.resizeTerminal).mockRejectedValueOnce({ kind: "pty", message: "nope" });
    term.nextSize = { cols: 120, rows: 40 };
    fitTerminal("s-1");
    await flushPromises();
    fitTerminal("s-1");
    fitTerminal("s-1");

    expect(vi.mocked(api.resizeTerminal).mock.calls).toEqual([
      ["t-1", 120, 40],
      ["t-1", 120, 40],
    ]);
  });

  it("does not resize a PTY that is not running", () => {
    const term = runningTerminal("s-1", "t-1");
    vi.mocked(api.resizeTerminal).mockClear();
    setTerminalInput("s-1", "drop");

    term.nextSize = { cols: 100, rows: 30 };
    fitTerminal("s-1");

    expect(api.resizeTerminal).not.toHaveBeenCalled();
  });

  it("connects to a PTY started elsewhere and tells it the grid on the next fit", async () => {
    connectTerminal("s-1", "t-9");
    attachTerminal("s-1", document.createElement("div"));
    setTerminalInput("s-1", "send");
    xterm(0).type("x");
    await flushPromises();

    expect(api.writeTerminal).toHaveBeenCalledWith("t-9", "x");
    expect(api.resizeTerminal).toHaveBeenCalledWith("t-9", 80, 24);
  });

  it("restarts in the same xterm: old output is ignored, new output and input go to the new PTY", async () => {
    const pending = prepareTerminal();
    pending.adopt("s-1", "t-1");
    attachTerminal("s-1", document.createElement("div"));
    setTerminalInput("s-1", "drop");

    const restart = restartTerminal("s-1");
    restart.write(bytes("new"));
    pending.write(bytes("stale"));
    restart.connect("t-2");
    setTerminalInput("s-1", "send");
    xterm(0).type("x");
    await flushPromises();

    expect(fakeXterms).toHaveLength(1);
    expect(xterm(0).written()).toBe("new");
    expect(api.writeTerminal).toHaveBeenCalledWith("t-2", "x");
  });

  it("ignores the connection of a restart superseded by another one", async () => {
    runningTerminal("s-1", "t-1");
    const first = restartTerminal("s-1");
    const second = restartTerminal("s-1");

    second.connect("t-3");
    first.connect("t-2");
    setTerminalInput("s-1", "send");
    xterm(0).type("x");
    await flushPromises();

    expect(api.writeTerminal).toHaveBeenCalledWith("t-3", "x");
  });

  it("prints notices dimmed on their own line", () => {
    const term = runningTerminal("s-1", "t-1");

    printTerminalNotice("s-1", "Process exited (code 3)");

    expect(term.written()).toContain("\r\n\x1b[2mProcess exited (code 3)\x1b[0m\r\n");
  });

  it("disposes the instance on close and forgets it", () => {
    const host = document.createElement("div");
    const pending = prepareTerminal();
    pending.adopt("s-1", "t-1");
    attachTerminal("s-1", host);

    disposeTerminal("s-1");
    pending.write(bytes("late"));
    focusTerminal("s-1");

    expect(xterm(0).dispose).toHaveBeenCalledTimes(1);
    expect(host).toBeEmptyDOMElement();
    expect(xterm(0).written()).toBe("");
    expect(xterm(0).focus).not.toHaveBeenCalled();
  });

  it("lets global shortcuts reach the app and keeps plain Ctrl+<key> and Esc in the terminal", () => {
    const newSession = vi.fn();
    registerShortcutHandler("session.new", newSession);
    const term = runningTerminal("s-1", "t-1");
    const key = (k: string, mods: KeyboardEventInit = {}) =>
      term.keyHandler?.(new KeyboardEvent("keydown", { key: k, ...mods }));

    expect(key("T", { ctrlKey: true, shiftKey: true })).toBe(false);
    expect(newSession).toHaveBeenCalledTimes(1);
    expect(key("2", { altKey: true })).toBe(false);
    expect(key("F2")).toBe(false);
    for (const k of ["c", "d", "t", "w", "k", "p", "r", "l"]) {
      expect(key(k, { ctrlKey: true }), `Ctrl+${k}`).toBe(true);
    }
    expect(key("Escape")).toBe(true);
  });

  it("takes no key held since before it had the keyboard (the Enter that chose its session)", () => {
    const detach = attachShortcutDispatcher();
    const term = runningTerminal("s-1", "t-1");
    const row = document.body.appendChild(document.createElement("button"));
    const field = document.body.appendChild(document.createElement("textarea"));
    /** Whether the terminal takes a keydown that reaches it as xterm gives it: its handler, at its field. */
    const takes = (repeat: boolean) => {
      const event = new KeyboardEvent("keydown", { key: "Enter", code: "Enter", repeat, bubbles: true, cancelable: true });
      let taken: boolean | undefined;
      field.addEventListener("keydown", () => { taken = term.keyHandler?.(event); }, { once: true });
      field.dispatchEvent(event);
      return { taken, prevented: event.defaultPrevented };
    };

    row.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", code: "Enter", bubbles: true }));
    expect(takes(true)).toEqual({ taken: false, prevented: true });

    // Released and pressed again, here: the terminal's, held or not.
    field.dispatchEvent(new KeyboardEvent("keyup", { key: "Enter", code: "Enter", bubbles: true }));
    expect(takes(false)).toEqual({ taken: true, prevented: false });
    expect(takes(true)).toEqual({ taken: true, prevented: false });

    detach();
    row.remove();
    field.remove();
  });

  it("gives a terminal's selection and its lines, all of them or from the start marked last", () => {
    const pending = prepareTerminal();
    pending.adopt("run:r-1", "t-1");
    pending.write(bytes("first run\r\nfailed\r\n"));
    markTerminalStart("run:r-1");
    pending.write(bytes("second run\r\n"));

    expect(terminalLines("run:r-1", "all")).toEqual(["first run", "failed", "second run"]);
    expect(terminalLines("run:r-1", "mark")).toEqual(["second run"]);
    expect(terminalSelection("run:r-1")).toBe("");
    selectAllInTerminal("run:r-1");
    expect(terminalSelection("run:r-1")).toBe("first run\nfailed\nsecond run");
    // Unknown terminals have nothing.
    expect(terminalLines("nope", "all")).toEqual([]);
    expect(terminalSelection("nope")).toBe("");
  });

  it("knows which terminal has the keyboard", () => {
    const host = document.createElement("div");
    document.body.appendChild(host);
    runningTerminal("s-1", "t-1");
    attachTerminal("s-1", host);
    const inside = document.createElement("textarea");
    host.querySelector("[data-terminal-key]")?.appendChild(inside);

    expect(focusedTerminalKey()).toBeNull();
    inside.focus();
    expect(focusedTerminalKey()).toBe("s-1");
    host.remove();
  });
});

describe("output taken from the backend", () => {
  it("is taken once the xterm has parsed it, not when it arrives", () => {
    const pending = prepareTerminal();
    pending.adopt("s-1", "t-1");
    const term = xterm(0);
    term.holdsWrites = true;
    const taken = vi.fn();

    pending.write(bytes("one"), taken);
    pending.write(bytes("two"), taken);
    expect(taken).not.toHaveBeenCalled();
    term.parseHeld();

    expect(term.written()).toBe("onetwo");
    expect(taken).toHaveBeenCalledTimes(2);
  });

  it("is taken when its terminal closes before parsing it, and so is all that comes later", () => {
    const sink = restartTerminal("run-1");
    const term = xterm(0);
    term.holdsWrites = true;
    const waiting = vi.fn();
    const late = vi.fn();
    sink.write(bytes("not parsed"), waiting);

    disposeTerminal("run-1");
    expect(waiting).toHaveBeenCalledTimes(1);
    sink.write(bytes("late"), late);

    expect(late).toHaveBeenCalledTimes(1);
    expect(term.written()).toBe("not parsed");
    term.parseHeld();
    expect(waiting).toHaveBeenCalledTimes(1);
  });

  it("of a process before the restart is taken, not shown; what it had written already is parsed", () => {
    const pending = prepareTerminal();
    pending.adopt("s-1", "t-1");
    const term = xterm(0);
    term.holdsWrites = true;
    const before = vi.fn();
    const stale = vi.fn();
    const restarted = vi.fn();
    pending.write(bytes("before "), before);

    const restart = restartTerminal("s-1");
    const again = restartTerminal("s-1");
    pending.write(bytes("stale"), stale);
    restart.write(bytes("stale"), restarted);
    again.write(bytes("new"));

    expect(stale).toHaveBeenCalledTimes(1);
    expect(restarted).toHaveBeenCalledTimes(1);
    expect(before).not.toHaveBeenCalled();
    term.parseHeld();
    expect(before).toHaveBeenCalledTimes(1);
    expect(term.written()).toBe("before new");
  });

  it("is taken when the xterm refuses it, and what follows is shown", () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const pending = prepareTerminal();
    const taken = vi.fn();
    attachTerminal("s-1", document.createElement("div"));
    const term = xterm(0);
    term.write.mockImplementationOnce(() => {
      throw new Error("write data discarded");
    });
    pending.write(bytes("refused"), taken);
    pending.write(bytes("shown"), taken);

    pending.adopt("s-1", "t-1");
    expect(taken).toHaveBeenCalledTimes(2);
    pending.write(bytes(" after"), taken);

    // Nothing kept from before is written again.
    const written = term.write.mock.calls.map(([data]) => new TextDecoder().decode(data as Uint8Array));
    expect(written).toEqual(["refused", "shown", " after"]);
    setTerminalInput("s-1", "send");
    term.type("x");
    expect(api.writeTerminal).toHaveBeenCalledWith("t-1", "x");
  });

  it("waits, not taken, until its session is known; taken if the start failed", () => {
    const taken = vi.fn();
    const adopted = prepareTerminal();
    adopted.write(bytes("early"), taken);
    expect(taken).not.toHaveBeenCalled();
    adopted.adopt("s-1", "t-1");
    expect(taken).toHaveBeenCalledTimes(1);

    const failed = prepareTerminal();
    failed.write(bytes("early"), taken);
    failed.discard();
    failed.write(bytes("late"), taken);

    expect(taken).toHaveBeenCalledTimes(3);
  });

  it("is kept for a session not known yet up to a limit, the latest of it", () => {
    const pending = prepareTerminal();
    const taken = vi.fn();
    const quarter = PENDING_OUTPUT_LIMIT / 4;
    for (let n = 0; n < 10; n += 1) pending.write(new Uint8Array(quarter).fill(97 + n), taken);
    expect(taken).toHaveBeenCalledTimes(6);

    pending.adopt("s-1", "t-1");

    const kept = xterm(0).write.mock.calls.map(([data]) => String.fromCharCode((data as Uint8Array)[0] ?? 0));
    expect(kept).toEqual(["g", "h", "i", "j"]);
    expect(taken).toHaveBeenCalledTimes(10);
  });

  it("goes to the terminals whose sink was given out, not to one only connected", () => {
    connectTerminal("s-1", "t-1");
    prepareTerminal().adopt("s-2", "t-2");
    restartTerminal("s-3");

    expect(["s-1", "s-2", "s-3", "s-4"].map(receivesOutput)).toEqual([false, true, true, false]);
  });
});

it("navigates a request in the intended terminal without submitting a response", async () => {
  runningTerminal("codex", "pty");
  runningTerminal("other", "other-pty");
  previousTerminalItem("codex");
  await flushPromises();
  expect(api.writeTerminal).toHaveBeenCalledExactlyOnceWith("pty", "\x1b[1;2D");
});
