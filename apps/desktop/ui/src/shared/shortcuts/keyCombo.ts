export interface KeyCombo {
  /** Display-normalized key: `"K"`, `"Tab"`, `"F2"`, `"Esc"`, `"/"`, `"1"`. */
  key: string;
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  meta: boolean;
}

const MODIFIERS = ["ctrl", "alt", "shift", "meta"] as const;
type Modifier = (typeof MODIFIERS)[number];

const MODIFIER_LABELS: Record<Modifier, string> = {
  ctrl: "Ctrl",
  alt: "Alt",
  shift: "Shift",
  meta: "Meta",
};

const KEY_ALIASES: Record<string, string> = {
  escape: "Esc",
  esc: "Esc",
  tab: "Tab",
  enter: "Enter",
  space: "Space",
  delete: "Del",
  del: "Del",
  backspace: "Backspace",
  left: "←",
  arrowleft: "←",
  right: "→",
  arrowright: "→",
  up: "↑",
  arrowup: "↑",
  down: "↓",
  arrowdown: "↓",
};

/**
 * What Shift turns a key into on a US layout, back to the key a combo names: `Ctrl+Shift+\` arrives
 * as `key: "|"`, `Ctrl+Shift+-` as `"_"`.
 */
const SHIFTED: Record<string, string> = {
  "|": "\\",
  _: "-",
  "+": "=",
  "{": "[",
  "}": "]",
  ":": ";",
  '"': "'",
  "<": ",",
  ">": ".",
  "?": "/",
  "~": "`",
};

function isModifier(token: string): token is Modifier {
  return (MODIFIERS as readonly string[]).includes(token);
}

function normalizeKey(raw: string): string {
  const alias = KEY_ALIASES[raw.toLowerCase()];
  if (alias) return alias;
  if (/^f\d{1,2}$/i.test(raw)) return raw.toUpperCase();
  if (raw.length === 1) return raw.toUpperCase();
  throw new Error(`Unknown key "${raw}"`);
}

/** Parses `"Ctrl+Shift+Tab"` (case-insensitive, modifiers in any order). */
export function parseKeyCombo(text: string): KeyCombo {
  const tokens = text.split("+").map((t) => t.trim());
  const rawKey = tokens.pop();
  if (!rawKey) throw new Error(`Missing key in "${text}"`);

  const combo: KeyCombo = { key: normalizeKey(rawKey), ctrl: false, alt: false, shift: false, meta: false };
  for (const token of tokens) {
    const modifier = token.toLowerCase();
    if (!isModifier(modifier)) throw new Error(`Unknown modifier "${token}" in "${text}"`);
    combo[modifier] = true;
  }
  return combo;
}

/** Hint parts in a fixed order (`Ctrl`, `Alt`, `Shift`, `Meta`, key), ready for `<kbd>` elements. */
export function keyComboParts(combo: KeyCombo): string[] {
  return [...MODIFIERS.filter((m) => combo[m]).map((m) => MODIFIER_LABELS[m]), combo.key];
}

export function formatKeyCombo(combo: KeyCombo): string {
  return keyComboParts(combo).join("+");
}

/** `KeyboardEvent.key` in the combo's notation (`"t"` → `"T"`, `"Escape"` → `"Esc"`, `" "` → `"Space"`). */
function eventKey(key: string): string {
  if (key === " ") return "Space";
  const alias = KEY_ALIASES[key.toLowerCase()];
  if (alias) return alias;
  return key.length === 1 ? key.toUpperCase() : key;
}

/**
 * The physical key a letter or digit combo names (`KeyE`, `Digit1`), or `null` for other keys.
 * Letters and digits match by physical key, so they work whatever the keyboard layout (AZERTY's
 * `Alt+1` produces `&`, a Cyrillic layout's `Ctrl+Shift+E` produces `У`).
 */
function physicalCode(key: string): string | null {
  if (/^[A-Z]$/.test(key)) return `Key${key}`;
  if (/^\d$/.test(key)) return `Digit${key}`;
  return null;
}

/**
 * Whether the event's key is the combo's: letters and digits by physical key (`event.code`, when the
 * event has one); other keys by character, also when Shift changed the symbol (`|` for `\`).
 */
function sameKey(combo: KeyCombo, event: KeyboardEvent): boolean {
  const code = physicalCode(combo.key);
  if (code && event.code) return event.code === code;
  const key = eventKey(event.key);
  if (key === combo.key) return true;
  return event.shiftKey && combo.shift && SHIFTED[event.key] === combo.key;
}

/** Whether a keyboard event is exactly this combo (same key, same modifiers, no extra ones). */
export function matchesKeyCombo(combo: KeyCombo, event: KeyboardEvent): boolean {
  return (
    sameKey(combo, event) &&
    event.ctrlKey === combo.ctrl &&
    event.altKey === combo.alt &&
    event.shiftKey === combo.shift &&
    event.metaKey === combo.meta
  );
}

const MODIFIER_KEYS: ReadonlySet<string> = new Set(["Control", "Shift", "Alt", "Meta", "AltGraph", "OS", "Hyper", "Super"]);

/** The letter or digit of a physical key (`KeyE` → `E`, `Digit1` → `1`), or `null`. */
function keyOfCode(code: string): string | null {
  const match = /^(?:Key([A-Z])|Digit(\d))$/.exec(code);
  return match ? (match[1] ?? match[2] ?? null) : null;
}

/**
 * The combo a keydown is, for recording a binding (Settings → Keyboard): letters and digits by
 * physical key, a symbol Shift changed back to its key (`Ctrl+Shift+<` → `Ctrl+Shift+,`).
 * `null` for a modifier alone or a key a binding cannot name.
 */
export function keyComboFromEvent(event: KeyboardEvent): KeyCombo | null {
  if (MODIFIER_KEYS.has(event.key)) return null;
  const base = keyOfCode(event.code) ?? (event.shiftKey ? SHIFTED[event.key] : undefined) ?? eventKey(event.key);
  let key: string;
  try {
    key = normalizeKey(base);
  } catch {
    return null;
  }
  // `+` cannot be named: it separates the parts of a combo.
  if (key === "+") return null;
  return { key, ctrl: event.ctrlKey, alt: event.altKey, shift: event.shiftKey, meta: event.metaKey };
}
