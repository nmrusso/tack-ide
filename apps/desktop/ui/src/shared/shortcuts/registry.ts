import type { TFunction } from "i18next";
import type { TranslationKey } from "@/shared/i18n";
import {
  keyComboLabel,
  keyComboParts,
  macKeyCombo,
  matchesKeyCombo,
  parseKeyCombo,
  type KeyCombo,
} from "./keyCombo";
import { assignKeyPlatform, keyPlatform, type KeyPlatform } from "./keyPlatform";

/**
 * Where a shortcut applies. `global`: anywhere in the app, including over the terminal (xterm lets
 * exactly these through; `Ctrl+C`, `Ctrl+D`… stay in the terminal), so it may only be a combination
 * shells and agent CLIs leave free: `Ctrl+Shift+<key>`, `Alt+<digit>`, `Ctrl+Tab` or a function key
 * (TECHNICAL.md §5, "Rule for global shortcuts"). `panel`: the files tree or editor has focus.
 * `editor`: the code editor (or Markdown viewer) has focus. `tree`: the file tree has focus (so `F2`
 * on a session tab still renames the session). `diff`: the diff view has focus. `inbox`: the inbox
 * panel's list has focus (never one of its text fields). `assist`: the code assistant's prompt or
 * result in the editor has focus (or the editor, while one is open). `preview`: the preview pane's toolbar has
 * focus (keys pressed in the page itself never reach the app, except global ones). `document`: a
 * document's read-only pane has focus. Scoped shortcuts may use plain `Ctrl+<key>`
 * (or a bare key, in the inbox): they never apply while the terminal has focus.
 */
export type ShortcutScope = "global" | "panel" | "editor" | "tree" | "diff" | "inbox" | "assist" | "preview" | "document";

const SESSION_SLOTS = [1, 2, 3, 4, 5, 6, 7, 8, 9] as const;
type SessionSlot = (typeof SESSION_SLOTS)[number];

/** The "Go to session N" shortcut of the session at `index` (from 0), or `null` past the ninth. */
export function sessionSlotShortcut(index: number): ShortcutId | null {
  const slot = SESSION_SLOTS.find((n) => n === index + 1);
  return slot === undefined ? null : `session.goTo${slot}`;
}

export type ShortcutId =
  | "project.open"
  | "session.new"
  | "session.close"
  | `session.goTo${SessionSlot}`
  | "session.next"
  | "session.previous"
  | "session.nextWaiting"
  | "session.rename"
  | "pane.splitRight"
  | "pane.splitDown"
  | "pane.focusLeft"
  | "pane.focusRight"
  | "pane.focusUp"
  | "pane.focusDown"
  | "pane.close"
  | "pane.maximize"
  | "palette.open"
  | "files.toggle"
  | "panel.toggleRight"
  | "files.findByName"
  | "plans.index"
  | "editor.save"
  // M5a files: tree and Markdown viewer.
  | "files.newFile"
  | "files.newFolder"
  | "files.rename"
  | "files.delete"
  | "files.duplicate"
  | "markdown.toggleSource"
  // M6 language: LSP navigation in the editor.
  | "editor.goToDefinition"
  | "editor.findReferences"
  | "editor.closeReferences"
  | "terminal.focus"
  | "terminal.copy"
  | "shortcuts.sheet"
  // M8 settings.
  | "settings.open"
  // Interface size.
  | "view.zoomIn"
  | "view.zoomOut"
  | "view.zoomReset"
  | "diff.nextHunk"
  | "diff.previousHunk"
  // M11 reviews: comments in the diff.
  | "review.addComment"
  | "review.submitComment"
  | "review.cancelComment"
  // M10 inbox.
  | "inbox.open"
  | "inbox.next"
  | "inbox.previous"
  | "inbox.allow"
  | "inbox.deny"
  | "inbox.openSession"
  // M16 assist: the code assistant in the editor.
  | "assist.open"
  | "assist.send"
  | "assist.accept"
  | "assist.dismiss"
  // Resources: CPU and memory per session.
  | "resources.open"
  // M17 runs: run the context's program, see its page, mark it.
  | "run.start"
  | "run.stop"
  | "preview.open"
  | "preview.elementMode"
  | "preview.stopPicking"
  // Documents of a session: the tab, and the images of its list one after another.
  | "documents.show"
  | "document.previousImage"
  | "document.nextImage";

