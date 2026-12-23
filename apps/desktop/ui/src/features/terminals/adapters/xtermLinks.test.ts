import { Terminal, type ILink, type ILinkProvider } from "@xterm/xterm";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createXterm, type Xterm } from "./xtermFactory";

// The real xterm: what matters is what its buffer holds once a terminal or a CLI cut a path.

let xterm: Xterm;
let provider: ILinkProvider | undefined;
let parent: HTMLElement;

const written = (text: string) => new Promise<void>((done) => { xterm.write(text, done); });

/** What a hover on row `y` (from 1) finds. */
function hover(y: number): ILink[] {
  let found: ILink[] | undefined;
  provider?.provideLinks(y, (links) => { found = links; });
  return found ?? [];
}

beforeEach(() => {
  vi.stubGlobal("matchMedia", () => ({ matches: false, addListener: vi.fn(), removeListener: vi.fn() }));
  const register = vi.spyOn(Terminal.prototype, "registerLinkProvider");
  parent = document.body.appendChild(document.createElement("div"));
  xterm = createXterm();
  xterm.open(parent);
  provider = register.mock.lastCall?.[0];
});

afterEach(() => {
  xterm.dispose();
  parent.remove();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("a path printed in the terminal (D10)", () => {
  const path = "/tmp/acme/screenshots-of-the-checkout/2026-12-22/desktop-light/the-cart-with-three-lines.png";

  it("is one link over the rows the terminal wrapped it in, and a click on any of them says it whole", async () => {
    await written(`画像 ${path}:3 ok\r\n`);
    const range = { start: { x: 6, y: 1 }, end: { x: 5 + `${path}:3`.length - 80, y: 2 } };
    const opened = vi.fn();
    parent.addEventListener("terminal-file", (event) => { opened((event as CustomEvent<string>).detail); });

    for (const y of [1, 2]) {
      expect(hover(y)).toMatchObject([{ text: `${path}:3`, range }]);
      const [link] = hover(y);
      link?.activate(new MouseEvent("mouseup"), link.text);
    }
    expect(opened.mock.calls).toEqual([[`${path}:3`], [`${path}:3`]]);
    expect(hover(3)).toEqual([]);
  });

  it("is one link over the rows the CLI cut it in, colors and indent included", async () => {
    const at = 80 - "● Saved in ".length;
    await written(`● Saved in \x1b[34m${path.slice(0, at)}\x1b[0m\r\n  \x1b[34m${path.slice(at)}\x1b[0m\r\n`);

    const range = { start: { x: 12, y: 1 }, end: { x: 2 + path.length - at, y: 2 } };
    expect(hover(1)).toMatchObject([{ text: path, range }]);
    expect(hover(2)).toMatchObject([{ text: path, range }]);
  });
});
