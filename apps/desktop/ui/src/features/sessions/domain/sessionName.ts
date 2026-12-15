import type { SessionErrorKind } from "./types";

/** A session name has at most this many characters (after trimming), as the backend enforces. */
export const SESSION_NAME_MAX = 60;

/** `emptyName` / `nameTooLong` for a name the backend would reject, `null` if it is fine. */
export function validateSessionName(name: string): SessionErrorKind | null {
  const trimmed = name.trim();
  if (!trimmed) return "emptyName";
  // Code points, as the backend counts (`chars()`), not UTF-16 units.
  return Array.from(trimmed).length > SESSION_NAME_MAX ? "nameTooLong" : null;
}
