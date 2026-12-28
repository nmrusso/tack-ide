import { FitAddon } from "@xterm/addon-fit";
import { Unicode11Addon } from "@xterm/addon-unicode11";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { openExternal } from "@/shared/adapters/opener";
import { onColorSchemeChange, shownColorScheme } from "@/shared/lib/colorScheme";
import { WebglAddon } from "@xterm/addon-webgl";
import { Terminal, type IBufferLine, type IMarker } from "@xterm/xterm";
import { cleanPastedText } from "../domain/pastedText";
import { linksOfRow, type ScreenRow } from "../domain/pathLinks";
import { DEFAULT_APPEARANCE, xtermOptions } from "../domain/terminalAppearance";
import type { TerminalAppearance } from "../domain/types";

/** The slice of xterm the terminal pool uses; one per terminal tab. Its colors follow the page's color scheme by themselves. */
export interface Xterm {
  readonly cols: number;
  readonly rows: number;
  /** Renders into `parent` (once), with xterm's DOM renderer until `setWebgl(true)`. */
  open: (parent: HTMLElement) => void;
  /**
   * GPU renderer on (a visible terminal) or off (a hidden one: WebGL contexts are scarce, so hidden
   * terminals give theirs back). If WebGL cannot load, or its context is lost, the DOM renderer stays.
   * Before `open` it only records the wish.
   */
  setWebgl: (enabled: boolean) => void;
  /** Resizes the grid to the parent's size. */
  fit: () => void;
  focus: () => void;
  /** Shows `data` (later, in order); `parsed` runs once it is in the buffer, never if disposed before. */
  write: (data: string | Uint8Array, parsed?: () => void) => void;
  onData: (listener: (data: string) => void) => void;
  /** Return `false` from `handler` to let a key go to the app instead of the terminal. */
  setKeyHandler: (handler: (event: KeyboardEvent) => boolean) => void;
  /** The text selected now (`""` when nothing is). */
  getSelection: () => string;
  selectAll: () => void;
  /**
   * The buffer as text, one entry per line (a wrapped row joined to the one it continues, colors
   * gone, trailing spaces trimmed): all of it, or from the start `markStart` marked (all of it when
   * nothing was marked or that row is gone from the scrollback).
   */
  screenText?: () => string;
  bufferLines: (from: "all" | "mark") => string[];
  /** Marks the row where output written from now on starts (once what was written so far is parsed). */
  markStart: () => void;
  /** Font, colors, cursor and scrollback from now on (Settings → Terminal); refit after a font change. */
  setAppearance: (appearance: TerminalAppearance) => void;
  dispose: () => void;
}

/**
 * What a `terminal-file-hover` event says: the mouse came onto `uri`, what a click would send in
 * `terminal-file`; moving along it says nothing more. `terminal-file-leave`, with no detail, ends it. A
 * redraw of its rows sends a leave and at once a hover of what is there now. A terminal disposed or
 * hidden under the mouse may send no leave.
 */
export interface TerminalFileHover {
  uri: string;
}

const isWebAddress = (uri: string) => /^https?:/i.test(uri);

/**
 * Tries the GPU renderer; returns it, or `null` when it cannot load (xterm keeps its DOM renderer).
 * `onLost` runs if the context is lost later (the addon is disposed: back to the DOM renderer).
 */
function loadWebgl(term: Terminal, onLost: () => void): WebglAddon | null {
  try {
    const webgl = new WebglAddon();
    webgl.onContextLoss(() => {
      webgl.dispose();
      onLost();
    });
    term.loadAddon(webgl);
    return webgl;
  } catch {
    // No WebGL2 here: the default renderer is already in place.
    return null;
  }
}

/**
 * Cleans what the user pastes before xterm sends it: xterm only wraps it in the paste markers. It takes
 * the event before xterm's own listeners do, and keeps the webview from typing the raw text as well.
 */
function filterPastes(term: Terminal): void {
  const onPaste = (event: ClipboardEvent) => {
    event.preventDefault();
    event.stopImmediatePropagation();
    if (event.clipboardData) term.paste(cleanPastedText(event.clipboardData.getData("text/plain")));
  };
  term.element?.addEventListener("paste", onPaste, { capture: true });
}

/** A row of the buffer as the path links read it: an empty cell is a space, the second half of a wide one nothing. */
function screenRow(line: IBufferLine | undefined): ScreenRow | undefined {
  return (
    line && {
      isWrapped: line.isWrapped,
      cells: Array.from({ length: line.length }, (_, x) => {
        const cell = line.getCell(x);
        const chars = cell?.getChars() ?? "";
        return chars === "" && cell?.getWidth() !== 0 ? " " : chars;
      }),
    }
  );
}

