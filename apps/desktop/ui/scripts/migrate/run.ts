/**
 * Applies a path map to every `.ts`/`.tsx` under `src/` (after the `git mv` of a UI move). Open branches
 * re-run it after rebasing onto the move. Run from `apps/desktop/ui`:
 *
 *   node scripts/migrate/run.ts scripts/migrate/design-levels.json
 *
 * The map file is `{ "moves": { "<old src-relative module path>": "<new one>" } }`. An optional
 * `"entries": { "<legacy feature folder>": "<feature>" }` then points imports at the public feature
 * entries (`featureEntries.ts`). An optional `"testEntries"` (same shape) then points the deep imports
 * of tests at `@/features/<x>` or `@/features/<x>/testing`, and appends the re-exports the test
 * entries need (`testEntries.ts`); values of another feature's adapters become `vi.importMock` handles.
 */
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { rewriteToEntries, type EntryMap } from "./featureEntries.ts";
import { rewriteImports, type PathMap } from "./movePaths.ts";
import { exportNamesOf, mockedModules, publicNamesOf, renderTestingEntry, rewriteTestImports, type TestExport } from "./testEntries.ts";

const SRC = path.join(import.meta.dirname, "..", "..", "src");

function sourcesUnder(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) return sourcesUnder(full);
    return /\.tsx?$/.test(entry.name) ? [full] : [];
  });
}

const mapFile = process.argv[2];
if (mapFile === undefined) {
  console.error("usage: node scripts/migrate/run.ts <path-map.json>");
  process.exit(2);
}
const { moves, entries, testEntries } = JSON.parse(readFileSync(mapFile, "utf8")) as {
  moves: PathMap;
  entries?: EntryMap;
  testEntries?: EntryMap;
};

let changed = 0;
for (const full of sourcesUnder(SRC)) {
  const file = path.relative(SRC, full).split(path.sep).join("/");
  if (file === "bindings.ts") continue; // generated
  const source = readFileSync(full, "utf8");
  const moved = rewriteImports(source, file, moves);
  const rewritten = entries === undefined ? moved : rewriteToEntries(moved, file, entries);
  if (rewritten !== source) {
    writeFileSync(full, rewritten);
    changed += 1;
  }
}
console.log(`${String(changed)} file(s) rewritten`);

if (testEntries !== undefined) {
  const features = [...new Set(Object.values(testEntries))];
  const publicNames = new Map(
    features.map((feature) => {
      const index = `features/${feature}/index.ts`;
      return [feature, publicNamesOf(readFileSync(path.join(SRC, index), "utf8"), index)] as const;
    }),
  );
  // Tests that import the app's backend harness run against the adapters it mocks.
  const harness = "app/testing/appBackend";
  const harnessMocks = new Map([[harness, mockedModules(readFileSync(path.join(SRC, `${harness}.ts`), "utf8"), harness)]]);
  // What each adapter fake exports: mock factories load the fake of the adapter they mock.
  const fakeExports = new Map<string, Set<string>>();
  for (const full of sourcesUnder(SRC)) {
    const file = path.relative(SRC, full).split(path.sep).join("/");
    if (/\.fake\.tsx?$/.test(file)) {
      fakeExports.set(file.replace(/\.tsx?$/, ""), exportNamesOf(readFileSync(full, "utf8"), file));
    }
  }
  const requested: TestExport[] = [];
  let tests = 0;
  for (const full of sourcesUnder(SRC)) {
    const file = path.relative(SRC, full).split(path.sep).join("/");
    if (file === "bindings.ts") continue;
    const source = readFileSync(full, "utf8");
    const rewritten = rewriteTestImports(source, file, testEntries, publicNames, harnessMocks, fakeExports);
    requested.push(...rewritten.exports);
    if (rewritten.source !== source) {
      writeFileSync(full, rewritten.source);
      tests += 1;
    }
  }
  for (const feature of new Set(requested.map((request) => request.feature))) {
    const entry = path.join(SRC, "features", feature, "testing.ts");
    const existing = existsSync(entry) ? readFileSync(entry, "utf8") : null;
    writeFileSync(entry, renderTestingEntry(existing, feature, requested));
  }
  console.log(`${String(tests)} test file(s) moved onto the entries`);
}
