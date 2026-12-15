/**
 * Times for the UI, in the UI language, through the platform's `Intl` (no catalog strings):
 * "5 minutes ago" / "hace 5 minutos".
 */

const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;
const WEEK = 7 * DAY;
const MONTH = 30 * DAY;
const YEAR = 365 * DAY;

const UNITS: readonly [Intl.RelativeTimeFormatUnit, number][] = [
  ["year", YEAR],
  ["month", MONTH],
  ["week", WEEK],
  ["day", DAY],
  ["hour", HOUR],
  ["minute", MINUTE],
];

/** How long ago `timestamp` (ms since the epoch) was, seen from `now`: "now", "3 hours ago", "yesterday" (`narrow`: "3h ago"). */
export function formatRelativeTime(timestamp: number, now: number, language: string, style: "long" | "narrow" = "long"): string {
  const format = new Intl.RelativeTimeFormat(language, { numeric: "auto", style });
  // A clock a little ahead of ours is not "in 30 seconds".
  const elapsed = Math.max(0, now - timestamp);
  for (const [unit, size] of UNITS) {
    if (elapsed >= size) return format.format(-Math.floor(elapsed / size), unit);
  }
  return format.format(0, "second");
}

/** The time of day (`10:42 AM` / `10:42`), for "since when" notes. */
export function formatClockTime(timestamp: number, language: string): string {
  return new Intl.DateTimeFormat(language, { timeStyle: "short" }).format(timestamp);
}

/** Absolute date and time (`Dec 13, 2026, 12:00 PM`), for tooltips next to a relative time. */
export function formatDateTime(timestamp: number, language: string): string {
  return new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" }).format(timestamp);
}