export function createXterm(appearance: TerminalAppearance = DEFAULT_APPEARANCE): Xterm {
  /** Tells whoever shows the terminal about a file's link. */
  function say(name: string, detail?: string | TerminalFileHover) {
    term.element?.dispatchEvent(new CustomEvent(name, { bubbles: true, detail }));
  }
  function openLink(event: MouseEvent, uri: string) {
    event.preventDefault();
    if (isWebAddress(uri)) void openExternal(uri);
    else say("terminal-file", uri);
  }
  /** What the mouse does on a link: a hyperlink a program wrote or a path found in the output. */
  const onLink = {
    activate: openLink,
    hover: (_event: MouseEvent, uri: string) => {
      if (!isWebAddress(uri)) say("terminal-file-hover", { uri });
    },
    leave: (_event: MouseEvent, uri: string) => {
      if (!isWebAddress(uri)) say("terminal-file-leave");
    },
  };

  const term = new Terminal({
    allowProposedApi: true, // the unicode11 addon uses the proposed `unicode` API
    lineHeight: 1.2,
    linkHandler: { ...onLink, allowNonHttpProtocols: true }, // hyperlinks a program writes (OSC 8)
    ...xtermOptions(appearance, shownColorScheme()),
  });
  let shown = appearance;
  const applyAppearance = () => {
    term.options = xtermOptions(shown, shownColorScheme());
  };
  const stopFollowing = onColorSchemeChange(applyAppearance);
  const fitAddon = new FitAddon();
  term.loadAddon(fitAddon);
  term.loadAddon(new Unicode11Addon());
  term.unicode.activeVersion = "11";
  term.loadAddon(new WebLinksAddon(openLink)); // addresses found in the output

  // Also link paths printed as plain text (without OSC 8), whole from any of the rows they cover.
  term.registerLinkProvider({
    provideLinks: (y, callback) => {
      const buffer = term.buffer.active;
      const links = linksOfRow((row) => screenRow(buffer.getLine(row)), term.cols, y - 1);
      callback(
        links.map(({ text, start: first, end: last }) => ({
          text,
          ...onLink,
          range: { start: { x: first.x + 1, y: first.y + 1 }, end: { x: last.x + 1, y: last.y + 1 } },
        })),
      );
    },
  });

  let start: IMarker | undefined;
  const bufferLines = (from: "all" | "mark"): string[] => {
    const buffer = term.buffer.active;
    const first = from === "mark" && start && !start.isDisposed ? Math.max(0, start.line) : 0;
    const lines: string[] = [];
    for (let y = first; y < buffer.length; y += 1) {
      const row = buffer.getLine(y);
      if (!row) continue;
      // A row continued below keeps its trailing spaces: they are part of the line.
      const text = row.translateToString(!buffer.getLine(y + 1)?.isWrapped);
      const previous = lines.at(-1);
      if (row.isWrapped && previous !== undefined) lines[lines.length - 1] = previous + text;
      else lines.push(text);
    }
    while (lines.length > 0 && lines.at(-1) === "") lines.pop();
    return lines;
  };

  let opened = false;
  let wantWebgl = false;
  let webgl: WebglAddon | null = null;
  const applyRenderer = () => {
    if (!opened) return;
    if (wantWebgl && !webgl) {
      const loaded = loadWebgl(term, () => {
        if (webgl === loaded) webgl = null;
      });
      webgl = loaded;
    } else if (!wantWebgl && webgl) {
      const current = webgl;
      webgl = null;
      current.dispose();
    }
  };
  return {
    screenText: () => {
      const buffer = term.buffer.active;
      return Array.from({ length: term.rows }, (_, i) =>
        buffer.getLine(buffer.baseY + i)?.translateToString(true) ?? "").join("\n");
    },
    get cols() {
      return term.cols;
    },
    get rows() {
      return term.rows;
    },
    open: (parent) => {
      if (opened) return;
      opened = true;
      term.open(parent);
      filterPastes(term);
      applyRenderer();
    },
    setWebgl: (enabled) => {
      wantWebgl = enabled;
      applyRenderer();
    },
    fit: () => {
      fitAddon.fit();
    },
    focus: () => {
      term.focus();
    },
    write: (data, parsed) => {
      term.write(data, parsed);
    },
    onData: (listener) => {
      term.onData(listener);
    },
    setKeyHandler: (handler) => {
      term.attachCustomKeyEventHandler(handler);
    },
    getSelection: () => term.getSelection(),
    selectAll: () => {
      term.selectAll();
    },
    bufferLines,
    markStart: () => {
      term.write("", () => {
        start?.dispose();
        start = term.registerMarker(0);
      });
    },
    setAppearance: (next) => {
      shown = next;
      applyAppearance();
    },
    dispose: () => {
      stopFollowing();
      term.dispose();
    },
  };
}
