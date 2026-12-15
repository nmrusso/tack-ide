import type { ResourceRow, ResourceUsage } from "./types";

/** A session row (memory in MiB for readability). */
export function sessionRow(change: Partial<ResourceRow> & { sessionId: string }): ResourceRow {
  return {
    kind: "session",
    terminalId: null,
    name: change.sessionId,
    provider: "claude",
    projectName: "acme",
    cpuPercent: 0,
    memoryBytes: 100 * 1024 * 1024,
    processCount: 1,
    top: [],
    ...change,
  };
}

/** The app's own row. */
export function appRow(change: Partial<ResourceRow> = {}): ResourceRow {
  return {
    kind: "app",
    sessionId: null,
    terminalId: null,
    name: "",
    provider: null,
    projectName: null,
    cpuPercent: 3,
    memoryBytes: 400 * 1024 * 1024,
    processCount: 4,
    top: [],
    ...change,
  };
}

/** A sample: `full` with `rows`, totals adding them up unless given. */
export function usageSample(change: Partial<ResourceUsage> = {}): ResourceUsage {
  const rows = change.rows ?? [];
  const cpu = rows.some((row) => row.cpuPercent !== null)
    ? rows.reduce((sum, row) => sum + (row.cpuPercent ?? 0), 0)
    : null;
  return {
    detail: rows.length > 0 ? "full" : "totals",
    sampledAt: 1_000,
    cpuCount: 8,
    rows,
    totals: {
      cpuPercent: cpu,
      memoryBytes: rows.reduce((sum, row) => sum + row.memoryBytes, 0),
      processCount: rows.reduce((sum, row) => sum + row.processCount, 0),
    },
    ...change,
  };
}
