import { readFileSync } from "node:fs";
import path from "node:path";
import { expect, it } from "vitest";
import { DOCUMENT_EXTENSIONS, opensWithSystem } from "./systemDocuments";

it("lets the system open documents only, by their extension", () => {
  for (const file of ["/tmp/a.pdf", "/tmp/A.PDF", "/tmp/shot.png", "C:\\docs\\plan.docx", "/tmp/v1.2/a.md"]) expect(opensWithSystem(file), file).toBe(true);
  for (const file of ["/tmp/a.docm", "/tmp/a.bin", "/tmp/a.pdf.sh", "/tmp/Makefile", "/tmp/.pdf", "/tmp/a.pdf/run", "/tmp/a."]) expect(opensWithSystem(file), file).toBe(false);
});

it("knows the documents DocumentKind knows", () => {
  const source = readFileSync(
    path.resolve(import.meta.dirname, "../../../../../../../crates/documents/src/domain/types/document_kind.rs"),
    "utf8",
  );
  // Rust changed? Change `DOCUMENT_EXTENSIONS` with it.
  const arms = /match extension\.as_str\(\) \{(.*?)_ => None/s.exec(source)?.[1] ?? "";
  const known = Array.from(arms.matchAll(/"([^"]+)"/g), ([, extension]) => extension);
  expect(known.sort()).toEqual([...DOCUMENT_EXTENSIONS].sort());
});
