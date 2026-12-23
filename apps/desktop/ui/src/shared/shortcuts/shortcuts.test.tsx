import { render, screen } from "@testing-library/react";
import { act } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { i18n } from "@/shared/i18n";
import {
  SHORTCUTS,
  formatKeyCombo,
  formatShortcut,
  getShortcut,
  isGlobalShortcutEvent,
  KeyHint,
  matchesKeyCombo,
  parseKeyCombo,
  scopedShortcutFor,
  shortcutLabel,
  effectiveBinding,
  matchesShortcut,
  resetShortcutOverrides,
  setShortcutOverrides,
  shortcutsByScope,
  applyKeybindingOverrides,
  bindingConflicts,
  isTerminalSafeBinding,
  keyComboFromEvent,
} from "./index";

afterEach(() => {
  resetShortcutOverrides();
});

describe("shortcut registry", () => {
  it("seeds every shortcut of the §5 table", () => {
    const expected: Record<string, string> = {
      "project.open": "Ctrl+Shift+O",
      "session.new": "Ctrl+Shift+T",
      "session.close": "Ctrl+Shift+W",
      "session.goTo1": "Alt+1",
      "session.goTo9": "Alt+9",
      "session.next": "Ctrl+Tab",
      "session.previous": "Ctrl+Shift+Tab",
      "session.nextWaiting": "Ctrl+Shift+J",
      "session.rename": "F2",
      "palette.open": "Ctrl+Shift+K",
      "files.toggle": "Ctrl+Shift+B",
      "panel.toggleRight": "Ctrl+Shift+H",
      "files.findByName": "Ctrl+Shift+P",
      "plans.index": "Ctrl+Shift+L",
      "editor.save": "Ctrl+S",
      "terminal.focus": "Esc",
      "shortcuts.sheet": "F1",
      "pane.splitRight": "Ctrl+Shift+E",
      "pane.splitDown": "Ctrl+Shift+D",
      "pane.focusLeft": "Ctrl+Shift+←",
      "pane.focusRight": "Ctrl+Shift+→",
      "pane.focusUp": "Ctrl+Shift+↑",
      "pane.focusDown": "Ctrl+Shift+↓",
      "pane.close": "Ctrl+Shift+X",
      "files.newFile": "Ctrl+N",
      "files.newFolder": "Ctrl+Shift+N",
      "files.rename": "F2",
      "files.delete": "Del",
      "files.duplicate": "Ctrl+D",
      "markdown.toggleSource": "Ctrl+Shift+V",
      "editor.goToDefinition": "F12",
      "editor.findReferences": "Shift+F12",
      "editor.closeReferences": "Esc",
      "diff.nextHunk": "F7",
      "diff.previousHunk": "Shift+F7",
      "settings.open": "Ctrl+Shift+,",
      "inbox.open": "Ctrl+Shift+A",
      "inbox.next": "↓",
      "inbox.previous": "↑",
      "inbox.allow": "A",
      "inbox.deny": "D",
      "inbox.openSession": "Enter",
      "resources.open": "Ctrl+Shift+M",
      "terminal.copy": "Ctrl+Shift+C",
      "run.start": "F5",
      "run.stop": "Shift+F5",
      "preview.open": "Ctrl+Shift+R",
      "preview.elementMode": "Ctrl+Shift+G",
      "preview.stopPicking": "Esc",
      "documents.show": "Ctrl+Shift+S",
      "document.previousImage": "←",
      "document.nextImage": "→",
    };
    for (const [id, keys] of Object.entries(expected)) {
      expect(formatShortcut(id as Parameters<typeof formatShortcut>[0])).toBe(keys);
    }
  });

  it("never claims a plain Ctrl+<letter|digit|symbol> globally: those belong to the terminal", () => {
    const plainCtrl = shortcutsByScope("global").flatMap((shortcut) =>
      shortcut.defaults
        .filter((k) => k.ctrl && !k.shift && !k.alt && !k.meta && k.key.length === 1)
        .map((k) => `${shortcut.id}: ${formatKeyCombo(k)}`),
    );
    expect(plainCtrl).toEqual([]);
  });

  it("only uses the combinations terminals leave free for global shortcuts (§5 rule)", () => {
    const offenders = shortcutsByScope("global").flatMap((shortcut) =>
      shortcut.defaults.filter((k) => !isTerminalSafeBinding(k)).map((k) => `${shortcut.id}: ${formatKeyCombo(k)}`),
    );
    expect(offenders).toEqual([]);
  });

  it("checks the §5 rule for any binding: what a terminal leaves free, and nothing else", () => {
    for (const keys of ["Ctrl+Shift+K", "Alt+3", "Ctrl+Tab", "Ctrl+Shift+Tab", "F1", "Shift+F7", "Ctrl+Shift+,"]) {
      expect(isTerminalSafeBinding(parseKeyCombo(keys)), keys).toBe(true);
    }
    for (const keys of ["Ctrl+C", "Ctrl+D", "Ctrl+K", "Ctrl+,", "Esc", "A", "Alt+X", "Meta+K", "Ctrl+Alt+K", "Ctrl+F5"]) {
      expect(isTerminalSafeBinding(parseKeyCombo(keys)), keys).toBe(false);
    }
  });

  it("never claims a Ctrl+Shift combination the terminal reads as a control character (Ctrl+@, Ctrl+^, Ctrl+_, Ctrl+?)", () => {
    for (const keys of ["Ctrl+Shift+2", "Ctrl+Shift+6", "Ctrl+Shift+-", "Ctrl+Shift+/", "Ctrl+Shift+_"]) {
      expect(isTerminalSafeBinding(parseKeyCombo(keys)), keys).toBe(false);
    }
  });

  it("leaves Ctrl+Shift+I to the web inspector (WebKitGTK binds it under tauri dev)", () => {
    const inspector = new KeyboardEvent("keydown", { key: "I", code: "KeyI", ctrlKey: true, shiftKey: true });
    expect(isGlobalShortcutEvent(inspector)).toBe(false);
  });

  it("has unique ids and no two shortcuts with the same keys in the same scope", () => {
    const ids = SHORTCUTS.map((s) => s.id);
    expect(new Set(ids).size).toBe(ids.length);

    const bindings = SHORTCUTS.flatMap((s) => s.defaults.map((k) => `${s.scope}:${formatKeyCombo(k)}`));
    expect(new Set(bindings).size).toBe(bindings.length);
  });

  it("looks a shortcut up by id", () => {
    const shortcut = getShortcut("session.new");
    expect(shortcut.scope).toBe("global");
    expect(shortcut.labelKey).toBe("shortcuts.session.new");
  });

  it("groups shortcuts by scope", () => {
    expect(shortcutsByScope("editor").map((s) => s.id)).toEqual([
      "editor.save",
      "markdown.toggleSource",
      "editor.goToDefinition",
      "editor.findReferences",
      "editor.closeReferences",
      "assist.open",
    ]);
    expect(shortcutsByScope("assist").map((s) => s.id)).toEqual(["assist.send", "assist.accept", "assist.dismiss"]);
    expect(shortcutsByScope("diff").map((s) => s.id)).toEqual([
      "diff.nextHunk",
      "diff.previousHunk",
      "review.addComment",
      "review.submitComment",
      "review.cancelComment",
    ]);
    expect(shortcutsByScope("inbox").map((s) => s.id)).toEqual([
      "inbox.next",
      "inbox.previous",
      "inbox.allow",
      "inbox.deny",
      "inbox.openSession",
    ]);
    expect(shortcutsByScope("tree").map((s) => s.id)).toEqual([
      "files.newFile",
      "files.newFolder",
      "files.rename",
      "files.delete",
      "files.duplicate",
    ]);
  });

  it("opens the code assistant with Ctrl+K in the editor only: the terminal keeps it (readline's kill-line)", () => {
    const ctrlK = new KeyboardEvent("keydown", { key: "k", code: "KeyK", ctrlKey: true });
    expect(scopedShortcutFor("editor", ctrlK)).toBe("assist.open");
    expect(isGlobalShortcutEvent(ctrlK)).toBe(false);
    expect(formatShortcut("assist.open")).toBe("Ctrl+K");
  });

  it("matches a key event to the shortcut of a scope, and only that scope", () => {
    const ctrlD = new KeyboardEvent("keydown", { key: "d", ctrlKey: true });
    expect(scopedShortcutFor("tree", ctrlD)).toBe("files.duplicate");
    expect(scopedShortcutFor("editor", ctrlD)).toBeUndefined();
    expect(scopedShortcutFor("tree", new KeyboardEvent("keydown", { key: "Delete" }))).toBe("files.delete");
    expect(scopedShortcutFor("tree", new KeyboardEvent("keydown", { key: "F2" }))).toBe("files.rename");
    expect(scopedShortcutFor("editor", new KeyboardEvent("keydown", { key: "V", ctrlKey: true, shiftKey: true }))).toBe(
      "markdown.toggleSource",
    );
  });

  it("keeps the tree's keys inside the tree: none of them leaves the terminal except F2 (session rename)", () => {
    for (const shortcut of shortcutsByScope("tree")) {
      for (const combo of shortcut.defaults) {
        const event = new KeyboardEvent("keydown", {
          key: combo.key === "Del" ? "Delete" : combo.key,
          ctrlKey: combo.ctrl,
          shiftKey: combo.shift,
          altKey: combo.alt,
        });
        expect(isGlobalShortcutEvent(event), shortcut.id).toBe(shortcut.id === "files.rename");
      }
    }
  });

  it("has a translated label for every shortcut in en and es", async () => {
    for (const lng of ["en", "es"] as const) {
      await i18n.changeLanguage(lng);
      for (const shortcut of SHORTCUTS) {
        const label = shortcutLabel(i18n.t, shortcut);
        expect(label, `${lng}:${shortcut.id}`).not.toBe(shortcut.labelKey);
        expect(label).not.toMatch(/{{/);
      }
    }
    expect(shortcutLabel(i18n.t, getShortcut("session.goTo3"))).toBe("Ir a la sesión 3");
  });
});

describe("key combos", () => {
  it("parses modifiers in any order and normalizes the key", () => {
    expect(parseKeyCombo("shift+ctrl+tab")).toEqual({
      key: "Tab",
      ctrl: true,
      shift: true,
      alt: false,
      meta: false,
    });
    expect(parseKeyCombo("Escape").key).toBe("Esc");
    expect(parseKeyCombo("Ctrl+k").key).toBe("K");
  });

  it("formats modifiers in a fixed order", () => {
    expect(formatKeyCombo(parseKeyCombo("Shift+Alt+Ctrl+P"))).toBe("Ctrl+Alt+Shift+P");
  });

  it("returns the hint as separate parts for <kbd> rendering", () => {
    expect(formatShortcut("session.previous", { parts: true })).toEqual(["Ctrl", "Shift", "Tab"]);
  });

  it("rejects malformed combos", () => {
    expect(() => parseKeyCombo("Ctrl+")).toThrow();
    expect(() => parseKeyCombo("Ctrl+Hyper+K")).toThrow();
  });
});

describe("recording a combination", () => {
  const press = (init: KeyboardEventInit) => keyComboFromEvent(new KeyboardEvent("keydown", init));

  it("turns a keydown into the combo it is, by physical key for letters and digits", () => {
    expect(formatKeyCombo(press({ key: "У", code: "KeyE", ctrlKey: true, shiftKey: true }) ?? parseKeyCombo("A"))).toBe(
      "Ctrl+Shift+E",
    );
    expect(press({ key: "&", code: "Digit1", altKey: true })).toEqual(parseKeyCombo("Alt+1"));
    expect(press({ key: "<", code: "Comma", ctrlKey: true, shiftKey: true })).toEqual(parseKeyCombo("Ctrl+Shift+,"));
    expect(press({ key: "F5" })).toEqual(parseKeyCombo("F5"));
    expect(press({ key: "Escape" })).toEqual(parseKeyCombo("Esc"));
    expect(press({ key: "ArrowLeft", ctrlKey: true, shiftKey: true })).toEqual(parseKeyCombo("Ctrl+Shift+Left"));
  });

  it("ignores a modifier alone and keys a binding cannot name", () => {
    expect(press({ key: "Control", ctrlKey: true })).toBeNull();
    expect(press({ key: "Shift", shiftKey: true })).toBeNull();
    expect(press({ key: "Home" })).toBeNull();
  });

  it("names the + key Plus where it is a key of its own, and = where Shift makes it", () => {
    const plus = press({ key: "+", ctrlKey: true });
    expect(plus).toEqual(parseKeyCombo("Ctrl+Plus"));
    if (plus) expect(formatKeyCombo(plus)).toBe("Ctrl+Plus");
    expect(press({ key: "+", ctrlKey: true, shiftKey: true })).toEqual(parseKeyCombo("Ctrl+Shift+="));
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Plus"), new KeyboardEvent("keydown", { key: "+", ctrlKey: true }))).toBe(true);
  });

  it("records combos that read back the same", () => {
    const combo = press({ key: "K", code: "KeyK", ctrlKey: true, shiftKey: true });
    expect(combo).not.toBeNull();
    if (combo) expect(parseKeyCombo(formatKeyCombo(combo))).toEqual(combo);
  });
});

describe("matching keyboard events", () => {
  const keydown = (key: string, mods: Partial<Record<"ctrlKey" | "altKey" | "shiftKey" | "metaKey", boolean>> = {}) =>
    new KeyboardEvent("keydown", { key, ...mods });

  it("matches a combo against a keyboard event, modifiers exact", () => {
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+T"), keydown("t", { ctrlKey: true }))).toBe(true);
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+T"), keydown("t", { ctrlKey: true, shiftKey: true }))).toBe(false);
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Shift+Tab"), keydown("Tab", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(matchesKeyCombo(parseKeyCombo("Esc"), keydown("Escape"))).toBe(true);
    expect(matchesKeyCombo(parseKeyCombo("F2"), keydown("F2"))).toBe(true);
  });

  it("matches arrows and the symbols Shift changes (Ctrl+Shift+\\ arrives as |, Ctrl+Shift+- as _)", () => {
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Shift+Left"), keydown("ArrowLeft", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Shift+Down"), keydown("ArrowUp", { ctrlKey: true, shiftKey: true }))).toBe(false);
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Shift+\\"), keydown("|", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Shift+\\"), keydown("\\", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Shift+-"), keydown("_", { ctrlKey: true, shiftKey: true }))).toBe(true);
    // Without Shift the shifted symbol is a different key.
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+-"), keydown("_", { ctrlKey: true }))).toBe(false);
  });

  it("matches letters and digits by physical key, so any layout works", () => {
    const withCode = (key: string, code: string, mods: KeyboardEventInit) =>
      new KeyboardEvent("keydown", { key, code, ...mods });
    // AZERTY: the 1 key types "&"; Cyrillic: the E key types "У".
    expect(matchesKeyCombo(parseKeyCombo("Alt+1"), withCode("&", "Digit1", { altKey: true }))).toBe(true);
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Shift+E"), withCode("У", "KeyE", { ctrlKey: true, shiftKey: true }))).toBe(true);
    // The character alone does not count when the physical key is another one.
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Shift+E"), withCode("E", "KeyD", { ctrlKey: true, shiftKey: true }))).toBe(false);
    // Other keys still match by character.
    expect(matchesKeyCombo(parseKeyCombo("Ctrl+Shift+Tab"), withCode("Tab", "Tab", { ctrlKey: true, shiftKey: true }))).toBe(true);
  });

  it("lets only global shortcuts out of the terminal; readline/CLI keys and scoped ones stay in it", () => {
    expect(isGlobalShortcutEvent(keydown("T", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(isGlobalShortcutEvent(keydown("3", { altKey: true }))).toBe(true);
    expect(isGlobalShortcutEvent(keydown("Tab", { ctrlKey: true }))).toBe(true);
    expect(isGlobalShortcutEvent(keydown("F1"))).toBe(true);
    expect(isGlobalShortcutEvent(keydown("F2"))).toBe(true);
    for (const key of ["a", "b", "c", "d", "e", "j", "k", "l", "n", "o", "p", "r", "s", "t", "u", "w", "1", "/"]) {
      expect(isGlobalShortcutEvent(keydown(key, { ctrlKey: true })), `Ctrl+${key}`).toBe(false);
    }
    expect(isGlobalShortcutEvent(keydown("V", { ctrlKey: true, shiftKey: true }))).toBe(false);
    expect(isGlobalShortcutEvent(keydown("Escape"))).toBe(false);
    // Diff hunk navigation is scoped to the diff view: F7 typed in the terminal stays there.
    expect(isGlobalShortcutEvent(keydown("F7"))).toBe(false);
    expect(isGlobalShortcutEvent(keydown("F7", { shiftKey: true }))).toBe(false);
    expect(isGlobalShortcutEvent(keydown("a"))).toBe(false);
  });
});

describe("user overrides", () => {
  const keydown = (key: string, mods: KeyboardEventInit = {}) => new KeyboardEvent("keydown", { key, ...mods });

  it("applies the overrides Settings stores: a binding replaces the default, null unbinds, unknown ids are ignored", () => {
    applyKeybindingOverrides({ "palette.open": "Ctrl+Shift+Y", "pane.close": null, "nope.unknown": "F3" });

    expect(formatShortcut("palette.open")).toBe("Ctrl+Shift+Y");
    expect(formatShortcut("pane.close")).toBe("");
    expect(formatShortcut("session.new")).toBe("Ctrl+Shift+T");
  });

  it("keeps an action's default when its stored binding is not a combination it understands", () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    applyKeybindingOverrides({ "palette.open": "Ctrl+Hyper+K" });

    expect(formatShortcut("palette.open")).toBe("Ctrl+Shift+K");
  });

  it("finds the other actions of the same scope a combination is already bound to", () => {
    expect(bindingConflicts("palette.open", parseKeyCombo("Ctrl+Shift+T"))).toEqual(["session.new"]);
    // F2 renames a session (global) and a file (tree): different scopes do not conflict.
    expect(bindingConflicts("session.rename", parseKeyCombo("F2"))).toEqual([]);
    expect(bindingConflicts("palette.open", parseKeyCombo("Ctrl+Shift+K"))).toEqual([]);

    setShortcutOverrides({ "session.new": ["Ctrl+Shift+Y"] });
    expect(bindingConflicts("palette.open", parseKeyCombo("Ctrl+Shift+T"))).toEqual([]);
    expect(bindingConflicts("palette.open", parseKeyCombo("Ctrl+Shift+Y"))).toEqual(["session.new"]);
  });

  it("opens Settings with Ctrl+Shift+, (Shift turns the comma into <)", () => {
    expect(isGlobalShortcutEvent(keydown("<", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(isGlobalShortcutEvent(keydown(",", { ctrlKey: true }))).toBe(false);
  });

  it("an override replaces the default binding: matching, the terminal passthrough and the hint follow it", () => {
    setShortcutOverrides({ "pane.splitRight": ["Ctrl+Shift+Y"] });

    expect(formatShortcut("pane.splitRight")).toBe("Ctrl+Shift+Y");
    expect(effectiveBinding("pane.splitRight")).toMatchObject({ key: "Y", ctrl: true, shift: true });
    expect(matchesShortcut("pane.splitRight", keydown("Y", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(isGlobalShortcutEvent(keydown("Y", { ctrlKey: true, shiftKey: true }))).toBe(true);
    expect(isGlobalShortcutEvent(keydown("E", { ctrlKey: true, shiftKey: true }))).toBe(false);
  });

  it("an empty override unbinds the action: no hint, and its keys stay in the terminal", () => {
    setShortcutOverrides({ "pane.close": [] });

    expect(formatShortcut("pane.close")).toBe("");
    expect(formatShortcut("pane.close", { parts: true })).toEqual([]);
    expect(isGlobalShortcutEvent(keydown("X", { ctrlKey: true, shiftKey: true }))).toBe(false);
  });

  it("resetting goes back to the defaults", () => {
    setShortcutOverrides({ "session.new": ["Ctrl+Shift+Y"] });
    resetShortcutOverrides();

    expect(formatShortcut("session.new")).toBe("Ctrl+Shift+T");
  });

  it("KeyHint shows the effective binding and follows changes", () => {
    render(<KeyHint shortcut="session.new" />);
    expect(screen.getByLabelText("Ctrl+Shift+T")).toBeInTheDocument();

    act(() => {
      setShortcutOverrides({ "session.new": ["Ctrl+Shift+Y"] });
    });

    expect(screen.getByLabelText("Ctrl+Shift+Y")).toBeInTheDocument();
    expect(screen.queryByLabelText("Ctrl+Shift+T")).not.toBeInTheDocument();
  });
});
