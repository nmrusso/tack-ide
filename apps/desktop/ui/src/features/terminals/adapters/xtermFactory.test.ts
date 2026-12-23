import type { ILinkHandler } from "@xterm/xterm";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { openExternal } from "@/shared/adapters/opener";
import { showColorScheme } from "@/shared/lib/colorScheme";
import { DEFAULT_APPEARANCE } from "../domain/terminalAppearance";
import type { TerminalAppearance } from "../domain/types";
import { createXterm } from "./xtermFactory";

const mocks = vi.hoisted(() => {
  class FakeTerminal {
    static last: FakeTerminal | undefined;
    private readonly current: Record<string, unknown>;
    /** Like xterm: assigning `options` changes the ones given and keeps the rest. */
    get options(): Record<string, unknown> {
      return this.current;
    }
    set options(options: Record<string, unknown>) {
      Object.assign(this.current, options);
    }
    unicode = { activeVersion: "6" };
    addons: unknown[] = [];
    cols = 80;
    rows = 24;
    open = vi.fn();
    focus = vi.fn();
    write = vi.fn((_data: unknown, callback?: () => void) => {
      callback?.();
    });
    dispose = vi.fn();
    onData = vi.fn();
    attachCustomKeyEventHandler = vi.fn();
    registerLinkProvider = vi.fn();
    element = document.createElement("div");
    /** Rows of the active buffer as xterm keeps them (a wrapped row continues the one above). */
    rows_: { text: string; isWrapped: boolean }[] = [];
    buffer = {
      active: {
        get length() {
          return FakeTerminal.last?.rows_.length ?? 0;
        },
        getLine: (y: number) => {
          const row = this.rows_[y];
          return row && { isWrapped: row.isWrapped, translateToString: (trimRight?: boolean) => (trimRight ? row.text.trimEnd() : row.text) };
        },
      },
    };
    selection = "";
    getSelection = vi.fn(() => this.selection);
    selectAll = vi.fn(() => {
      this.selection = this.rows_.map((row) => row.text).join("\n");
    });
    /** Markers at the cursor's row (the last row), moved up as rows are trimmed. */
    markers: { line: number; isDisposed: boolean; dispose: () => void }[] = [];
    registerMarker = vi.fn(() => {
      const marker = {
        line: this.rows_.length,
        isDisposed: false,
        dispose: () => {
          marker.isDisposed = true;
        },
      };
      this.markers.push(marker);
      return marker;
    });
    loadAddon = vi.fn((addon: unknown) => {
      if (addon instanceof FakeWebgl && FakeWebgl.failToLoad) throw new Error("no webgl2");
      this.addons.push(addon);
    });
    constructor(options: Record<string, unknown>) {
      this.current = { ...options };
      FakeTerminal.last = this;
    }
  }
  class FakeFit {
    fit = vi.fn();
  }
  class FakeWebgl {
    static failToLoad = false;
    static last: FakeWebgl | undefined;
    contextLossListener: (() => void) | undefined;
    dispose = vi.fn();
    onContextLoss = vi.fn((listener: () => void) => {
      this.contextLossListener = listener;
    });
    constructor() {
      FakeWebgl.last = this;
    }
  }
  class FakeUnicode11 {
    readonly name = "unicode11";
  }
  class FakeWebLinks {
    static lastHandler: ((event: MouseEvent, uri: string) => void) | undefined;
    readonly handler: ((event: MouseEvent, uri: string) => void) | undefined;
    constructor(handler?: (event: MouseEvent, uri: string) => void) {
      this.handler = handler;
      FakeWebLinks.lastHandler = handler;
    }
  }
  return { FakeTerminal, FakeFit, FakeWebgl, FakeUnicode11, FakeWebLinks };
});

vi.mock("@/shared/adapters/opener", () => ({ openExternal: vi.fn(() => Promise.resolve(true)) }));
vi.mock("@xterm/xterm", () => ({ Terminal: mocks.FakeTerminal }));
vi.mock("@xterm/addon-fit", () => ({ FitAddon: mocks.FakeFit }));
vi.mock("@xterm/addon-webgl", () => ({ WebglAddon: mocks.FakeWebgl }));
vi.mock("@xterm/addon-unicode11", () => ({ Unicode11Addon: mocks.FakeUnicode11 }));
vi.mock("@xterm/addon-web-links", () => ({ WebLinksAddon: mocks.FakeWebLinks }));

function lastTerminal() {
  const term = mocks.FakeTerminal.last;
  if (!term) throw new Error("no terminal created");
  return term;
}

beforeEach(() => {
  mocks.FakeWebgl.failToLoad = false;
  mocks.FakeWebgl.last = undefined;
  vi.mocked(openExternal).mockClear();
});

