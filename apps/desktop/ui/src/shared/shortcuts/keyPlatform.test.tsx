import { render, screen } from "@testing-library/react";
import { act } from "react";
import { afterEach, describe, expect, it } from "vitest";
import {
  SHORTCUTS,
  KeyHint,
  applyKeybindingOverrides,
  defaultBindings,
  formatKeyCombo,
  formatShortcut,
  groupShortcutsByScope,
  isGlobalShortcutEvent,
  isTerminalCopyKey,
  isTerminalSafeBinding,
  keyComboLabel,
  keyComboParts,
  keyPlatform,
  matchesShortcut,
  parseKeyCombo,
  resetShortcutOverrides,
  scopedShortcutFor,
  setKeyPlatform,
  shortcutsByScope,
  type KeyPlatform,
  type ShortcutId,
} from "./index";

afterEach(() => {
  resetShortcutOverrides();
  setKeyPlatform("pc");
});

const keydown = (key: string, init: KeyboardEventInit = {}) => new KeyboardEvent("keydown", { key, ...init });

/** The defaults of `platform`, as stored text (`"Meta+Shift+T"`), by id. */
function storedDefaults(platform: KeyPlatform, ids: readonly ShortcutId[]): Record<string, string> {
  setKeyPlatform(platform);
  return Object.fromEntries(ids.map((id) => [id, defaultBindings(id).map(formatKeyCombo).join(" ")]));
}

