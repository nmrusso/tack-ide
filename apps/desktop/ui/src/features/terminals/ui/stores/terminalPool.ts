import {
  dispatchShortcut,
  isGlobalShortcutEvent,
  isHeldFromElsewhere,
  isTerminalCopyKey,
  runShortcut,
} from "@/shared/shortcuts";
import * as api from "@/features/terminals/adapters/terminalsApi";
import { DEFAULT_APPEARANCE } from "../../domain/terminalAppearance";
import { clampGrid, DEFAULT_GRID } from "../../domain/terminalGrid";
import type { TerminalAppearance } from "../../domain/types";
import { createXterm, type Xterm } from "../../adapters/xtermFactory";

/**
 * The terminal pool: one xterm per key (a session id), alive until it is disposed. A `TerminalView`
 * only borrows the instance's element while it shows it; otherwise the element waits, hidden, in the
 * pool's parking lot. Moving a session between panes re-parents that element (never a new xterm),
 * so the scrollback stays and the process never restarts. Only shown terminals keep a WebGL context. The pool also carries input and resizes to the PTY, in
 * order, and shows its output. Who starts the process (and when) is the caller's business: the pool
 * hands out output sinks (`prepareTerminal`, `restartTerminal`) and is told what to do with input.
 */

/** What happens to typed input: kept for later (starting), sent to the PTY (running), or dropped. */
export type TerminalInput = "buffer" | "send" | "drop";

/** Where a process being started writes its output, and the grid it should start with. */
interface TerminalOutput {
  cols: number;
  rows: number;
  /**
   * Shows `bytes`; `taken` runs once they are shown, or at once when nothing shows them any more (the
   * terminal closed, the process was restarted, its start failed). It always runs: a process waits
   * while too much of its output is not taken.
   */
  write: (bytes: Uint8Array, taken?: () => void) => void;
}

/**
 * The most output kept for a terminal whose key is not known yet. The backend stops sending before
 * that, as none of it is taken; past it the oldest goes.
 */
export const PENDING_OUTPUT_LIMIT = 1024 * 1024;

/** A terminal whose key is not known yet: output is kept until `adopt` names it. */
export interface PendingTerminal extends TerminalOutput {
  /** Shows what arrived (and what comes next) in `key`'s terminal, whose PTY is `terminalId`. */
  adopt: (key: string, terminalId: string | null) => void;
  /** The start failed: forgets what arrived. */
  discard: () => void;
}

/** A restart in an existing terminal. */
export interface RestartingTerminal extends TerminalOutput {
  /** The new PTY is up (ignored if another restart came after this one). */
  connect: (terminalId: string | null) => void;
}

interface PoolEntry {
  key: string;
  xterm: Xterm;
  /** Stable element xterm renders into; moved between hosts, never recreated. */
  element: HTMLDivElement;
  /** xterm was opened into `element` (once, the first time it was shown). */
  opened: boolean;
  /** The PTY input and resizes go to; `null` while unknown. */
  terminalId: string | null;
  input: TerminalInput;
  /** Bumped on every restart; output and connections of an older start are dropped. */
  generation: number;
  /** A process's output comes here (`adopt` or `restartTerminal` gave out its sink). */
  receivesOutput: boolean;
  /** What to call for the output written to the xterm and not shown yet. */
  untaken: Set<() => void>;
  /** Grid size the PTY currently has. */
  ptySize: { cols: number; rows: number } | null;
  /** Input not sent yet: typed while starting, or while an earlier write is in flight. */
  outbox: string;
  /** A write is in flight; the next one waits for it, so input reaches the PTY in order. */
  writing: boolean;
  /** Already warned that input has no terminal to go to. */
  warnedNoTarget: boolean;
}

const entries = new Map<string, PoolEntry>();
/** Hidden home of the terminals no view shows (not unmounted: their xterm keeps its state). */
let parking: HTMLDivElement | null = null;

function parkingLot(): HTMLDivElement {
  if (parking?.isConnected) return parking;
  parking = document.createElement("div");
  parking.hidden = true;
  parking.dataset.terminalParking = "";
  document.body.appendChild(parking);
  return parking;
}
/** How terminals look (Settings → Terminal); new ones start with it. */
let appearance: TerminalAppearance = DEFAULT_APPEARANCE;

/** Grid of the last terminal fitted while visible: the best guess for the next one. */
let lastGrid = { ...DEFAULT_GRID };

function errorMessage(error: unknown): string {
  if (typeof error === "object" && error !== null && "message" in error) {
    return String(error.message);
  }
  return String(error);
}

