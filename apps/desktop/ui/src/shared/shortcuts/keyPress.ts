/** What is known of a keydown: whether it starts a press, and where that press started. */
interface KeyPress {
  starts: boolean;
  from: EventTarget | null;
}

/** The keys down now, by physical key, with where each press started. */
const held = new Map<string, EventTarget | null>();

const presses = new WeakMap<KeyboardEvent, KeyPress>();

/** The physical key, so Ctrl+Shift+A and the A left down after it are one press. */
const keyId = (event: KeyboardEvent) => event.code || event.key.toUpperCase();

/**
 * Follows which keys are down on `target`, ahead of every other listener. Returns the function that
 * stops. The shortcut dispatcher runs it; until then only the event's own repeat flag is known.
 */
export function trackKeyPresses(target: Window | HTMLElement): () => void {
  const keydown = (event: Event) => {
    if (!(event instanceof KeyboardEvent) || presses.has(event)) return;
    const id = keyId(event);
    // macOS sends no release of a key pressed with Cmd: with Cmd down, only the repeat flag
    // (reliable there) tells a held key from a new press.
    const starts = !held.has(id) || (event.metaKey && !event.repeat);
    if (starts) held.set(id, event.target);
    presses.set(event, { starts, from: held.get(id) ?? null });
  };
  const keyup = (event: Event) => {
    if (!(event instanceof KeyboardEvent)) return;
    // The keys pressed with Cmd are released by now, though their own releases never came (macOS).
    if (event.key === "Meta") held.clear();
    else held.delete(keyId(event));
  };
  // The releases of keys down when the window loses the keyboard never get here.
  const forget = () => {
    held.clear();
  };
  target.addEventListener("keydown", keydown, true);
  target.addEventListener("keyup", keyup, true);
  window.addEventListener("blur", forget);
  return () => {
    target.removeEventListener("keydown", keydown, true);
    target.removeEventListener("keyup", keyup, true);
    window.removeEventListener("blur", forget);
    forget();
  };
}

/**
 * Whether a keydown is a new press, not a key still down: for actions one press must do once. It
 * does not depend on the webview flagging repeats: a key must be released before it is fresh again.
 */
export function isFreshPress(event: KeyboardEvent): boolean {
  return !event.repeat && (presses.get(event)?.starts ?? true);
}

/** Whether a keydown repeats a key pressed while something else had the keyboard. */
export function isHeldFromElsewhere(event: KeyboardEvent): boolean {
  const press = presses.get(event);
  return event.repeat && press !== undefined && press.from !== event.target;
}
