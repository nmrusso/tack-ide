/** Small helpers for lists of values: joining them for people, and narrowing a picked value. */

/**
 * `items` joined the way the UI language joins a list: `a, b, and c` / `a, b y c` (a conjunction by
 * default), or `a, b, c` for a `unit` list (names, ids, rules).
 */
export function formatList(
  items: readonly string[],
  language: string,
  type: "conjunction" | "disjunction" | "unit" = "conjunction",
): string {
  return new Intl.ListFormat(language, { type, style: type === "unit" ? "short" : "long" }).format(items);
}

/**
 * The option a select or radio group's `value` names, or `null` when it names none: a checked
 * narrowing instead of `value as Option`. Number options match by their text (`"30"` → `30`).
 */
export function pickOption<const T extends string | number>(options: readonly T[], value: string): T | null {
  return options.find((option) => String(option) === value) ?? null;
}
