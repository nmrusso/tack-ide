import { formatBytes } from "@/shared/lib/format";

/** How heavy a figure is: drives the theme's usage colors (`--usage-high`, `--usage-critical`). */
export type UsageLevel = "normal" | "high" | "critical";

const MiB = 1024 * 1024;
const GiB = 1024 * MiB;

/** Memory as people read it: `312 MB`, `1.8 GB` (from megabytes up, whole under a gigabyte). */
export function formatMemory(bytes: number, locale: string): string {
  return formatBytes(bytes, locale, { minUnit: "megabyte", maximumFractionDigits: bytes < GiB ? 0 : 1 });
}

/**
 * CPU as a percent of the whole machine (`100%` = every core busy): one decimal under 10% (on a
 * machine with many cores one busy core is a few percent), whole above; `—` before it is known.
 */
export function formatCpu(percent: number | null, locale: string): string {
  if (percent === null) return "—";
  const digits = percent < 10 ? 1 : 0;
  return `${new Intl.NumberFormat(locale, { maximumFractionDigits: digits }).format(percent)}%`;
}

/** How many of `cpuCount` cores a share of the machine is (`1.3`), with at most one decimal. */
export function coresUsed(percent: number, cpuCount: number, locale: string): string {
  return new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format((percent / 100) * cpuCount);
}

/** Any CPU figure (a process, a row, the total), by its share of the machine: a quarter is high, half critical. */
export function cpuLevel(percent: number | null): UsageLevel {
  if (percent === null || percent < 25) return "normal";
  return percent < 50 ? "high" : "critical";
}

/** A row: 1.5 GB is high, 4 GB critical. */
export function memoryLevel(bytes: number): UsageLevel {
  if (bytes < 1.5 * GiB) return "normal";
  return bytes < 4 * GiB ? "high" : "critical";
}

/** The total: 4 GB is high, 8 GB critical. */
export function totalMemoryLevel(bytes: number): UsageLevel {
  if (bytes < 4 * GiB) return "normal";
  return bytes < 8 * GiB ? "high" : "critical";
}

/** The text color of a level (theme tokens, light and dark). */
export function levelClass(level: UsageLevel): string {
  if (level === "critical") return "text-usage-critical";
  if (level === "high") return "text-usage-high";
  return "";
}

/** The worse of two levels. */
export function worse(a: UsageLevel, b: UsageLevel): UsageLevel {
  const rank: Record<UsageLevel, number> = { normal: 0, high: 1, critical: 2 };
  return rank[a] >= rank[b] ? a : b;
}
