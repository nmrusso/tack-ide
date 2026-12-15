/**
 * The app was renamed to Tack IDE: UI preferences saved under the old name's storage prefix
 * are carried over to the new one, once, before any preference is read (see `localPreferences`).
 */

/** The storage prefix of the app's old name. */
const LEGACY_PREFIX = "ai-sessions-ide.";

/**
 * Copies every `<legacy prefix><name>` entry to `<prefix><name>` and removes the old entry. An entry
 * already saved under the new prefix is never overwritten (its old one is left alone); an entry that
 * cannot be copied (full or blocked storage) keeps its old one. Running it again changes nothing.
 */
export function carryOverLegacyPreferences(store: Storage, prefix: string): void {
  const legacyKeys: string[] = [];
  for (let i = 0; i < store.length; i++) {
    const key = store.key(i);
    if (key?.startsWith(LEGACY_PREFIX)) legacyKeys.push(key);
  }
  for (const key of legacyKeys) {
    const value = store.getItem(key);
    const target = `${prefix}${key.slice(LEGACY_PREFIX.length)}`;
    if (value === null || store.getItem(target) !== null) continue;
    try {
      store.setItem(target, value);
      store.removeItem(key);
    } catch (error) {
      console.warn(`cannot carry over the preference ${key}`, error);
    }
  }
}
