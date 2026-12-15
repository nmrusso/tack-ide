import { SHORTCUTS, formatKeyCombo, parseKeyCombo, type ShortcutId } from "@/shared/shortcuts";

/** The version of the shortcuts export (Settings → Keyboard → Export). */
const EXPORT_VERSION = 1;

const KNOWN_IDS: ReadonlySet<string> = new Set(SHORTCUTS.map((shortcut) => shortcut.id));

function isKnownId(id: string): id is ShortcutId {
  return KNOWN_IDS.has(id);
}

/** The user's overrides as the JSON file Settings exports (`{ version, keybindings }`, ids sorted). */
export function exportKeybindings(keybindings: Readonly<Partial<Record<string, string | null>>>): string {
  const sorted = Object.fromEntries(
    Object.entries(keybindings)
      .filter((entry): entry is [string, string | null] => entry[1] !== undefined)
      .sort(([a], [b]) => a.localeCompare(b)),
  );
  return JSON.stringify({ version: EXPORT_VERSION, keybindings: sorted }, null, 2);
}

export type KeybindingsImport =
  | { ok: true; keybindings: Partial<Record<ShortcutId, string | null>>; skipped: string[] }
  | { ok: false };

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** A binding as stored: the combo normalized (`ctrl+shift+k` → `Ctrl+Shift+K`), `null` unbound, `undefined` if invalid. */
function normalizedBinding(value: unknown): string | null | undefined {
  if (value === null) return null;
  if (typeof value !== "string") return undefined;
  try {
    return formatKeyCombo(parseKeyCombo(value));
  } catch {
    return undefined;
  }
}

/**
 * Reads a shortcuts export (or a bare `{ actionId: binding | null }` map). Unknown actions are
 * skipped (and listed); anything else that is not a binding makes the whole file invalid.
 */
export function parseKeybindingsImport(text: string): KeybindingsImport {
  let data: unknown;
  try {
    data = JSON.parse(text);
  } catch {
    return { ok: false };
  }
  if (!isRecord(data)) return { ok: false };
  let map: unknown = data;
  if ("version" in data || "keybindings" in data) {
    if (data.version !== EXPORT_VERSION) return { ok: false };
    map = data.keybindings;
  }
  if (!isRecord(map)) return { ok: false };

  const keybindings: Partial<Record<ShortcutId, string | null>> = {};
  const skipped: string[] = [];
  for (const [id, value] of Object.entries(map)) {
    const binding = normalizedBinding(value);
    if (binding === undefined) return { ok: false };
    if (isKnownId(id)) keybindings[id] = binding;
    else skipped.push(id);
  }
  return { ok: true, keybindings, skipped };
}