describe("the keys of the platform", () => {
  it("starts as Linux's and follows what the app sets once at startup", () => {
    expect(keyPlatform()).toBe("pc");
    setKeyPlatform("mac");
    expect(keyPlatform()).toBe("mac");
  });

  it("uses Cmd on macOS where Linux uses Ctrl, Cmd+<digit> for Alt+<digit>, and keeps Ctrl+Tab", () => {
    const ids: ShortcutId[] = [
      "session.new",
      "session.close",
      "session.goTo1",
      "session.goTo9",
      "session.next",
      "session.previous",
      "pane.focusLeft",
      "pane.maximize",
      "terminal.copy",
      "editor.save",
      "files.newFile",
      "files.duplicate",
      "assist.open",
      "assist.accept",
      "review.submitComment",
      "session.rename",
      "run.stop",
      "inbox.allow",
      "terminal.focus",
    ];
    expect(storedDefaults("mac", ids)).toEqual({
      "session.new": "Shift+Meta+T",
      "session.close": "Shift+Meta+W",
      "session.goTo1": "Meta+1",
      "session.goTo9": "Meta+9",
      // Cmd+Tab is the system's app switcher; Ctrl+Tab switches tabs on macOS too.
      "session.next": "Ctrl+Tab",
      "session.previous": "Ctrl+Shift+Tab",
      "pane.focusLeft": "Shift+Meta+←",
      "pane.maximize": "Shift+Meta+Enter",
      "terminal.copy": "Shift+Meta+C",
      "editor.save": "Meta+S",
      "files.newFile": "Meta+N",
      "files.duplicate": "Meta+D",
      "assist.open": "Meta+K",
      "assist.accept": "Meta+Enter",
      "review.submitComment": "Meta+Enter",
      "session.rename": "F2",
      "run.stop": "Shift+F5",
      "inbox.allow": "A",
      "terminal.focus": "Esc",
    });
    expect(storedDefaults("pc", ["session.new", "session.goTo1", "editor.save"])).toEqual({
      "session.new": "Ctrl+Shift+T",
      "session.goTo1": "Alt+1",
      "editor.save": "Ctrl+S",
    });
  });

  it("follows the Mac's own keys where the mechanical one would be wrong there", () => {
    expect(storedDefaults("mac", ["settings.open", "files.delete", "review.addComment"])).toEqual({
      // The Mac's Settings key.
      "settings.open": "Meta+,",
      // Finder's Move to Trash: a Mac keyboard has no Del key.
      "files.delete": "Meta+Backspace",
      // Cmd+M is the Window menu's Minimize; Ctrl is free outside the terminal.
      "review.addComment": "Ctrl+M",
    });
  });

  it("matches the Mac's keys on macOS and leaves Linux's Ctrl ones to the terminal there", () => {
    setKeyPlatform("mac");
    expect(matchesShortcut("session.new", keydown("t", { code: "KeyT", metaKey: true, shiftKey: true }))).toBe(true);
    expect(matchesShortcut("session.new", keydown("t", { code: "KeyT", ctrlKey: true, shiftKey: true }))).toBe(false);
    expect(isGlobalShortcutEvent(keydown("1", { code: "Digit1", metaKey: true }))).toBe(true);
    // Option+1 types a character on many Mac layouts (`¡`, `|` on a Spanish one).
    expect(isGlobalShortcutEvent(keydown("¡", { code: "Digit1", altKey: true }))).toBe(false);
    expect(isGlobalShortcutEvent(keydown("c", { code: "KeyC", ctrlKey: true }))).toBe(false);
    expect(isGlobalShortcutEvent(keydown("Tab", { code: "Tab", ctrlKey: true }))).toBe(true);
    expect(scopedShortcutFor("editor", keydown("s", { code: "KeyS", metaKey: true }))).toBe("editor.save");
    expect(scopedShortcutFor("tree", keydown("Backspace", { metaKey: true }))).toBe("files.delete");
  });

  it("keeps what the user bound, whatever the platform", () => {
    setKeyPlatform("mac");
    applyKeybindingOverrides({ "session.new": "Ctrl+Shift+Y" });
    expect(formatKeyCombo(defaultBindings("session.new")[0] ?? parseKeyCombo("A"))).toBe("Shift+Meta+T");
    expect(matchesShortcut("session.new", keydown("y", { code: "KeyY", ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(matchesShortcut("session.new", keydown("t", { code: "KeyT", metaKey: true, shiftKey: true }))).toBe(false);
  });

  it("has no two shortcuts with the same keys in the same scope on macOS", () => {
    setKeyPlatform("mac");
    const bindings = SHORTCUTS.flatMap((s) => defaultBindings(s.id).map((k) => `${s.scope}:${formatKeyCombo(k)}`));
    expect(new Set(bindings).size).toBe(bindings.length);
  });

  it("parses Cmd as Meta", () => {
    expect(parseKeyCombo("Cmd+Shift+T")).toEqual(parseKeyCombo("Meta+Shift+T"));
  });
});

describe("key hints", () => {
  it("shows the Mac's symbols on macOS, in its order (⌃ ⌥ ⇧ ⌘), with no separator", () => {
    setKeyPlatform("mac");
    expect(formatShortcut("session.new")).toBe("⇧⌘T");
    expect(formatShortcut("session.new", { parts: true })).toEqual(["⇧", "⌘", "T"]);
    expect(formatShortcut("session.goTo3")).toBe("⌘3");
    expect(formatShortcut("session.next")).toBe("⌃⇥");
    expect(formatShortcut("settings.open")).toBe("⌘,");
    expect(formatShortcut("files.delete")).toBe("⌘⌫");
    expect(formatShortcut("assist.accept")).toBe("⌘↩");
    expect(formatShortcut("terminal.focus")).toBe("⎋");
    expect(formatShortcut("run.stop")).toBe("⇧F5");
    expect(keyComboLabel(parseKeyCombo("Ctrl+Alt+Shift+Meta+K"), "mac")).toBe("⌃⌥⇧⌘K");
    expect(keyComboParts(parseKeyCombo("Alt+Del"), "mac")).toEqual(["⌥", "⌦"]);
  });

  it("keeps Linux's words", () => {
    expect(formatShortcut("session.new")).toBe("Ctrl+Shift+T");
    expect(formatShortcut("session.new", { parts: true })).toEqual(["Ctrl", "Shift", "T"]);
    expect(keyComboLabel(parseKeyCombo("Alt+Enter"), "pc")).toBe("Alt+Enter");
  });

  it("re-renders a hint when the platform is set", () => {
    render(<KeyHint shortcut="session.new" />);
    expect(screen.getByLabelText("Ctrl+Shift+T")).toBeInTheDocument();

    act(() => {
      setKeyPlatform("mac");
    });

    expect(screen.getByLabelText("⇧⌘T")).toBeInTheDocument();
  });

  it("finds a shortcut by the keys shown or as stored", () => {
    setKeyPlatform("mac");
    const found = (query: string) =>
      groupShortcutsByScope(query, (s) => s.id).flatMap((group) => group.shortcuts.map((s) => s.id));
    expect(found("⇧⌘T")).toContain("session.new");
    expect(found("shift+meta+t")).toContain("session.new");
  });
});

describe("the rule for global shortcuts on macOS", () => {
  it("lets every global default through on both platforms", () => {
    for (const platform of ["pc", "mac"] as const) {
      setKeyPlatform(platform);
      const offenders = shortcutsByScope("global").flatMap((shortcut) =>
        defaultBindings(shortcut.id)
          .filter((k) => !isTerminalSafeBinding(k))
          .map((k) => `${platform} ${shortcut.id}: ${formatKeyCombo(k)}`),
      );
      expect(offenders).toEqual([]);
    }
  });

  it("frees Cmd combinations (a shell never gets them) but not the menu's, Option's or Ctrl's", () => {
    setKeyPlatform("mac");
    for (const keys of ["Cmd+Shift+K", "Cmd+K", "Cmd+3", "Cmd+,", "Cmd+Alt+K", "Ctrl+Tab", "Ctrl+Shift+Tab", "F1", "Shift+F7"]) {
      expect(isTerminalSafeBinding(parseKeyCombo(keys)), keys).toBe(true);
    }
    // The Edit and app menus' keys, the system's app switcher, and what Option and Ctrl type in a terminal.
    const taken = ["Cmd+C", "Cmd+V", "Cmd+X", "Cmd+Z", "Cmd+Shift+Z", "Cmd+A", "Cmd+Q", "Cmd+H", "Cmd+Alt+H", "Cmd+M", "Cmd+Tab"];
    for (const keys of [...taken, "Alt+3", "Alt+X", "Ctrl+C", "Ctrl+Shift+K", "Ctrl+Cmd+F", "Esc", "A"]) {
      expect(isTerminalSafeBinding(parseKeyCombo(keys)), keys).toBe(false);
    }
  });
});

describe("copy in a terminal", () => {
  it("is Cmd+C on macOS", () => {
    setKeyPlatform("mac");
    expect(isTerminalCopyKey(keydown("c", { code: "KeyC", metaKey: true }))).toBe(true);
    expect(isTerminalCopyKey(keydown("c", { code: "KeyC", metaKey: true, shiftKey: true }))).toBe(false);
    expect(isTerminalCopyKey(keydown("c", { code: "KeyC", ctrlKey: true }))).toBe(false);
  });

  it("is never plain Ctrl+C on Linux: that is the interrupt (Ctrl+Shift+C is the registry's)", () => {
    expect(isTerminalCopyKey(keydown("c", { code: "KeyC", ctrlKey: true }))).toBe(false);
    expect(isTerminalCopyKey(keydown("c", { code: "KeyC", metaKey: true }))).toBe(false);
  });
});
