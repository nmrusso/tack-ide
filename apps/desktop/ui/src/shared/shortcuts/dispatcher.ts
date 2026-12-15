import { isFreshPress, trackKeyPresses } from "./keyPress";
import { globalShortcutFor, type ShortcutId } from "./registry";

/** Runs a shortcut's action. Receives the keydown that triggered it (already `preventDefault`ed). */
export type ShortcutHandler = (event: KeyboardEvent) => void;

/**
 * Handlers by shortcut id. Several may register the same id (a dialog over the app, say): the latest
 * one gets the shortcut until it unregisters, then the previous one has it back.
 */
const handlers = new Map<ShortcutId, ShortcutHandler[]>();

/** Events already dispatched: the terminal dispatches before the same event bubbles to the window. */
const handled = new WeakSet<KeyboardEvent>();

/**
 * Gives `id` to `handler`. Returns the function that takes it back. Only `global` shortcuts are
 * dispatched (anywhere in the app, terminal included); scoped ones (`panel`, `editor`) belong to the
 * component that has the focus.
 */
export function registerShortcutHandler(id: ShortcutId, handler: ShortcutHandler): () => void {
  const stack = handlers.get(id) ?? [];
  stack.push(handler);
  handlers.set(id, stack);
  return () => {
    const current = handlers.get(id);
    const index = current?.lastIndexOf(handler) ?? -1;
    if (!current || index < 0) return;
    current.splice(index, 1);
    if (current.length === 0) handlers.delete(id);
  };
}

/**
 * Global shortcuts whose keys also edit text (`Ctrl+Shift+Arrow` selects by word): while a text
 * field or an editor has the keyboard they are the field's. The terminal is not a text field here.
 */
const YIELD_TO_TEXT: ReadonlySet<ShortcutId> = new Set<ShortcutId>([
  "pane.focusLeft",
  "pane.focusRight",
  "pane.focusUp",
  "pane.focusDown",
]);

/**
 * Global shortcuts that close what is active, so the next one becomes active: one press closes one,
 * however long its keys stay down.
 */
const ONCE_PER_PRESS: ReadonlySet<ShortcutId> = new Set<ShortcutId>(["session.close", "pane.close"]);

const ignorePress: ShortcutHandler = () => undefined;

/** Whether the event comes from somewhere text is edited (an input, CodeMirror, a rename field). */
function isTextEditingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.closest(".xterm, [data-terminal-key]")) return false;
  return (
    target instanceof HTMLInputElement ||
    target instanceof HTMLTextAreaElement ||
    target instanceof HTMLSelectElement ||
    target.isContentEditable ||
    target.closest("[contenteditable='true'], [contenteditable='']") !== null
  );
}

/** The handler of the global action the event's effective binding names (user overrides included). */
function handlerFor(event: KeyboardEvent): ShortcutHandler | undefined {
  const shortcut = globalShortcutFor(event);
  if (!shortcut) return undefined;
  if (YIELD_TO_TEXT.has(shortcut.id) && isTextEditingTarget(event.target)) return undefined;
  const handler = handlers.get(shortcut.id)?.at(-1);
  if (handler && ONCE_PER_PRESS.has(shortcut.id) && !isFreshPress(event)) return ignorePress;
  return handler;
}

/**
 * Runs the handler of the global shortcut a keydown matches. Returns whether it did (and then the
 * event's default is prevented). Each event runs at most once, whoever dispatches it first: the
 * terminal's key handler or the window listener. An event something already handled
 * (`defaultPrevented`: CodeMirror, a dialog, a scoped shortcut) is left alone.
 */
export function dispatchShortcut(event: KeyboardEvent): boolean {
  if (event.type !== "keydown" || handled.has(event) || event.defaultPrevented) return false;
  const handler = handlerFor(event);
  if (!handler) return false;
  handled.add(event);
  event.preventDefault();
  handler(event);
  return true;
}

/**
 * Listens for global shortcuts on `target` (the window by default), and follows which keys are down
 * (`isFreshPress`). Returns the detach function.
 */
export function attachShortcutDispatcher(target: Window | HTMLElement = window): () => void {
  const listener = (event: Event) => {
    if (event instanceof KeyboardEvent) dispatchShortcut(event);
  };
  const untrack = trackKeyPresses(target);
  target.addEventListener("keydown", listener);
  return () => {
    untrack();
    target.removeEventListener("keydown", listener);
  };
}

/** Whether someone handles `id` now (the palette lists only actions that can run). */
export function hasShortcutHandler(id: ShortcutId): boolean {
  return (handlers.get(id)?.length ?? 0) > 0;
}

/**
 * Runs `id`'s action as if its keys were pressed (the palette): its latest handler gets a synthetic
 * keydown. Returns whether anyone handled it.
 */
export function runShortcut(id: ShortcutId): boolean {
  const handler = handlers.get(id)?.at(-1);
  if (!handler) return false;
  handler(new KeyboardEvent("keydown", { cancelable: true }));
  return true;
}

/** Forgets every handler (tests). */
export function resetShortcutHandlers(): void {
  handlers.clear();
}