describe("createXterm", () => {
  it("builds a dark, monospace terminal with fit, unicode 11 and web links", () => {
    createXterm();
    const term = lastTerminal();

    expect(term.options).toMatchObject({ allowProposedApi: true, cursorBlink: true });
    expect(String(term.options.fontFamily)).toMatch(/monospace$/);
    expect(term.options.theme).toMatchObject({ background: expect.any(String) as string });
    expect(term.addons.some((a) => a instanceof mocks.FakeFit)).toBe(true);
    expect(term.addons.some((a) => a instanceof mocks.FakeUnicode11)).toBe(true);
    expect(term.addons.some((a) => a instanceof mocks.FakeWebLinks)).toBe(true);
    expect(term.unicode.activeVersion).toBe("11");
  });

  it("opens the web links it finds in the output in the browser, not in a window of the app", () => {
    const open = vi.spyOn(window, "open").mockReturnValue(null);
    createXterm();

    mocks.FakeWebLinks.lastHandler?.(new MouseEvent("click"), "https://example.com");

    expect(openExternal).toHaveBeenCalledExactlyOnceWith("https://example.com");
    expect(open).not.toHaveBeenCalled();
  });

  it("routes OSC 8 file links to the pane and only web addresses to the browser", () => {
    const open = vi.spyOn(window, "open").mockReturnValue(null);
    const confirm = vi.spyOn(window, "confirm").mockReturnValue(true);
    const xterm = createXterm();
    xterm.setAppearance(DEFAULT_APPEARANCE);
    const handler = lastTerminal().options.linkHandler as ILinkHandler;

    handler.activate(new MouseEvent("mouseup"), "https://example.com/pr/1", { start: { x: 1, y: 1 }, end: { x: 4, y: 1 } });

    expect(openExternal).toHaveBeenCalledExactlyOnceWith("https://example.com/pr/1");
    const local = vi.fn();
    lastTerminal().element.addEventListener("terminal-file", local);
    handler.activate(new MouseEvent("mouseup"), "file:///app/plot.png", { start: { x: 1, y: 1 }, end: { x: 4, y: 1 } });
    expect(handler.allowNonHttpProtocols).toBe(true);
    expect(local).toHaveBeenCalledWith(expect.objectContaining({ detail: "file:///app/plot.png" }));
    expect(openExternal).toHaveBeenCalledTimes(1);
    expect(open).not.toHaveBeenCalled();
    expect(confirm).not.toHaveBeenCalled();
  });

  it("opens with the DOM renderer; WebGL only once asked (a visible terminal)", () => {
    const xterm = createXterm();
    const term = lastTerminal();
    const parent = document.createElement("div");

    xterm.open(parent);
    expect(term.open).toHaveBeenCalledWith(parent);
    expect(mocks.FakeWebgl.last).toBeUndefined();

    xterm.setWebgl(true);
    const webgl = mocks.FakeWebgl.last;
    expect(term.addons).toContain(webgl);
    xterm.setWebgl(true);
    expect(mocks.FakeWebgl.last).toBe(webgl);
  });

  it("a wish for WebGL made before opening applies once it opens", () => {
    const xterm = createXterm();

    xterm.setWebgl(true);
    expect(mocks.FakeWebgl.last).toBeUndefined();
    xterm.open(document.createElement("div"));

    expect(lastTerminal().addons).toContain(mocks.FakeWebgl.last);
  });

  it("gives the WebGL context back when hidden and takes a new one when shown again", () => {
    const xterm = createXterm();
    xterm.open(document.createElement("div"));
    xterm.setWebgl(true);
    const first = mocks.FakeWebgl.last;

    xterm.setWebgl(false);
    expect(first?.dispose).toHaveBeenCalledTimes(1);

    xterm.setWebgl(true);
    expect(mocks.FakeWebgl.last).not.toBe(first);
  });

  it("drops WebGL on context loss and can load it again on the next show", () => {
    const xterm = createXterm();
    xterm.open(document.createElement("div"));
    xterm.setWebgl(true);
    const lost = mocks.FakeWebgl.last;

    lost?.contextLossListener?.();
    expect(lost?.dispose).toHaveBeenCalledTimes(1);
    xterm.setWebgl(false);
    expect(lost?.dispose).toHaveBeenCalledTimes(1);
    xterm.setWebgl(true);
    expect(mocks.FakeWebgl.last).not.toBe(lost);
  });

  it("keeps the default renderer when WebGL cannot load", () => {
    mocks.FakeWebgl.failToLoad = true;
    const xterm = createXterm();
    xterm.open(document.createElement("div"));

    expect(() => {
      xterm.setWebgl(true);
    }).not.toThrow();
    expect(lastTerminal().addons.some((a) => a instanceof mocks.FakeWebgl)).toBe(false);
  });

  it("forwards fit, focus, write, input and the key handler to xterm", () => {
    const xterm = createXterm();
    const term = lastTerminal();
    const fit = term.addons.find((a) => a instanceof mocks.FakeFit);
    const handler = () => true;
    const onInput = vi.fn();

    xterm.fit();
    xterm.focus();
    const parsed = vi.fn();
    xterm.write(new Uint8Array([104, 105]), parsed);
    xterm.onData(onInput);
    xterm.setKeyHandler(handler);

    expect(fit?.fit).toHaveBeenCalled();
    expect(term.focus).toHaveBeenCalled();
    expect(term.write).toHaveBeenCalledWith(new Uint8Array([104, 105]), parsed);
    expect(parsed).toHaveBeenCalled();
    expect(term.onData).toHaveBeenCalledWith(onInput);
    expect(term.attachCustomKeyEventHandler).toHaveBeenCalledWith(handler);
    expect(xterm.cols).toBe(80);
    expect(xterm.rows).toBe(24);
  });

  it("starts with the given appearance: font, size, cursor, scrollback and theme", () => {
    const appearance: TerminalAppearance = {
      ...DEFAULT_APPEARANCE,
      fontFamily: "Iosevka Term",
      fontSize: 16,
      cursorStyle: "bar",
      cursorBlink: false,
      scrollback: 500,
      theme: { ...DEFAULT_APPEARANCE.theme, name: "x", background: "#282a36", palette: { 1: "#ff5555", 17: "#00005f" } },
    };
    createXterm(appearance);

    const options = lastTerminal().options;
    expect(options).toMatchObject({
      // A font that may not be installed falls back to a monospace one.
      fontFamily: "Iosevka Term, monospace",
      fontSize: 16,
      cursorStyle: "bar",
      cursorBlink: false,
      scrollback: 500,
    });
    expect(options.theme).toMatchObject({ background: "#282a36", red: "#ff5555", foreground: "#fafafa" });
    const extended = (options.theme as { extendedAnsi?: string[] }).extendedAnsi;
    expect(extended?.[1]).toBe("#00005f");
    expect(extended?.[0]).toBe("#000000");
    expect(extended?.[239]).toBe("#eeeeee");
  });

  it("changes the appearance of a live terminal", () => {
    const xterm = createXterm();
    xterm.setAppearance({ ...DEFAULT_APPEARANCE, fontSize: 20, cursorStyle: "underline" });

    expect(lastTerminal().options).toMatchObject({ fontSize: 20, cursorStyle: "underline" });
  });

  it("follows the page's color scheme while open, with the same xterm and its latest appearance (S19)", () => {
    const xterm = createXterm();
    const term = lastTerminal();
    xterm.setAppearance({ ...DEFAULT_APPEARANCE, fontSize: 20, theme: { ...DEFAULT_APPEARANCE.theme, palette: { 1: "#ff5555" } } });

    showColorScheme("light");
    expect(lastTerminal()).toBe(term);
    expect(term.options).toMatchObject({ fontSize: 20, theme: { background: "#ffffff", foreground: "#0a0a0a", red: "#ff5555" } });

    showColorScheme("dark");
    expect(term.options.theme).toMatchObject({ background: "#0a0a0a", red: "#ff5555" });

    xterm.dispose();
    showColorScheme("light");
    expect(term.options.theme).toMatchObject({ background: "#0a0a0a" });
  });

  it("keeps text that reads on a background set by the user when the page changes (S22)", () => {
    const xterm = createXterm({ ...DEFAULT_APPEARANCE, theme: { ...DEFAULT_APPEARANCE.theme, background: "#282a36" } });
    const term = lastTerminal();
    expect(term.options.theme).toMatchObject({ background: "#282a36", foreground: "#fafafa", green: "#4ade80" });

    showColorScheme("light");
    expect(term.options.theme).toMatchObject({ background: "#282a36", foreground: "#fafafa", green: "#4ade80" });

    xterm.setAppearance(DEFAULT_APPEARANCE);
    expect(term.options.theme).toMatchObject({ background: "#ffffff", foreground: "#0a0a0a" });
  });

  it("opens in the light colors on a light page", () => {
    showColorScheme("light");
    createXterm();

    expect(lastTerminal().options.theme).toMatchObject({ background: "#ffffff", foreground: "#0a0a0a" });
  });

  it("gives its selection, selects all, and reads the buffer as lines (wrapped rows joined)", () => {
    const xterm = createXterm();
    const term = lastTerminal();
    term.rows_ = [
      { text: "$ pnpm dev   ", isWrapped: false },
      { text: "Error: a very long li", isWrapped: false },
      { text: "ne that wrapped  ", isWrapped: true },
      { text: "", isWrapped: false },
    ];
    term.selection = "very long";

    expect(xterm.getSelection()).toBe("very long");
    xterm.selectAll();
    expect(term.selectAll).toHaveBeenCalled();
    expect(xterm.bufferLines("all")).toEqual(["$ pnpm dev", "Error: a very long line that wrapped"]);
  });

  it("reads from the start it marked, once what was written before is parsed; all of it once that row is gone", () => {
    const xterm = createXterm();
    const term = lastTerminal();
    term.rows_ = [{ text: "old output", isWrapped: false }];

    expect(xterm.bufferLines("mark")).toEqual(["old output"]);
    xterm.markStart();
    expect(term.write).toHaveBeenCalledWith("", expect.any(Function));
    term.rows_.push({ text: "new output", isWrapped: false });
    expect(xterm.bufferLines("mark")).toEqual(["new output"]);

    xterm.markStart();
    expect(term.markers[0]?.isDisposed).toBe(true);
    term.markers[1]?.dispose();
    expect(xterm.bufferLines("mark")).toEqual(["old output", "new output"]);
  });
});