function warn(action: string): (error: unknown) => void {
  return (error) => {
    console.warn(`terminal ${action} failed: ${errorMessage(error)}`);
  };
}

const isAlive = (entry: PoolEntry) => entries.get(entry.key) === entry;
const isCurrent = (entry: PoolEntry, generation: number) =>
  isAlive(entry) && entry.generation === generation;

/**
 * Sends the outbox to the PTY, one write at a time: whatever is typed while a write is in flight is
 * batched into the next one, so input arrives in order and never as overlapping calls.
 */
async function drainInput(entry: PoolEntry): Promise<void> {
  entry.writing = true;
  try {
    for (;;) {
      if (!isAlive(entry) || entry.input === "drop") {
        entry.outbox = "";
        return;
      }
      if (entry.input === "buffer" || !entry.outbox) return;
      const target = entry.terminalId;
      if (!target) {
        entry.outbox = "";
        if (!entry.warnedNoTarget) {
          entry.warnedNoTarget = true;
          console.warn(`terminal ${entry.key}: input dropped, its terminal id is unknown`);
        }
        return;
      }
      const chunk = entry.outbox;
      entry.outbox = "";
      await api.writeTerminal(target, chunk).catch(warn("write"));
    }
  } finally {
    entry.writing = false;
  }
}

function flushInput(entry: PoolEntry): void {
  if (!entry.writing) void drainInput(entry);
}

function syncPtySize(entry: PoolEntry): void {
  const target = entry.terminalId;
  if (entry.input !== "send" || !target) return;
  const cols = clampGrid(entry.xterm.cols);
  const rows = clampGrid(entry.xterm.rows);
  if (entry.ptySize?.cols === cols && entry.ptySize.rows === rows) return;
  // Assumed applied while in flight (no duplicate dispatches); forgotten if it fails, so the next
  // fit to the same grid tries again instead of leaving the PTY at a stale size.
  const size = { cols, rows };
  entry.ptySize = size;
  api.resizeTerminal(target, cols, rows).catch((error: unknown) => {
    if (entry.ptySize === size) entry.ptySize = null;
    warn("resize")(error);
  });
}

function createEntry(key: string): PoolEntry {
  const element = document.createElement("div");
  element.className = "h-full w-full";
  element.dataset.terminalKey = key;
  const entry: PoolEntry = {
    key,
    xterm: createXterm(appearance),
    element,
    opened: false,
    terminalId: null,
    input: "buffer",
    generation: 0,
    receivesOutput: false,
    untaken: new Set(),
    ptySize: null,
    outbox: "",
    writing: false,
    warnedNoTarget: false,
  };
  // App shortcuts (registry, global scope) go to the app; every other key stays in the terminal (Ctrl+C
  // too: the interrupt, on macOS as well).
  entry.xterm.setKeyHandler((event) => {
    if (event.type === "keydown" && isHeldFromElsewhere(event)) {
      // Enter chose this session and is still down: it must not answer the prompt waiting here.
      // Prevented, so the browser types nothing into xterm's field either.
      event.preventDefault();
      return false;
    }
    if (event.type === "keydown" && isTerminalCopyKey(event) && entry.xterm.getSelection() !== "") {
      // The platform's own Copy (⌘C on macOS) copies the selection, as `terminal.copy` does. With
      // nothing selected it goes on to the webview's Edit menu.
      event.preventDefault();
      runShortcut("terminal.copy");
      return false;
    }
    if (!isGlobalShortcutEvent(event)) return true;
    dispatchShortcut(event);
    return false;
  });
  entry.xterm.onData((data) => {
    if (entry.input === "drop") return;
    entry.outbox += data;
    flushInput(entry);
  });
  entries.set(key, entry);
  return entry;
}

const entryFor = (key: string) => entries.get(key) ?? createEntry(key);

/** Writes a process's output into `entry`'s xterm; `taken` runs when it is shown or never will be. */
function show(entry: PoolEntry, bytes: Uint8Array, taken?: () => void): void {
  const settle = () => {
    if (entry.untaken.delete(settle)) taken?.();
  };
  entry.untaken.add(settle);
  try {
    entry.xterm.write(bytes, settle);
  } catch (error) {
    warn("output")(error);
    settle();
  }
}