export interface Shortcut {
  /** Stable action id: what user overrides (Settings → Keyboard) are keyed by. */
  id: ShortcutId;
  /**
   * Default bindings on Linux; the first one is the one shown in hints, none when the action has no
   * keys there. `defaultBindings` gives this platform's, `effectiveBindings` what to match.
   */
  defaults: readonly KeyCombo[];
  /** Default bindings on macOS: the Linux ones in the Mac's form (`macKeyCombo`), unless named. */
  macDefaults: readonly KeyCombo[];
  labelKey: TranslationKey;
  /** Interpolation values for `labelKey`. */
  labelValues?: Readonly<Record<string, string | number>>;
  scope: ShortcutScope;
}

interface DefineOptions {
  labelValues?: Shortcut["labelValues"];
  /** The macOS defaults, where the Linux ones' Mac form would be wrong there. */
  mac?: string;
}

/** The combos of a list separated by spaces (`""`: none). */
const parseKeyCombos = (keys: string): KeyCombo[] => keys.split(" ").filter(Boolean).map(parseKeyCombo);

function define(
  id: ShortcutId,
  keys: string,
  labelKey: TranslationKey,
  scope: ShortcutScope,
  { labelValues, mac }: DefineOptions = {},
): Shortcut {
  const defaults = parseKeyCombos(keys);
  return {
    id,
    defaults,
    macDefaults: mac === undefined ? defaults.map(macKeyCombo) : parseKeyCombos(mac),
    labelKey,
    scope,
    ...(labelValues ? { labelValues } : {}),
  };
}

