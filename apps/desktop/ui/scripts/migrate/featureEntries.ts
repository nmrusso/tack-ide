/**
 * Import rewriting onto the public feature entries (TECHNICAL.md §5, rule R6): given the legacy feature
 * folders, points every production import of another feature's module at `@/features/<x>`, and every
 * import of a legacy entry (`@/<folder>`, `<folder>/index`) at the same place, tests included. Imports
 * inside a feature, the `i18n`/`testing` entries, assets, and the deep imports and mocks of tests stay
 * as written (tests move to `@/features/<x>/testing` separately). Named imports that end up naming the
 * same entry are merged into one declaration, values before types, each sorted.
 */
import path from "node:path";
import ts from "typescript";

/** Legacy feature folder (`src/`-relative) → feature name, e.g. `"sessions/sets": "session-sets"`. */
export type EntryMap = Readonly<Record<string, string>>;

const ALIAS = "@/";
const FEATURES = "features/";
const MOCK_CALLS = new Set(["mock", "doMock", "unmock", "doUnmock", "importActual", "importMock"]);
const SOURCE_EXTENSION = /(\.d)?\.tsx?$/;
const TEST_MODULE_SUFFIX = /\.(fake|fixtures)$/;
/** Root files of a feature that are public entries of their own. */
const OTHER_ENTRIES = new Set(["i18n", "testing"]);
const MAX_LINE = 120;

/** Tests and the modules only tests import (as `ui/architecture.test.ts` counts them). */
export function isTestSupport(file: string): boolean {
  const name = path.posix.basename(file);
  return (
    /\.(test|spec)\.tsx?$/.test(name) ||
    /^testing\.tsx?$/.test(name) ||
    /\.(fake|fixtures)\.tsx?$/.test(name) ||
    file.startsWith("shared/testing/") ||
    file.startsWith("app/testing/")
  );
}

/** The feature a module belongs to, and the path inside it (`""` for the folder itself). */
export function featureOf(modulePath: string, entries: EntryMap): { feature: string; rest: string } | null {
  if (modulePath.startsWith(FEATURES)) {
    const [feature = "", ...rest] = modulePath.slice(FEATURES.length).split("/");
    return { feature, rest: rest.join("/") };
  }
  let best: string | null = null;
  for (const key of Object.keys(entries)) {
    const matches = modulePath === key || modulePath.startsWith(`${key}/`);
    if (matches && (best === null || key.length > best.length)) best = key;
  }
  if (best === null) return null;
  return { feature: entries[best] ?? best, rest: modulePath.slice(best.length + 1) };
}

/** Where a module specifier points (`src/`-relative, no extension), or `null` for packages and assets. */
export function targetOf(specifier: string, file: string): string | null {
  if (specifier.includes("?")) return null;
  const extension = /\.[a-z]+$/i.exec(specifier)?.[0];
  // `x.fake` and `x.fixtures` are modules (`x.fake.ts`), not assets.
  const asset = extension !== undefined && !SOURCE_EXTENSION.test(specifier) && !TEST_MODULE_SUFFIX.test(specifier);
  if (asset) return null;
  const bare = specifier.replace(SOURCE_EXTENSION, "");
  if (bare.startsWith(ALIAS)) return path.posix.normalize(bare.slice(ALIAS.length));
  if (bare.startsWith(".")) return path.posix.normalize(path.posix.join(path.posix.dirname(file), bare));
  return null;
}

/** The new text of one specifier, or `null` when it stays. */
function rewriteSpecifier(specifier: string, file: string, mocked: boolean, entries: EntryMap): string | null {
  const target = targetOf(specifier, file);
  if (target === null) return null;
  const owner = featureOf(target, entries);
  if (owner === null) return null;
  const entry = `${ALIAS}${FEATURES}${owner.feature}`;
  const legacy = !target.startsWith(FEATURES);
  if (owner.rest === "" || owner.rest === "index") return legacy ? entry : null;
  if (OTHER_ENTRIES.has(owner.rest) || mocked || isTestSupport(file)) return null;
  const from = featureOf(file.replace(SOURCE_EXTENSION, ""), entries);
  return from?.feature === owner.feature ? null : entry;
}

interface Literal {
  readonly node: ts.StringLiteralLike;
  readonly mocked: boolean;
}

function parse(file: string, source: string): ts.SourceFile {
  const kind = file.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  return ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, kind);
}

/** Every module-specifier literal: imports, re-exports, `import()`, import types, `vi.mock` family. */
function specifierLiterals(sourceFile: ts.SourceFile): Literal[] {
  const found: Literal[] = [];
  const add = (node: ts.Node | undefined, mocked: boolean) => {
    if (node !== undefined && ts.isStringLiteralLike(node)) found.push({ node, mocked });
  };
  const visit = (node: ts.Node): void => {
    if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) {
      add(node.moduleSpecifier, false);
    } else if (ts.isImportTypeNode(node) && ts.isLiteralTypeNode(node.argument)) {
      add(node.argument.literal, false);
    } else if (ts.isCallExpression(node)) {
      const callee = node.expression;
      const isMock =
        ts.isPropertyAccessExpression(callee) &&
        ts.isIdentifier(callee.expression) &&
        callee.expression.text === "vi" &&
        MOCK_CALLS.has(callee.name.text);
      if (callee.kind === ts.SyntaxKind.ImportKeyword || isMock) add(node.arguments[0], isMock);
    }
    ts.forEachChild(node, visit);
  };
  visit(sourceFile);
  return found;
}

