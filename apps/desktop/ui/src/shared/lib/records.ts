/**
 * Immutable helpers for the records and lists stores keep (TECHNICAL.md §5). Each one gives back the
 * same object when nothing changes, so a zustand selector does not see a new value for nothing.
 */

/** `record` without `key` (the same record when it has no such key). */
export function omitKey<T>(record: Readonly<Record<string, T>>, key: string): Readonly<Record<string, T>> {
  if (!Object.hasOwn(record, key)) return record;
  return filterRecord(record, (_, other) => other !== key);
}

/** The entries of `record` that `keep` accepts (the same record when it accepts them all). */
export function filterRecord<T>(
  record: Readonly<Record<string, T>>,
  keep: (value: T, key: string) => boolean,
): Readonly<Record<string, T>> {
  const entries = Object.entries(record);
  const kept = entries.filter(([key, value]) => keep(value, key));
  return kept.length === entries.length ? record : Object.fromEntries(kept);
}

/** `list` with `item` in place of the one with its id, or appended. */
export function upsertById<T extends { readonly id: string }>(list: readonly T[], item: T): T[] {
  const index = list.findIndex((existing) => existing.id === item.id);
  if (index < 0) return [...list, item];
  return list.map((existing, i) => (i === index ? item : existing));
}
