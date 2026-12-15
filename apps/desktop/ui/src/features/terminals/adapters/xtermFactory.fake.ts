import { vi } from "vitest";
import { DEFAULT_APPEARANCE } from "../domain/terminalAppearance";
import type { TerminalAppearance } from "../domain/types";
import type { Xterm } from "./xtermFactory";

/** Defaults for fakes created from now on (e.g. what the first `fit()` measures). */
export const fakeXtermSetup: { nextSize: { cols: number; rows: number } | null } = { nextSize: null };

/** Test double of `Xterm`: records calls and lets a test type input or decide what `fit()` measures. */
export class FakeXterm implements Xterm {
  cols = 80;
  rows = 24;
  /** Grid size the next `fit()` measures, as the fit addon would from the container. */
  nextSize: { cols: number; rows: number } | null = fakeXtermSetup.nextSize;
  parent: HTMLElement | null = null;
  keyHandler: ((event: KeyboardEvent) => boolean) | null = null;
  private input: ((data: string) => void) | null = null;

  open = vi.fn((parent: HTMLElement) => {
    this.parent = parent;
  });
  fit = vi.fn(() => {
    if (!this.nextSize) return;
    this.cols = this.nextSize.cols;
    this.rows = this.nextSize.rows;
  });
  focus = vi.fn();
  /** Whether the GPU renderer is on (the pool turns it on for visible terminals only). */
  webgl = false;
  setWebgl = vi.fn((enabled: boolean) => {
    this.webgl = enabled;
  });
  /** Set it to hold what is written as not parsed yet, until `parseHeld` (a page slower than its processes). */
  holdsWrites = false;
  private held: (() => void)[] = [];
  write = vi.fn((_data: string | Uint8Array, parsed?: () => void): void => {
    if (!parsed) return;
    if (this.holdsWrites) this.held.push(parsed);
    else parsed();
  });
  dispose = vi.fn();
  onData = vi.fn((listener: (data: string) => void) => {
    this.input = listener;
  });
  setKeyHandler = vi.fn((handler: (event: KeyboardEvent) => boolean) => {
    this.keyHandler = handler;
  });
  /** What the user selected (a test sets it, as a mouse drag would). */
  selection = "";
  getSelection = vi.fn(() => this.selection);
  selectAll = vi.fn(() => {
    this.selection = this.bufferLines("all").join("\n");
  });
  /** How many writes came before the marked start. */
  private startAt = 0;
  markStart = vi.fn(() => {
    this.startAt = this.write.mock.calls.length;
  });
  /** What was written as lines (escape sequences kept, as a test wrote them), from the mark when asked. */
  bufferLines = vi.fn((from: "all" | "mark") => {
    const text = this.written(from === "mark" ? this.startAt : 0).replace(/\r/g, "");
    const lines = text.split("\n");
    while (lines.length > 0 && lines.at(-1) === "") lines.pop();
    return lines;
  });
  /** The appearance it shows now (Settings → Terminal). */
  appearance: TerminalAppearance;
  setAppearance = vi.fn((appearance: TerminalAppearance) => {
    this.appearance = appearance;
  });

  constructor(appearance: TerminalAppearance = DEFAULT_APPEARANCE) {
    this.appearance = appearance;
  }

  /** Simulates the user typing into the terminal. */
  type(data: string): void {
    this.input?.(data);
  }

  /** Parses everything held back so far. */
  parseHeld(): void {
    for (const parsed of this.held.splice(0)) parsed();
  }

  /** Everything written as text (bytes decoded as UTF-8). */
  written(fromCall = 0): string {
    const decoder = new TextDecoder();
    return this.write.mock.calls
      .slice(fromCall)
      .map(([data]) => (typeof data === "string" ? data : decoder.decode(data)))
      .join("");
  }
}

/** Every fake created, in order; tests clear it in `beforeEach`. */
export const fakeXterms: FakeXterm[] = [];

export function createFakeXterm(appearance?: TerminalAppearance): FakeXterm {
  const xterm = new FakeXterm(appearance);
  fakeXterms.push(xterm);
  return xterm;
}

/** The mock factory for `vi.mock("@/features/terminals/adapters/xtermFactory", …)`: every xterm is a `FakeXterm`. */
export function mockXtermFactory(): { createXterm: typeof createFakeXterm } {
  return { createXterm: createFakeXterm };
}