/** Connects `entry` to the PTY `terminalId`, the one its started grid was `size`. */
function connect(entry: PoolEntry, terminalId: string | null, size: { cols: number; rows: number }) {
  entry.terminalId = terminalId;
  entry.warnedNoTarget = false;
  entry.ptySize = size;
  flushInput(entry);
  // The grid may have been refitted while the process was starting.
  syncPtySize(entry);
}

/**
 * Output sink for a process about to start for a key not known yet (a session being created).
 * Its grid is the last visible terminal's, since the new one cannot be measured before it is shown.
 */
export function prepareTerminal(): PendingTerminal {
  const size = { ...lastGrid };
  let buffered: { bytes: Uint8Array; taken?: (() => void) | undefined }[] = [];
  let bufferedBytes = 0;
  let target: { entry: PoolEntry; generation: number } | null = null;
  let discarded = false;
  const keep = (bytes: Uint8Array, taken?: () => void) => {
    buffered.push({ bytes, taken });
    bufferedBytes += bytes.length;
    while (bufferedBytes > PENDING_OUTPUT_LIMIT) {
      const oldest = buffered.shift();
      if (!oldest) break;
      bufferedBytes -= oldest.bytes.length;
      oldest.taken?.();
    }
  };
  const emptyBuffer = () => {
    const kept = buffered;
    buffered = [];
    bufferedBytes = 0;
    return kept;
  };
  return {
    ...size,
    write: (bytes, taken) => {
      if (discarded) taken?.();
      else if (!target) keep(bytes, taken);
      else if (isCurrent(target.entry, target.generation)) show(target.entry, bytes, taken);
      else taken?.();
    },
    adopt: (key, terminalId) => {
      if (discarded || target) return;
      const entry = entryFor(key);
      entry.receivesOutput = true;
      target = { entry, generation: entry.generation };
      for (const { bytes, taken } of emptyBuffer()) show(entry, bytes, taken);
      connect(entry, terminalId, size);
    },
    discard: () => {
      discarded = true;
      for (const { taken } of emptyBuffer()) taken?.();
    },
  };
}

/**
 * Starts over in `key`'s existing xterm: output of the previous process is ignored from now on,
 * input is kept until the caller sends it (`setTerminalInput`).
 */
export function restartTerminal(key: string): RestartingTerminal {
  const entry = entryFor(key);
  entry.generation += 1;
  entry.receivesOutput = true;
  const generation = entry.generation;
  entry.terminalId = null;
  entry.ptySize = null;
  entry.outbox = "";
  entry.input = "buffer";
  const size = { cols: clampGrid(entry.xterm.cols), rows: clampGrid(entry.xterm.rows) };
  return {
    ...size,
    write: (bytes, taken) => {
      if (isCurrent(entry, generation)) show(entry, bytes, taken);
      else taken?.();
    },
    connect: (terminalId) => {
      if (isCurrent(entry, generation)) connect(entry, terminalId, size);
    },
  };
}

/**
 * The grid a process about to start in `key`'s terminal should get: that terminal's when it exists,
 * else the last visible terminal's (a new one cannot be measured before it is shown).
 */
export function terminalGrid(key?: string): { cols: number; rows: number } {
  const entry = key === undefined ? undefined : entries.get(key);
  if (!entry?.opened) return { ...lastGrid };
  return { cols: clampGrid(entry.xterm.cols), rows: clampGrid(entry.xterm.rows) };
}

/** Whether a process's output comes to `key`'s terminal (not, for one this page only heard of). */
export function receivesOutput(key: string): boolean {
  return entries.get(key)?.receivesOutput ?? false;
}

/** Connects `key`'s terminal to a PTY started elsewhere (its size unknown: the next fit sends it). */
export function connectTerminal(key: string, terminalId: string | null): void {
  const entry = entryFor(key);
  entry.terminalId = terminalId;
  entry.warnedNoTarget = false;
  entry.ptySize = null;
  flushInput(entry);
  syncPtySize(entry);
}

/**
 * What to do with what the user types from now on (follows the process's lifecycle). Creates the
 * terminal if its view has not mounted yet.
 */
export function setTerminalInput(key: string, input: TerminalInput): void {
  const entry = entryFor(key);
  entry.input = input;
  if (input === "drop") entry.outbox = "";
  flushInput(entry);
  syncPtySize(entry);
}

/** Writes a line from the app (not the process) into the terminal, dimmed; creates it if needed. */
export function printTerminalNotice(key: string, text: string): void {
  entryFor(key).xterm.write(`\r\n\x1b[2m${text}\x1b[0m\r\n`);
}

