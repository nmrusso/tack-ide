import { render } from "@testing-library/react";
import { StrictMode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import * as clipboard from "@/shared/adapters/clipboard";
import { useToastsStore } from "@/shared/state/toasts";
import {
  getShortcut,
  effectiveBinding,
  isTerminalSafeBinding,
  bindingConflicts,
  resetShortcutHandlers,
  setKeyPlatform,
} from "@/shared/shortcuts";
import { attachTerminal, prepareTerminal, resetTerminalPool, setTerminalInput } from "../stores/terminalPool";
import { copyTerminalSelection, copyTerminalText } from "./terminalClipboard";
import { useTerminalCopyShortcut } from "../hooks/useTerminalCopyShortcut";
import { fakeXterms, type FakeXterm } from "../../adapters/xtermFactory.fake";
import * as api from "@/features/terminals/adapters/terminalsApi";
import { settle } from "@/shared/testing/settle";

vi.mock("@/features/terminals/adapters/terminalsApi");
vi.mock("@/shared/adapters/clipboard");
vi.mock("../../adapters/xtermFactory", async () => {
  const fake = await import("../../adapters/xtermFactory.fake");
  return { createXterm: fake.createFakeXterm };
});

function Host() {
  useTerminalCopyShortcut();
  return null;
}

/** A running terminal for `key`, shown (and focusable) in the document. */
function shownTerminal(key: string): { term: FakeXterm; focus: () => void } {
  const pending = prepareTerminal();
  pending.adopt(key, `t-${key}`);
  const host = document.createElement("div");
  document.body.appendChild(host);
  attachTerminal(key, host);
  setTerminalInput(key, "send");
  const textarea = document.createElement("textarea");
  host.querySelector(`[data-terminal-key="${key}"]`)?.appendChild(textarea);
  const term = fakeXterms.at(-1);
  if (!term) throw new Error("no xterm");
  return {
    term,
    focus: () => {
      textarea.focus();
    },
  };
}

beforeEach(() => {
  resetTerminalPool();
  resetShortcutHandlers();
  fakeXterms.length = 0;
  vi.mocked(clipboard.writeClipboardText).mockResolvedValue(undefined);
  vi.mocked(api.writeTerminal).mockResolvedValue(undefined);
  vi.mocked(api.resizeTerminal).mockResolvedValue(undefined);
});

afterEach(() => {
  document.body.innerHTML = "";
  setKeyPlatform("pc");
});

describe("copying from a terminal", () => {
  it("Ctrl+Shift+C is global, safe over the terminal and free", () => {
    const shortcut = getShortcut("terminal.copy");
    expect(shortcut.scope).toBe("global");
    const binding = effectiveBinding("terminal.copy");
    expect(binding && isTerminalSafeBinding(binding)).toBe(true);
    if (binding) expect(bindingConflicts("terminal.copy", binding)).toEqual([]);
  });

  it("Ctrl+Shift+C in a terminal copies its selection and never reaches the process; Ctrl+C still does", async () => {
    render(
      <StrictMode>
        <Host />
      </StrictMode>,
    );
    const { term, focus } = shownTerminal("run:r-1");
    focus();
    term.selection = "Error: boom";

    const passes = term.keyHandler?.(new KeyboardEvent("keydown", { key: "C", ctrlKey: true, shiftKey: true, cancelable: true }));
    await settle();

    expect(passes).toBe(false);
    expect(clipboard.writeClipboardText).toHaveBeenCalledWith("Error: boom");
    expect(term.keyHandler?.(new KeyboardEvent("keydown", { key: "c", ctrlKey: true }))).toBe(true);
  });

  describe("on macOS", () => {
    beforeEach(() => {
      setKeyPlatform("mac");
    });

    const key = (init: KeyboardEventInit) => new KeyboardEvent("keydown", { key: "c", code: "KeyC", cancelable: true, ...init });

    it("Cmd+C copies the terminal's selection, and Ctrl+C still reaches the process as the interrupt", async () => {
      render(<Host />);
      const { term, focus } = shownTerminal("s-mac");
      focus();
      term.selection = "Error: boom";

      const cmdC = key({ metaKey: true });
      const passes = term.keyHandler?.(cmdC);
      await settle();

      expect(passes).toBe(false);
      expect(cmdC.defaultPrevented).toBe(true);
      expect(clipboard.writeClipboardText).toHaveBeenCalledWith("Error: boom");
      expect(term.keyHandler?.(key({ ctrlKey: true }))).toBe(true);
    });

    it("Cmd+C with nothing selected is left to the webview (its Edit menu), and Cmd+Shift+C copies too", async () => {
      render(<Host />);
      const { term, focus } = shownTerminal("s-mac");
      focus();

      const cmdC = key({ metaKey: true });
      expect(term.keyHandler?.(cmdC)).toBe(true);
      expect(cmdC.defaultPrevented).toBe(false);

      term.selection = "ok";
      expect(term.keyHandler?.(key({ metaKey: true, shiftKey: true }))).toBe(false);
      await settle();
      expect(clipboard.writeClipboardText).toHaveBeenCalledWith("ok");
    });

    it("Cmd+V is left to the webview: its Paste reaches the terminal's paste filter", () => {
      const { term } = shownTerminal("s-mac");
      const cmdV = new KeyboardEvent("keydown", { key: "v", code: "KeyV", metaKey: true, cancelable: true });

      expect(term.keyHandler?.(cmdV)).toBe(true);
      expect(cmdV.defaultPrevented).toBe(false);
    });
  });

  it("copies nothing when nothing is selected; says so when the clipboard refuses", async () => {
    const { term } = shownTerminal("s-1");
    expect(await copyTerminalSelection("s-1")).toBe(false);
    expect(clipboard.writeClipboardText).not.toHaveBeenCalled();

    term.selection = "x";
    vi.mocked(clipboard.writeClipboardText).mockRejectedValueOnce(new Error("denied"));
    expect(await copyTerminalSelection("s-1")).toBe(false);
    expect(useToastsStore.getState().toasts.map((t) => t.message)).toEqual(["Could not copy to the clipboard."]);
  });

  it("Copy all copies every line of the scrollback", async () => {
    const pending = prepareTerminal();
    pending.adopt("run:r-2", "t-2");
    pending.write(new TextEncoder().encode("one\r\ntwo\r\n"));

    expect(await copyTerminalText("run:r-2")).toBe(true);
    expect(clipboard.writeClipboardText).toHaveBeenCalledWith("one\ntwo");
  });
});
