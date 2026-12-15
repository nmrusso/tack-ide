/**
 * Which untested CLI versions the user said not to be warned about again, kept between runs as an
 * app-level UI preference (`localPreferences`; the backend never needs it).
 */
import { legacyField, loadPreference, savePreference } from "@/shared/adapters/localPreferences";

const NAME = "dismissedCliNotices";
/** Bumped when the stored shape changes; an older entry is ignored. */
const VERSION = 1;

/** The dismissed `provider + version` keys (none when unreadable or from another version). */
export function loadDismissedCliNotices(): string[] {
  const stored = loadPreference(NAME, VERSION, legacyField(VERSION, "dismissed"));
  return Array.isArray(stored) ? stored.filter((key): key is string => typeof key === "string") : [];
}

/** Saves the dismissed keys (best effort: a blocked storage only means warning again next run). */
export function saveDismissedCliNotices(dismissed: readonly string[]): void {
  savePreference(NAME, VERSION, [...dismissed]);
}