/**
 * Shows `key`'s terminal inside `host` (a visible pane): creates its xterm the first time, moves the
 * same instance there afterwards, wherever it was, and gives it the GPU renderer. Fitting is separate
 * (`fitTerminal`): only a laid-out host can be measured.
 */
export function attachTerminal(key: string, host: HTMLElement): void {
  const entry = entryFor(key);
  if (entry.element.parentElement !== host) host.appendChild(entry.element);
  if (!entry.opened) {
    entry.opened = true;
    entry.xterm.open(entry.element);
  }
  entry.xterm.setWebgl(true);
}

/**
 * `host` no longer shows the terminal (its pane closed, hid or shows another session): the xterm
 * waits in the parking lot, alive, without its WebGL context. A no-op if another host has it now.
 */
export function detachTerminal(key: string, host: HTMLElement): void {
  const entry = entries.get(key);
  if (entry?.element.parentElement !== host) return;
  parkingLot().appendChild(entry.element);
  entry.xterm.setWebgl(false);
}

export function focusTerminal(key: string): void {
  entries.get(key)?.xterm.focus();
}

/** The text selected in `key`'s terminal (`""` when nothing is, or there is no such terminal). */
export function terminalSelection(key: string): string {
  return entries.get(key)?.xterm.getSelection() ?? "";
}

export function selectAllInTerminal(key: string): void {
  entries.get(key)?.xterm.selectAll();
}

/**
 * `key`'s terminal as text lines (colors gone): all its scrollback, or what came after the start
 * `markTerminalStart` marked last (a restarted process's own output).
 */
export function terminalLines(key: string, from: "all" | "mark"): string[] {
  return entries.get(key)?.xterm.bufferLines(from) ?? [];
}

/** Output written to `key`'s terminal from now on is a new start (a run's restart). Creates it if needed. */
export function markTerminalStart(key: string): void {
  entryFor(key).xterm.markStart();
}

/** The key of the terminal that has the keyboard now, if one has. */
export function focusedTerminalKey(): string | null {
  const active = document.activeElement;
  if (!(active instanceof HTMLElement)) return null;
  const element = active.closest<HTMLElement>("[data-terminal-key]");
  const key = element?.dataset.terminalKey;
  return key !== undefined && entries.get(key)?.element === element ? key : null;
}

/** Refits the (visible) grid to its container and tells the PTY, only if cols/rows changed. */
export function fitTerminal(key: string): void {
  const entry = entries.get(key);
  if (!entry) return;
  entry.xterm.fit();
  lastGrid = { cols: clampGrid(entry.xterm.cols), rows: clampGrid(entry.xterm.rows) };
  syncPtySize(entry);
}

/** Whether a terminal is shown in a pane now (not parked, never opened or gone). */
function isShown(entry: PoolEntry): boolean {
  const host = entry.element.parentElement;
  return entry.opened && host !== null && host !== parking;
}

/**
 * Every terminal takes `next` (font, colors, cursor, scrollback) at once; the shown ones refit their
 * grid (a new font size changes it), the parked ones refit when shown again.
 */
export function setTerminalAppearance(next: TerminalAppearance): void {
  appearance = next;
  for (const entry of entries.values()) {
    entry.xterm.setAppearance(next);
    if (isShown(entry)) fitTerminal(entry.key);
  }
}

/**
 * The terminal's tab closed: frees its xterm. Output still arriving for it is ignored, and taken: a
 * process that outlives its tab must not wait for it.
 */
export function disposeTerminal(key: string): void {
  const entry = entries.get(key);
  if (!entry) return;
  entries.delete(key);
  entry.outbox = "";
  entry.xterm.dispose();
  entry.element.remove();
  // Gone with the xterm, which will not say so.
  for (const settle of [...entry.untaken]) settle();
}

/** Disposes every instance without touching the PTYs (tests). */
export function resetTerminalPool(): void {
  for (const key of [...entries.keys()]) disposeTerminal(key);
  lastGrid = { ...DEFAULT_GRID };
  appearance = DEFAULT_APPEARANCE;
  parking?.remove();
  parking = null;
}

export function terminalScreen(key: string): string {
  return entries.get(key)?.xterm.screenText?.() ?? "";
}

/** Shift+Left in a VT-compatible terminal. Never send Enter or an approval. */
export function previousTerminalItem(key: string): void {
  const entry = entries.get(key);
  if (entry?.input !== "send" || !entry.terminalId) return;
  focusTerminal(key);
  entry.outbox += "\x1b[1;2D";
  flushInput(entry);
}
