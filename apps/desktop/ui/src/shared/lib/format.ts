/**
 * Numbers for people, in the UI language (`language` is a BCP 47 tag such as `en` or `es`). Pure
 * `Intl`: unit names come from the locale, not from the catalogs.
 */

const BYTE_UNITS = ["byte", "kilobyte", "megabyte", "gigabyte", "terabyte"] as const;
type ByteUnit = (typeof BYTE_UNITS)[number];

export interface ByteFormatOptions {
  /** The smallest unit shown (memory reads best from megabytes up). Default `byte`. */
  minUnit?: ByteUnit;
  /** Decimals at most. Default: none for bytes, one for larger units. */
  maximumFractionDigits?: number;
}

/**
 * A size for people (`2 kB`, `5.2 MB`, `1,8 GB`): powers of 1024, like file managers and system
 * monitors, with the locale's unit names and decimal mark.
 */
export function formatBytes(bytes: number, language: string, options: ByteFormatOptions = {}): string {
  let unit = BYTE_UNITS.indexOf(options.minUnit ?? "byte");
  let value = bytes / 1024 ** unit;
  while (value >= 1024 && unit < BYTE_UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return new Intl.NumberFormat(language, {
    style: "unit",
    unit: BYTE_UNITS[unit],
    unitDisplay: "short",
    maximumFractionDigits: options.maximumFractionDigits ?? (unit === 0 ? 0 : 1),
  }).format(value);
}

function unitPart(value: number, unit: "hour" | "minute" | "second", language: string, padded: boolean): string {
  return new Intl.NumberFormat(language, {
    style: "unit",
    unit,
    unitDisplay: "narrow",
    minimumIntegerDigits: padded ? 2 : 1,
  }).format(value);
}

/**
 * A duration for people, its two largest units (`45s`, `3m 05s`, `1h 02m`; `3min 05s` in Spanish),
 * the second one padded so a live counter keeps its width. Negative counts as zero.
 */
export function formatDuration(ms: number, language: string): string {
  const total = Math.max(0, Math.floor(ms / 1_000));
  const hours = Math.floor(total / 3_600);
  const minutes = Math.floor((total % 3_600) / 60);
  const seconds = total % 60;
  if (hours > 0) return `${unitPart(hours, "hour", language, false)} ${unitPart(minutes, "minute", language, true)}`;
  if (minutes > 0) {
    return `${unitPart(minutes, "minute", language, false)} ${unitPart(seconds, "second", language, true)}`;
  }
  return unitPart(seconds, "second", language, false);
}