/** Defaults from TECHNICAL.md §5; user overrides (Settings → Keyboard) apply on top. */
export const SHORTCUTS: readonly Shortcut[] = [
  define("project.open", "Ctrl+Shift+O", "shortcuts.project.open", "global"),
  define("session.new", "Ctrl+Shift+T", "shortcuts.session.new", "global"),
  define("session.close", "Ctrl+Shift+W", "shortcuts.session.close", "global"),
  ...SESSION_SLOTS.map((n) =>
    define(`session.goTo${n}`, `Alt+${n}`, "shortcuts.session.goTo", "global", { labelValues: { index: n } }),
  ),
  define("session.next", "Ctrl+Tab", "shortcuts.session.next", "global"),
  define("session.previous", "Ctrl+Shift+Tab", "shortcuts.session.previous", "global"),
  define("session.nextWaiting", "Ctrl+Shift+J", "shortcuts.session.nextWaiting", "global"),
  define("session.rename", "F2", "shortcuts.session.rename", "global"),
  // Terminator's split keys: letters (layout-independent), and not Ctrl+Shift+- (that is Ctrl+_,
  // readline's and Claude Code's undo).
  define("pane.splitRight", "Ctrl+Shift+E", "shortcuts.pane.splitRight", "global"),
  define("pane.splitDown", "Ctrl+Shift+D", "shortcuts.pane.splitDown", "global"),
  define("pane.focusLeft", "Ctrl+Shift+Left", "shortcuts.pane.focusLeft", "global"),
  define("pane.focusRight", "Ctrl+Shift+Right", "shortcuts.pane.focusRight", "global"),
  define("pane.focusUp", "Ctrl+Shift+Up", "shortcuts.pane.focusUp", "global"),
  define("pane.focusDown", "Ctrl+Shift+Down", "shortcuts.pane.focusDown", "global"),
  define("pane.close", "Ctrl+Shift+X", "shortcuts.pane.close", "global"),
  // Maximize the focused pane (side panels and other panes step aside), or restore it.
  define("pane.maximize", "Ctrl+Shift+Enter", "shortcuts.pane.maximize", "global"),
  define("palette.open", "Ctrl+Shift+K", "shortcuts.palette.open", "global"),
  // Show or hide the side panels (the left one keeps its historical id: overrides are keyed by it).
  define("files.toggle", "Ctrl+Shift+B", "shortcuts.files.toggle", "global"),
  define("panel.toggleRight", "Ctrl+Shift+H", "shortcuts.panel.toggleRight", "global"),
  define("files.findByName", "Ctrl+Shift+P", "shortcuts.files.findByName", "global"),
  define("plans.index", "Ctrl+Shift+L", "shortcuts.plans.index", "global"),
  define("editor.save", "Ctrl+S", "shortcuts.editor.save", "editor"),
  // M5a files: tree and Markdown viewer.
  define("files.newFile", "Ctrl+N", "files.shortcuts.newFile", "tree"),
  define("files.newFolder", "Ctrl+Shift+N", "files.shortcuts.newFolder", "tree"),
  define("files.rename", "F2", "files.shortcuts.rename", "tree"),
  // Finder's Move to Trash on macOS: a Mac keyboard has no Del key.
  define("files.delete", "Del", "files.shortcuts.delete", "tree", { mac: "Cmd+Backspace" }),
  define("files.duplicate", "Ctrl+D", "files.shortcuts.duplicate", "tree"),
  define("markdown.toggleSource", "Ctrl+Shift+V", "files.shortcuts.toggleMarkdownSource", "editor"),
  // M6 language: LSP navigation in the editor.
  define("editor.goToDefinition", "F12", "language.shortcuts.goToDefinition", "editor"),
  define("editor.findReferences", "Shift+F12", "language.shortcuts.findReferences", "editor"),
  define("editor.closeReferences", "Esc", "language.shortcuts.closeReferences", "editor"),
  define("terminal.focus", "Esc", "shortcuts.terminal.focus", "panel"),
  // Copy as Linux terminal emulators do: plain Ctrl+C is the terminal's interrupt.
  define("terminal.copy", "Ctrl+Shift+C", "shortcuts.terminal.copy", "global"),
  define("shortcuts.sheet", "F1", "shortcuts.sheet.open", "global"),
  // `Ctrl+,` is the usual one, but plain `Ctrl+<key>` belongs to the terminal (§5 rule); on macOS
  // `Cmd+,` is the system's own and never reaches the terminal.
  define("settings.open", "Ctrl+Shift+,", "shortcuts.settings.open", "global", { mac: "Cmd+," }),
  // Interface size: no keys on Linux and Windows (Ctrl+Shift+- is Ctrl+_, the shell's undo). ⌘+ is a key
  // of its own on many layouts and Shift+= on others, where ⌘= is what people press.
  define("view.zoomIn", "", "shortcuts.view.zoomIn", "global", { mac: "Cmd+Plus Cmd+= Cmd+Shift+=" }),
  define("view.zoomOut", "", "shortcuts.view.zoomOut", "global", { mac: "Cmd+-" }),
  define("view.zoomReset", "", "shortcuts.view.zoomReset", "global", { mac: "Cmd+0" }),
  define("diff.nextHunk", "F7", "changes.shortcuts.nextHunk", "diff"),
  define("diff.previousHunk", "Shift+F7", "changes.shortcuts.previousHunk", "diff"),
  // M11 reviews. The diff is read-only, so plain Ctrl+M is free there (CodeMirror binds it only in editable views).
  // On macOS Cmd+M is the Window menu's Minimize; Ctrl is free there outside the terminal.
  define("review.addComment", "Ctrl+M", "reviews.shortcuts.addComment", "diff", { mac: "Ctrl+M" }),
  define("review.submitComment", "Ctrl+Enter", "reviews.shortcuts.submitComment", "diff"),
  define("review.cancelComment", "Esc", "reviews.shortcuts.cancelComment", "diff"),
  // M10 inbox: the panel opens anywhere; its keys act on the current request while its list has focus.
  // Not Ctrl+Shift+I: WebKitGTK's web inspector takes it under `tauri dev`.
  define("inbox.open", "Ctrl+Shift+A", "inbox.shortcuts.open", "global"),
  define("inbox.next", "Down", "inbox.shortcuts.next", "inbox"),
  define("inbox.previous", "Up", "inbox.shortcuts.previous", "inbox"),
  define("inbox.allow", "A", "inbox.shortcuts.allow", "inbox"),
  define("inbox.deny", "D", "inbox.shortcuts.deny", "inbox"),
  define("inbox.openSession", "Enter", "inbox.shortcuts.openSession", "inbox"),
  // M16 assist. Plain Ctrl+K is free in the editor (CodeMirror binds it only in its macOS Emacs keys);
  // the assistant's own keys apply while its prompt or result is open.
  define("assist.open", "Ctrl+K", "assist.shortcuts.open", "editor"),
  define("assist.send", "Enter", "assist.shortcuts.send", "assist"),
  define("assist.accept", "Ctrl+Enter", "assist.shortcuts.accept", "assist"),
  define("assist.dismiss", "Esc", "assist.shortcuts.dismiss", "assist"),
  // Resources: the popover with each session's CPU and memory ("M" for monitor; Ctrl+Shift+U is
  // GTK's Unicode input).
  define("resources.open", "Ctrl+Shift+M", "resources.shortcuts.open", "global"),
  // M17 runs. Function keys and Ctrl+Shift+<letter> also arrive while the preview's page has the keyboard
  // (forwarded from its native key events). Not Ctrl+Shift+U (GTK's Unicode input), B/H (side panels)
  // nor M (the resource monitor): Element mode is Ctrl+Shift+G.
  define("run.start", "F5", "runs.shortcuts.start", "global"),
  define("run.stop", "Shift+F5", "runs.shortcuts.stop", "global"),
  define("preview.open", "Ctrl+Shift+R", "runs.shortcuts.openPreview", "global"),
  define("preview.elementMode", "Ctrl+Shift+G", "runs.shortcuts.elementMode", "global"),
  define("preview.stopPicking", "Esc", "runs.shortcuts.stopPicking", "preview"),
  // Documents of a session ("S" for screenshots, the letter left that says something).
  define("documents.show", "Ctrl+Shift+S", "documents.shortcuts.show", "global"),
  define("document.previousImage", "Left", "documents.shortcuts.previousImage", "document"),
  define("document.nextImage", "Right", "documents.shortcuts.nextImage", "document"),
];

