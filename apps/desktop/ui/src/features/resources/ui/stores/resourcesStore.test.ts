import { describe, expect, it } from "vitest";
import { HISTORY_POINTS, rowKey, sortedRows } from "@/features/resources/domain/resourceRows";
import { appRow, sessionRow, usageSample } from "@/features/resources/domain/resourceUsage.fixtures";
import { useResourcesStore } from "./resourcesStore";

const store = () => useResourcesStore.getState();

describe("resources store", () => {
  it("keeps the latest totals from any sample, the rows only while open", () => {
    store().apply(usageSample({ detail: "totals", totals: { cpuPercent: 12, memoryBytes: 2_000, processCount: 9 } }));
    expect(store().totals).toEqual({ cpuPercent: 12, memoryBytes: 2_000, processCount: 9 });
    expect(store().rows).toBeNull();

    store().apply(usageSample({ rows: [sessionRow({ sessionId: "a" }), appRow()] }));
    expect(store().rows).toBeNull();

    store().open();
    store().apply(usageSample({ rows: [sessionRow({ sessionId: "a" }), appRow()] }));
    expect(store().rows?.map(rowKey)).toEqual(["session:a", "app"]);
    expect(store().cpuCount).toBe(8);
  });

  it("closing forgets the rows and their history; opening starts a new history", () => {
    store().open();
    store().apply(usageSample({ rows: [sessionRow({ sessionId: "a", cpuPercent: 5 })] }));
    store().close();
    expect(store().isOpen).toBe(false);
    expect(store().rows).toBeNull();
    expect(store().history).toEqual({});

    store().open();
    store().apply(usageSample({ rows: [sessionRow({ sessionId: "a", cpuPercent: 7 })] }));
    expect(store().history["session:a"]).toEqual([7]);
  });

  it("a totals sample while open changes the totals but not the rows", () => {
    store().open();
    store().apply(usageSample({ rows: [sessionRow({ sessionId: "a" })] }));
    store().apply(usageSample({ detail: "totals", rows: [], totals: { cpuPercent: 1, memoryBytes: 1, processCount: 1 } }));
    expect(store().rows?.map(rowKey)).toEqual(["session:a"]);
    expect(store().totals?.memoryBytes).toBe(1);
  });

  it("records each row's CPU while open, at most the last minute, and drops rows that left", () => {
    store().open();
    for (let i = 0; i < HISTORY_POINTS + 5; i += 1) {
      store().apply(usageSample({ rows: [sessionRow({ sessionId: "a", cpuPercent: i }), sessionRow({ sessionId: "b" })] }));
    }
    expect(store().history["session:a"]).toHaveLength(HISTORY_POINTS);
    expect(store().history["session:a"]?.at(-1)).toBe(HISTORY_POINTS + 4);

    store().apply(usageSample({ rows: [sessionRow({ sessionId: "a", cpuPercent: 1 })] }));
    expect(Object.keys(store().history)).toEqual(["session:a"]);
  });

  it("a sample without CPU yet adds no point", () => {
    store().open();
    store().apply(usageSample({ rows: [sessionRow({ sessionId: "a", cpuPercent: null })] }));
    expect(store().history["session:a"] ?? []).toEqual([]);
  });

  it("toggles open, the sort and each row's top processes", () => {
    store().toggle();
    expect(store().isOpen).toBe(true);
    store().setSort("memory");
    expect(store().sort).toBe("memory");
    store().toggleExpanded("session:a");
    expect(store().expanded["session:a"]).toBe(true);
    store().toggleExpanded("session:a");
    expect(store().expanded["session:a"]).toBeUndefined();
    store().toggle();
    expect(store().isOpen).toBe(false);
  });
});

describe("sorted rows", () => {
  const rows = [
    sessionRow({ sessionId: "light", cpuPercent: 1, memoryBytes: 900 }),
    appRow({ cpuPercent: 50, memoryBytes: 10_000 }),
    { ...sessionRow({ sessionId: "t", cpuPercent: 20, memoryBytes: 100 }), kind: "terminal" as const, terminalId: "t1" },
    sessionRow({ sessionId: "busy", cpuPercent: 80, memoryBytes: 500 }),
    sessionRow({ sessionId: "new", cpuPercent: null, memoryBytes: 50 }),
  ];

  it("busiest first by CPU or by memory, the app always last", () => {
    expect(sortedRows(rows, "cpu").map(rowKey)).toEqual([
      "session:busy",
      "terminal:t1",
      "session:light",
      "session:new",
      "app",
    ]);
    expect(sortedRows(rows, "memory").map(rowKey)).toEqual([
      "session:light",
      "session:busy",
      "terminal:t1",
      "session:new",
      "app",
    ]);
  });
});
