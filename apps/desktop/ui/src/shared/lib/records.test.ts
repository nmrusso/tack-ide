import { describe, expect, it } from "vitest";
import { filterRecord, omitKey, upsertById } from "./records";

describe("record helpers", () => {
  it("omitKey drops one key and keeps the record when it is absent", () => {
    const record = { a: 1, b: 2 };
    expect(omitKey(record, "a")).toEqual({ b: 2 });
    expect(record).toEqual({ a: 1, b: 2 });
    expect(omitKey(record, "z")).toBe(record);
  });

  it("filterRecord keeps the entries the predicate accepts, the same record when all are", () => {
    const record = { a: 1, b: 2, c: 3 };
    expect(filterRecord(record, (value) => value !== 2)).toEqual({ a: 1, c: 3 });
    expect(filterRecord(record, (_, key) => key !== "c")).toEqual({ a: 1, b: 2 });
    expect(filterRecord(record, () => true)).toBe(record);
  });

  it("upsertById replaces the item with the same id in place, or appends it", () => {
    const list = [
      { id: "a", n: 1 },
      { id: "b", n: 2 },
    ];
    expect(upsertById(list, { id: "a", n: 9 })).toEqual([
      { id: "a", n: 9 },
      { id: "b", n: 2 },
    ]);
    expect(upsertById(list, { id: "c", n: 3 }).map((item) => item.id)).toEqual(["a", "b", "c"]);
    expect(list[0]?.n).toBe(1);
  });
});
