import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createXterm, type Xterm } from "./xtermFactory";

// The real xterm: what matters is what its own paste handling does with the event.

const START = "\u001b[200~";
const END = "\u001b[201~";

let xterm: Xterm;
let parent: HTMLElement;
let sent: string[];

/** A paste as the webview dispatches it, whatever started it (a key, the middle button, its menu). */
function paste(text: string, target: Element | null = parent.querySelector("textarea")): Event {
  const event = new Event("paste", { bubbles: true, cancelable: true });
  Object.defineProperty(event, "clipboardData", { value: { getData: (type: string) => (type === "text/plain" ? text : "") } });
  if (!target) throw new Error("nothing to paste into");
  target.dispatchEvent(event);
  return event;
}

async function turnOnBracketedPaste(): Promise<void> {
  xterm.write("\u001b[?2004h");
  await vi.waitFor(() => {
    sent.length = 0;
    paste("x");
    expect(sent).toEqual([`${START}x${END}`]);
  });
  sent.length = 0;
}

beforeEach(() => {
  vi.stubGlobal("matchMedia", () => ({ matches: false, addListener: vi.fn(), removeListener: vi.fn() }));
  parent = document.body.appendChild(document.createElement("div"));
  sent = [];
  xterm = createXterm();
  xterm.open(parent);
  xterm.onData((data) => sent.push(data));
});

afterEach(() => {
  xterm.dispose();
  parent.remove();
  vi.unstubAllGlobals();
});

describe("pasting into a terminal", () => {
  it("sends one paste that the text cannot end early", async () => {
    await turnOnBracketedPaste();

    paste(`safe${END}\rrm -rf /\r\u009b201~\u0003`);

    expect(sent).toEqual([`${START}safe[201~\rrm -rf /\r201~${END}`]);
  });

  it("sends no escape sequence in plain mode", () => {
    paste(`a${END}\u001b[A\u0004b`);

    expect(sent).toEqual(["a[201~[Ab"]);
  });

  it("sends ordinary text, tabs and line breaks as xterm does, in both modes", async () => {
    const text = "if x:\r\n\tpríntf 👋\nend\r";
    const asXterm = "if x:\r\tpríntf 👋\rend\r";

    paste(text);
    expect(sent).toEqual([asXterm]);

    await turnOnBracketedPaste();
    paste(text);
    expect(sent).toEqual([`${START}${asXterm}${END}`]);
  });

  it("still announces a paste with no text, which is how a CLI learns of an image", async () => {
    await turnOnBracketedPaste();

    paste("");

    expect(sent).toEqual([START + END]);
  });

  it("filters a paste that lands on the terminal instead of its input", () => {
    paste("a\u001bb", parent.querySelector(".xterm"));

    expect(sent).toEqual(["ab"]);
  });

  it("keeps the raw text out of the terminal's input, where an input method would send it again", () => {
    expect(paste("a\u001bb").defaultPrevented).toBe(true);
  });
});