const BY_ID = new Map<ShortcutId, Shortcut>(SHORTCUTS.map((s) => [s.id, s]));

export function getShortcut(id: ShortcutId): Shortcut {
  const shortcut = BY_ID.get(id);
  if (!shortcut) throw new Error(`Unknown shortcut "${id}"`);
  return shortcut;
}

export function shortcutsByScope(scope: ShortcutScope): Shortcut[] {
  return SHORTCUTS.filter((s) => s.scope === scope);
}

/**
 * User overrides by action id, applied on top of the defaults: a list of combos replaces the
 * action's bindings, an empty list unbinds it. Settings → Keyboard (stored in the backend) feeds it.
 */
let overrides = new Map<ShortcutId, readonly KeyCombo[]>();
let version = 0;
const listeners = new Set<() => void>();

function isShortcutId(id: string): id is ShortcutId {
  return BY_ID.has(id as ShortcutId);
}

/** `text` as a combo, or `null` (with a warning) when it is not one this registry understands. */
function tryParse(id: string, text: string): KeyCombo | null {
  try {
    return parseKeyCombo(text);
  } catch {
    console.warn(`shortcut override ignored: "${text}" for ${id} is not a key combination`);
    return null;
  }
}

/**
 * Replaces the user's overrides (combos as text, e.g. `"Ctrl+Shift+E"`). Unknown ids are ignored;
 * an action whose combos do not parse keeps its defaults.
 */
export function setShortcutOverrides(next: Partial<Record<ShortcutId, readonly string[]>>): void {
  const parsed = new Map<ShortcutId, readonly KeyCombo[]>();
  for (const [id, keys] of Object.entries(next) as [string, readonly string[] | undefined][]) {
    if (!isShortcutId(id) || !keys) continue;
    const combos = keys.map((key) => tryParse(id, key));
    if (combos.every((combo) => combo !== null)) parsed.set(id, combos);
  }
  overrides = parsed;
  version += 1;
  for (const listener of listeners) listener();
}

/**
 * Applies the overrides as Settings stores them: action id → its one binding, or `null` for
 * unbound. Replaces every previous override.
 */
