/**
 * Copy-paste check for the UI (TECHNICAL.md §5), strict: any duplicate fails.
 *
 * Scans production `.ts`/`.tsx` under `src/` (not tests, fakes, fixtures, testing entries, i18n
 * catalogues, the generated bindings or the generated SVG icon map) for windows of 8 identical
 * normalized lines shared by two files. Normalizing drops blank lines, comments, import and
 * re-export statements and lines of closing punctuation only (`}`, `);`, `/>`…), and trims the rest.
 * Each pair of files is reported as `<a> ↔ <b>` (sorted, paths relative to `src/`).
 */
import ts from "typescript";
import { describe, expect, it } from "vitest";
import { readSources, UI_SRC } from "./sourceTree";

const WINDOW = 8;

/** Files that are generated, test-only or copy by design (catalogues). */
function isScanned(file: string): boolean {
  return (
    /\.tsx?$/.test(file) &&
    !file.endsWith(".d.ts") &&
    !/\.(test|spec)\.tsx?$/.test(file) &&
    !/\.(fake|fixtures)\.tsx?$/.test(file) &&
    !/(^|\/)testing\.tsx?$/.test(file) &&
    !/(^|\/)(i18n|locales)\//.test(file) &&
    !/(^|\/)testing\//.test(file) &&
    file !== "bindings.ts" &&
    !file.startsWith("bindings/") &&
    file !== "features/files/domain/materialIcons.ts"
  );
}

const CLOSING_ONLY = /^[\])};,>/<]*$/;

/** The lines that count, after dropping imports, comments, blanks and closing punctuation. */
function normalizedLines(file: string, source: string): string[] {
  const kind = file.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  const sourceFile = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, false, kind);
  const skipped = new Set<number>();
  for (const statement of sourceFile.statements) {
    const isImport =
      ts.isImportDeclaration(statement) ||
      ts.isImportEqualsDeclaration(statement) ||
      (ts.isExportDeclaration(statement) && statement.moduleSpecifier !== undefined);
    if (!isImport) continue;
    const first = sourceFile.getLineAndCharacterOfPosition(statement.getStart(sourceFile)).line;
    const last = sourceFile.getLineAndCharacterOfPosition(statement.getEnd()).line;
    for (let line = first; line <= last; line += 1) skipped.add(line);
  }

  const lines: string[] = [];
  let inComment = false;
  source.split("\n").forEach((raw, index) => {
    const line = raw.trim();
    if (inComment) {
      if (line.includes("*/")) inComment = false;
      return;
    }
    if (line.startsWith("/*")) {
      inComment = !line.includes("*/");
      return;
    }
    if (skipped.has(index) || line === "" || line.startsWith("//") || CLOSING_ONLY.test(line)) return;
    lines.push(line);
  });
  return lines;
}

/** Every pair of files sharing at least one window of `window` normalized lines. */
function duplicatePairs(sources: ReadonlyMap<string, string>, window: number): string[] {
  const owners = new Map<string, Set<string>>();
  for (const [file, source] of sources) {
    if (!isScanned(file)) continue;
    const lines = normalizedLines(file, source);
    for (let start = 0; start + window <= lines.length; start += 1) {
      const key = lines.slice(start, start + window).join("\n");
      const files = owners.get(key) ?? new Set<string>();
      files.add(file);
      owners.set(key, files);
    }
  }
  const pairs = new Set<string>();
  for (const files of owners.values()) {
    const sorted = [...files].sort();
    sorted.forEach((a, i) => {
      for (const b of sorted.slice(i + 1)) pairs.add(`${a} ↔ ${b}`);
    });
  }
  return [...pairs].sort();
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

const block = (name: string) =>
  [
    `export function ${name}(error: unknown): boolean {`,
    "  return (",
    '    typeof error === "object" &&',
    "    error !== null &&",
    '    "kind" in error &&',
    '    typeof error.kind === "string" &&',
    "    KINDS.includes(error.kind) &&",
    '    "message" in error &&',
    '    typeof error.message === "string"',
    "  );",
    "}",
  ].join("\n");

describe("duplicate scan on fixtures", () => {
  it("pairs files sharing a window and ignores imports, comments, closing lines and excluded files", () => {
    const shared = block("isError").split("\n").slice(1).join("\n");
    const sources = new Map([
      ["features/runs/adapters/runsApi.ts", `import { a } from "x";\n// runs\nexport function isRunError(e: unknown) {\n${shared}`],
      ["features/files/adapters/filesApi.ts", `import {\n  b,\n} from "y";\n/* files */\nfunction isFilesError(e: unknown) {\n${shared}`],
      ["features/runs/adapters/runsApi.fake.ts", block("isFake")],
      ["features/runs/ui/i18n/en.ts", block("isCatalogue")],
      ["features/files/ui/components/Tree.tsx", "export const Tree = () => null;\n"],
    ]);
    expect(duplicatePairs(sources, WINDOW)).toEqual(["features/files/adapters/filesApi.ts ↔ features/runs/adapters/runsApi.ts"]);
    // 8 counted lines are shared (the signature differs; `);` and `}` do not count).
    expect(duplicatePairs(sources, 9)).toEqual([]);
  });
});

describe("duplicate scan of src/", () => {
  it("finds no window of 8 normalized lines shared by two files (extract it into shared code)", () => {
    expect(duplicatePairs(readSources(UI_SRC), WINDOW)).toEqual([]);
  }, 30_000);
});
