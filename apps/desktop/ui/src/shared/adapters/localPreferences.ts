/**
 * App-level UI preferences kept in the webview's local storage (like the pane and panel layouts):
 * the right panel's dock per project, Appearance options, the diff's line wrapping. Each entry is
 * versioned; an entry of another version reads as nothing. What is read back is checked by the
 * caller. Every window of the app shares them (same origin).
 */

import { carryOverLegacyPreferences } from "./legacyPreferences";

const PREFIX = "tack-ide.";

interface Stored {
  version: number;
  value: unknown;
}

let carriedOver = false;

/**
 * The webview's local storage, or `null` when there is none. Its first use (at app start, before any
 * preference is read or saved, stores included) carries over the preferences of the app's old name.
 */
function storage(): Storage | null {
  try {
    if (typeof localStorage === "undefined") return null;
    if (!carriedOver) {
      carriedOver = true;
      carryOverLegacyPreferences(localStorage, PREFIX);
    }
    return localStorage;
  } catch {
    return null;
  }
}

/** The full storage key of a preference (`tack-ide.<name>`). */
export function preferenceKey(name: string): string {
  return `${PREFIX}${name}`;
}

/**
 * Reads an entry saved in an older shape at the same key (its parsed JSON): what it holds, or `null`.
 * The next save rewrites the entry in the current shape.
 */
export type LegacyReader = (stored: unknown) => unknown;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

/**
 * A saved preference as stored (unchecked), or `null` (none, unreadable, or from another version).
 * `legacy` reads an entry written before preferences shared this shape.
 */
export function loadPreference(name: string, version: number, legacy?: LegacyReader): unknown {
  const raw = storage()?.getItem(preferenceKey(name));
  if (!raw) return null;
  let stored: unknown;
  try {
    stored = JSON.parse(raw);
  } catch {
    return null;
  }
  if (isRecord(stored) && "value" in stored) {
    return stored.version === version ? (stored.value ?? null) : null;
  }
  return legacy ? (legacy(stored) ?? null) : null;
}

/** The legacy reader of an entry saved as `{ version, <field> }`. */
export function legacyField(version: number, field: string): LegacyReader {
  return (stored) => (isRecord(stored) && stored.version === version ? stored[field] : null);
}

/** Saves a preference (best effort: a full or blocked storage only forgets it). */
export function savePreference(name: string, version: number, value: unknown): void {
  const stored: Stored = { version, value };
  try {
    storage()?.setItem(preferenceKey(name), JSON.stringify(stored));
  } catch (error) {
    console.warn(`cannot save the preference ${name}`, error);
  }
}