export function applyKeybindingOverrides(keybindings: Readonly<Partial<Record<string, string | null>>>): void {
  const next: Partial<Record<ShortcutId, readonly string[]>> = {};
  for (const [id, binding] of Object.entries(keybindings)) {
    if (!isShortcutId(id) || binding === undefined) continue;
    next[id] = binding === null ? [] : [binding];
  }
  setShortcutOverrides(next);
}

/** Back to the defaults (tests, "reset all"). */
export function resetShortcutOverrides(): void {
  setShortcutOverrides({});
}

/** Calls `listener` whenever the effective bindings change. Returns the unsubscribe function. */
export function subscribeShortcutBindings(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** Changes every time the effective bindings do (for `useSyncExternalStore`). */
export function shortcutBindingsVersion(): number {
  return version;
}

/**
 * Sets the platform whose keys the defaults and hints follow (the composition root, once at startup;
 * tests). Re-renders what shows a binding.
 */
export function setKeyPlatform(platform: KeyPlatform): void {
  if (platform === keyPlatform()) return;
  assignKeyPlatform(platform);
  version += 1;
  for (const listener of listeners) listener();
}

/** An action's default bindings on the app's platform (`Shortcut.defaults` on Linux, `macDefaults` on macOS). */
export function defaultBindings(id: ShortcutId): readonly KeyCombo[] {
  const shortcut = getShortcut(id);
  return keyPlatform() === "mac" ? shortcut.macDefaults : shortcut.defaults;
}

/** The bindings an action answers to now: the user's override, else its defaults on this platform. */
export function effectiveBindings(id: ShortcutId): readonly KeyCombo[] {
  return overrides.get(id) ?? defaultBindings(id);
}

/** The binding shown for an action (its first effective one), or `null` when it is unbound. */
export function effectiveBinding(id: ShortcutId): KeyCombo | null {
  return effectiveBindings(id)[0] ?? null;
}

/** Whether a keyboard event is one of the action's effective bindings. */
export function matchesShortcut(id: ShortcutId, event: KeyboardEvent): boolean {
  return effectiveBindings(id).some((combo) => matchesKeyCombo(combo, event));
}

/** The global shortcut a keyboard event triggers, by its effective bindings. */
export function globalShortcutFor(event: KeyboardEvent): Shortcut | undefined {
  return shortcutsByScope("global").find((shortcut) => matchesShortcut(shortcut.id, event));
}

/**
 * Whether a key event is one of the app-wide shortcuts. The terminal lets exactly these through to the
 * app; every other key (`Ctrl+C`, `Ctrl+D`, `Esc`…) stays in the terminal.
 */
export function isGlobalShortcutEvent(event: KeyboardEvent): boolean {
  return globalShortcutFor(event) !== undefined;
}

/** The shortcut of `scope` a key event is, by its effective bindings: scoped components match their own keys with it. */
export function scopedShortcutFor(scope: ShortcutScope, event: KeyboardEvent): ShortcutId | undefined {
  return shortcutsByScope(scope).find((shortcut) => matchesShortcut(shortcut.id, event))?.id;
}

/**
 * Key hint of an action's effective binding, as the platform shows it: `"Ctrl+Shift+T"` (`"⇧⌘T"` on
 * macOS), or its parts for `<kbd>` rendering; `""` / `[]` when the action is unbound.
 */
export function formatShortcut(id: ShortcutId): string;
export function formatShortcut(id: ShortcutId, options: { parts: true }): string[];
export function formatShortcut(id: ShortcutId, options?: { parts: true }): string | string[] {
  const combo = effectiveBinding(id);
  if (!combo) return options?.parts ? [] : "";
  return options?.parts ? keyComboParts(combo) : keyComboLabel(combo);
}

/** Translated label of a shortcut, with its interpolation values (`"Go to session 3"`). */
export function shortcutLabel(t: TFunction, shortcut: Shortcut): string {
  // The registry types `labelKey` as any key, so i18next cannot pair it with its values statically.
  const translate = t as (key: string, options: Readonly<Record<string, unknown>>) => string;
  return translate(shortcut.labelKey, shortcut.labelValues ?? {});
}

/**
 * Keys the terminal never gives up to the app, even with Shift: on a US layout Shift turns 2, 6, -
 * and / into @, ^, _ and ?, and with Ctrl those send NUL, RS, US (readline's and Claude Code's undo)
 * and DEL. Bindings named by the symbol itself count too.
 */
const CONTROL_CHARACTER_KEYS: ReadonlySet<string> = new Set(["2", "6", "-", "/", "@", "^", "_", "?"]);

const isFunctionKey = (key: string) => /^F\d{1,2}$/.test(key);

/**
 * What ⌘ cannot take on macOS: the Edit and app menus' keys (Undo, Redo, Cut, Copy, Paste, Select All,
 * Hide, Hide Others, Minimize, Quit: `apps/desktop/src-tauri/src/app_menu.rs`) and the system's app
 * switcher and Spotlight.
 */
const MAC_TAKEN: readonly KeyCombo[] = [
  "Cmd+Z",
  "Cmd+Shift+Z",
  "Cmd+X",
  "Cmd+C",
  "Cmd+V",
  "Cmd+A",
  "Cmd+H",
  "Cmd+Alt+H",
  "Cmd+M",
  "Cmd+Q",
  "Cmd+Tab",
  "Cmd+Shift+Tab",
  "Cmd+Space",
].map(parseKeyCombo);

/**
 * The rule for global shortcuts on macOS: a shell never gets a ⌘ key, so any ⌘ combination but the
 * menus' and the system's (`MAC_TAKEN`) is free; Ctrl+Tab (with Shift) and function keys too. Ctrl's
 * are the shell's, and Option's type characters.
 */
function isMacTerminalSafe(combo: KeyCombo): boolean {
  const { ctrl, alt, meta, key } = combo;
  if (meta) return !ctrl && !MAC_TAKEN.some((taken) => sameKeyCombo(taken, combo));
  if (ctrl) return !alt && key === "Tab";
  return !alt && isFunctionKey(key);
}

/**
 * The rule for global shortcuts (TECHNICAL.md §5): while a terminal has focus the app may only
 * claim what shells and agent CLIs leave free — `Ctrl+Shift+<key>` (not one that is a control
 * character), `Alt+<digit>`, `Ctrl+Tab`, and function keys (with Shift at most). Anything else
 * bound globally takes a key away from the terminal. On macOS: ⌘ combinations (`isMacTerminalSafe`).
 */
export function isTerminalSafeBinding(combo: KeyCombo, platform: KeyPlatform = keyPlatform()): boolean {
  if (platform === "mac") return isMacTerminalSafe(combo);
  const { ctrl, alt, shift, meta, key } = combo;
  if (meta) return false;
  if (ctrl && shift && !alt) return !CONTROL_CHARACTER_KEYS.has(key);
  if (alt && !ctrl && !shift) return /^\d$/.test(key);
  if (ctrl && !shift && !alt) return key === "Tab";
  return !ctrl && !alt && isFunctionKey(key);
}

const TERMINAL_COPY_ON_MAC = parseKeyCombo("Cmd+C");

/**
 * Whether a keydown in a terminal is the platform's own Copy, which copies the terminal's selection:
 * ⌘C on macOS. None on Linux, where plain Ctrl+C is the interrupt (Ctrl+Shift+C is `terminal.copy`).
 */
export function isTerminalCopyKey(event: KeyboardEvent): boolean {
  return keyPlatform() === "mac" && matchesKeyCombo(TERMINAL_COPY_ON_MAC, event);
}

/** Whether two combos are the same keys. */
export function sameKeyCombo(a: KeyCombo, b: KeyCombo): boolean {
  return a.key === b.key && a.ctrl === b.ctrl && a.alt === b.alt && a.shift === b.shift && a.meta === b.meta;
}

/** The other actions of `id`'s scope that `combo` already triggers (by their effective bindings). */
export function bindingConflicts(id: ShortcutId, combo: KeyCombo): ShortcutId[] {
  const { scope } = getShortcut(id);
  return shortcutsByScope(scope)
    .filter((other) => other.id !== id && effectiveBindings(other.id).some((bound) => sameKeyCombo(bound, combo)))
    .map((other) => other.id);
}

/** Every scope, in the order Settings and the `F1` sheet list them. */
export const SHORTCUT_SCOPES: readonly ShortcutScope[] = ["global", "panel", "editor", "assist", "tree", "diff", "inbox", "preview", "document"];
