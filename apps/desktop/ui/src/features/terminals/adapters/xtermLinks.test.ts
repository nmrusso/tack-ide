import { Terminal, type ILink, type ILinkProvider } from "@xterm/xterm";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createXterm, type TerminalFileHover, type Xterm } from "./xtermFactory";

// The real xterm: what matters is what its buffer holds once a terminal or a CLI cut a path.

let xterm: Xterm;
let provider: ILinkProvider | undefined;
let parent: HTMLElement;

const written = (text: string) => new Promise<void>((done) => { xterm.write(text, done); });

function screen(): HTMLElement {
  const element = parent.querySelector<HTMLElement>(".xterm-screen");
  if (!element) throw new Error("the terminal is not open");
  return element;
}

/** The mouse in the middle of a cell (from 1), in window coordinates. */
const cell = (column: number, row: number) => ({ x: column * 10 - 5, y: row * 12 - 6 });

function moveMouse(column: number, row: number): void {
  const { x, y } = cell(column, row);
  screen().dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientX: x, clientY: y }));
}

/** What the terminal says of the path under the mouse from now on, in order: a hover's detail, or "leave". */
function listenToHovers(): (TerminalFileHover | "leave")[] {
  const said: (TerminalFileHover | "leave")[] = [];
  parent.addEventListener("terminal-file-hover", (event) => { said.push((event as CustomEvent<TerminalFileHover>).detail); });
  parent.addEventListener("terminal-file-leave", () => { said.push("leave"); });
  return said;
}

/** What a hover on row `y` (from 1) finds. */
function hover(y: number): ILink[] {
  let found: ILink[] | undefined;
  provider?.provideLinks(y, (links) => { found = links; });
  return found ?? [];
}

beforeEach(() => {
  vi.stubGlobal("matchMedia", () => ({ matches: false, addListener: vi.fn(), removeListener: vi.fn() }));
  const register = vi.spyOn(Terminal.prototype, "registerLinkProvider");
  // jsdom lays nothing out: a font size to measure (cells of 10×12) and no padding let xterm place the mouse.
  vi.spyOn(HTMLElement.prototype, "offsetWidth", "get").mockReturnValue(320);
  vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockReturnValue(10);
  parent = document.body.appendChild(document.createElement("div"));
  xterm = createXterm();
  xterm.open(parent);
  screen().style.padding = "0px";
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

describe("the path under the mouse (P1, P4)", () => {
  const link = (uri: string, text: string) => `\x1b]8;;${uri}\x07${text}\x1b]8;;\x07`;

  it("is said once, and its end when the mouse moves off it or out of the terminal", async () => {
    await written("saved shots/a.png:3 ok\r\n");
    const said = listenToHovers();

    moveMouse(2, 1);
    expect(said).toEqual([]);
    moveMouse(8, 1);
    moveMouse(12, 1);
    expect(said).toEqual([{ uri: "shots/a.png:3" }]);
    moveMouse(21, 1);
    expect(said.slice(1)).toEqual(["leave"]);

    moveMouse(12, 1);
    screen().dispatchEvent(new MouseEvent("mouseleave"));
    expect(said.slice(2)).toEqual([{ uri: "shots/a.png:3" }, "leave"]);
  });

  it("is the address of a hyperlink the program wrote, not the text it shows", async () => {
    await written(`see ${link("file:///tmp/plot.png", "the plot")} ok\r\n`);
    const said = listenToHovers();

    moveMouse(6, 1);
    moveMouse(15, 1);

    expect(said).toEqual([{ uri: "file:///tmp/plot.png" }, "leave"]);
  });

  it("is the whole path from any of the rows it was cut over", async () => {
    const path = `/tmp/${"a-long-folder/".repeat(6)}a.png`;
    await written(`${path}\r\n`);
    const said = listenToHovers();

    moveMouse(3, 1);
    moveMouse(3, 2);

    expect(said).toEqual([{ uri: path }, "leave", { uri: path }]);
  });

  it("is never a web address, printed or in a hyperlink", async () => {
    await written(`https://example.com/a.png\r\n${link("https://example.com/b.png", "b.png")}\r\n`);
    const said = listenToHovers();

    for (const row of [1, 2]) {
      moveMouse(3, row);
      expect(screen().classList).toContain("xterm-cursor-pointer"); // on the link
      moveMouse(60, row);
      expect(screen().classList).not.toContain("xterm-cursor-pointer");
    }

    expect(said).toEqual([]);
  });

  it("ends and is said again at once when its row is drawn again", async () => {
    await written("shots/a.png\r\n");
    const said = listenToHovers();
    moveMouse(3, 1);
    await new Promise((done) => { requestAnimationFrame(done); }); // what was written before is drawn
    said.length = 0;

    await written("\x1b[1;1Hshots/a.png\r\n");

    await vi.waitFor(() => { expect(said).toEqual(["leave", { uri: "shots/a.png" }]); });
  });

  it("is not said to end when the terminal is disposed", async () => {
    await written("shots/a.png\r\n");
    const said = listenToHovers();
    moveMouse(3, 1);

    xterm.dispose();

    expect(said).toEqual([{ uri: "shots/a.png" }]);
  });
});
