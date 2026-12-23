import { expect, it } from "vitest";
import { csvPreview } from "./csv";

it("reads quoted cells, embedded newlines, escaped quotes and trailing empty fields", () => {
  expect(csvPreview('\uFEFFname,value\r\n"a,b","line\n""two"""\r\nx,\r\n').rows)
    .toEqual([["name", "value"], ["a,b", 'line\n"two"'], ["x", ""]]);
  expect(csvPreview("a;b\n1;2,1").rows).toEqual([["a", "b"], ["1", "2,1"]]);
  expect(csvPreview("a\tb, c\td\n1\t2\t3").rows).toEqual([["a", "b, c", "d"], ["1", "2", "3"]]);
});

it("limits rows and columns independently", () => {
  expect(csvPreview("1\n".repeat(201)).rows).toHaveLength(200);
  expect(csvPreview(",".repeat(51)).rows[0]).toHaveLength(50);
  expect(csvPreview(",".repeat(51)).truncated).toBe(true);
});
