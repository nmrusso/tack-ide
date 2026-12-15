import type { ResourceRow } from "./types";

/** What the popover sorts its rows by. */
export type ResourceSort = "cpu" | "memory";

/** CPU points a row's sparkline keeps: the last minute at the popover's 2 s. */
export const HISTORY_POINTS = 30;

/** A row's stable key: `session:<id>`, `terminal:<id>` or `app`. */
export function rowKey(row: ResourceRow): string {
  if (row.kind === "app") return "app";
  if (row.kind === "terminal") return `terminal:${row.terminalId ?? ""}`;
  return `session:${row.sessionId ?? ""}`;
}

/** Each row's CPU history with this sample's figure added (at most `HISTORY_POINTS`); rows gone are dropped. */
export function nextHistory(history: Record<string, number[]>, rows: ResourceRow[]): Record<string, number[]> {
  const next: Record<string, number[]> = {};
  for (const row of rows) {
    const key = rowKey(row);
    const points = history[key] ?? [];
    next[key] = row.cpuPercent === null ? points : [...points, row.cpuPercent].slice(-HISTORY_POINTS);
  }
  return next;
}

/** Sessions and terminals busiest first (by CPU or memory; CPU not known yet sorts last), the app last. */
export function sortedRows(rows: readonly ResourceRow[], sort: ResourceSort): ResourceRow[] {
  const measure = (row: ResourceRow) => (sort === "cpu" ? (row.cpuPercent ?? -1) : row.memoryBytes);
  const owners = rows.filter((row) => row.kind !== "app").sort((a, b) => measure(b) - measure(a));
  return [...owners, ...rows.filter((row) => row.kind === "app")];
}