function applyEdits(source: string, edits: { start: number; end: number; text: string }[]): string {
  let result = source;
  for (const { start, end, text } of [...edits].sort((a, b) => b.start - a.start)) {
    result = `${result.slice(0, start)}${text}${result.slice(end)}`;
  }
  return result;
}

/** A declaration `import [type] { … } from "<specifier>"` with named bindings only. */
interface NamedImport {
  readonly declaration: ts.ImportDeclaration;
  readonly specifier: string;
  readonly elements: readonly ts.ImportSpecifier[];
  readonly typeOnly: boolean;
}

function namedImportOf(statement: ts.Statement): NamedImport | null {
  if (!ts.isImportDeclaration(statement) || !ts.isStringLiteralLike(statement.moduleSpecifier)) return null;
  const clause = statement.importClause;
  const named = clause?.namedBindings;
  if (clause === undefined || clause.name !== undefined || named === undefined || !ts.isNamedImports(named)) {
    return null;
  }
  return {
    declaration: statement,
    specifier: statement.moduleSpecifier.text,
    elements: named.elements,
    typeOnly: clause.phaseModifier === ts.SyntaxKind.TypeKeyword,
  };
}

function formatImport(typeOnly: boolean, names: readonly string[], specifier: string): string {
  const keyword = typeOnly ? "import type" : "import";
  const line = `${keyword} { ${names.join(", ")} } from "${specifier}";`;
  if (line.length <= MAX_LINE) return line;
  return [`${keyword} {`, ...names.map((name) => `  ${name},`), `} from "${specifier}";`].join("\n");
}

/** Merges the named imports of each `@/features/<x>` entry into its first declaration. */
export function mergeEntryImports(file: string, source: string): string {
  const groups = new Map<string, NamedImport[]>();
  for (const statement of parse(file, source).statements) {
    const named = namedImportOf(statement);
    if (!named?.specifier.startsWith(`${ALIAS}${FEATURES}`)) continue;
    groups.set(named.specifier, [...(groups.get(named.specifier) ?? []), named]);
  }
  const edits: { start: number; end: number; text: string }[] = [];
  for (const [specifier, imports] of groups) {
    const [first, ...rest] = imports;
    if (first === undefined || rest.length === 0) continue;
    const values: string[] = [];
    const types: string[] = [];
    for (const { elements, typeOnly } of imports) {
      for (const element of elements) {
        const local = element.name.text;
        const name = element.propertyName === undefined ? local : `${element.propertyName.text} as ${local}`;
        const list = typeOnly || element.isTypeOnly ? types : values;
        if (!list.includes(name)) list.push(name);
      }
    }
    values.sort(byImportedName);
    types.sort(byImportedName);
    const names = values.length === 0 ? types : [...values, ...types.map((name) => `type ${name}`)];
    const text = formatImport(values.length === 0, names, specifier);
    edits.push({ start: first.declaration.getStart(), end: first.declaration.getEnd(), text });
    for (const { declaration } of rest) {
      // Drop the declaration with its line.
      const end = source[declaration.getEnd()] === "\n" ? declaration.getEnd() + 1 : declaration.getEnd();
      edits.push({ start: lineStart(source, declaration.getStart()), end, text: "" });
    }
  }
  const merged = applyEdits(source, edits);
  // A dropped last line leaves the line break before it.
  return source.endsWith("\n") ? merged : merged.replace(/\n+$/, "");
}

/** Sorts specifiers (`a`, `a as b`) by the name they import. */
function byImportedName(a: string, b: string): number {
  const nameA = a.split(" ")[0] ?? a;
  const nameB = b.split(" ")[0] ?? b;
  return nameA < nameB ? -1 : nameA > nameB ? 1 : 0;
}

function lineStart(source: string, at: number): number {
  return source.lastIndexOf("\n", at - 1) + 1;
}

/**
 * Rewrites the module specifiers of `source` (a file at `file`, `src/`-relative) onto the public
 * entries of the features in `entries`, then merges the named imports of each entry.
 */
export function rewriteToEntries(source: string, file: string, entries: EntryMap): string {
  const edits = specifierLiterals(parse(file, source)).flatMap(({ node, mocked }) => {
    const text = rewriteSpecifier(node.text, file, mocked, entries);
    // Keep the original quotes: replace only what sits between them.
    return text === null ? [] : [{ start: node.getStart() + 1, end: node.getEnd() - 1, text }];
  });
  if (edits.length === 0) return source;
  return mergeEntryImports(file, applyEdits(source, edits));
}
