/**
 * Import rewriting for UI file moves (TECHNICAL.md §5): given a path map of `src/`-relative module paths
 * (no extension; a key may be a file or a folder), rewrites every module specifier that names a moved
 * module, and the relative imports of moved files. Aliased specifiers stay aliased, relative ones stay
 * relative; packages and plain strings are never touched.
 */
import path from "node:path";
import ts from "typescript";

/** Old `src/`-relative module path → new one, e.g. `"shared/ui/button": "shared/ui/atoms/button"`. */
export type PathMap = Readonly<Record<string, string>>;

const ALIAS = "@/";
const MOCK_CALLS = new Set(["mock", "doMock", "unmock", "doUnmock", "importActual", "importMock"]);
const SOURCE_EXTENSION = /(\.d)?\.tsx?$/;

/** Applies the longest matching key of `map` (exact or as a folder prefix) to `modulePath`. */
function mapPath(modulePath: string, map: PathMap): string | null {
  let best: string | null = null;
  for (const key of Object.keys(map)) {
    const matches = modulePath === key || modulePath.startsWith(`${key}/`);
    if (matches && (best === null || key.length > best.length)) best = key;
  }
  return best === null ? null : `${map[best] ?? best}${modulePath.slice(best.length)}`;
}

/** Where a file at `file` (current, `src/`-relative) used to be, if it moved. */
function previousLocation(file: string, map: PathMap): string {
  const modulePath = file.replace(SOURCE_EXTENSION, "");
  const extension = file.slice(modulePath.length);
  const inverse: Record<string, string> = {};
  for (const [from, to] of Object.entries(map)) inverse[to] = from;
  const previous = mapPath(modulePath, inverse);
  return previous === null ? file : `${previous}${extension}`;
}

/** Splits `?query` and a written source extension off a specifier path. */
function splitSpecifier(specifier: string): { base: string; extension: string; query: string } {
  const queryAt = specifier.indexOf("?");
  const bare = queryAt === -1 ? specifier : specifier.slice(0, queryAt);
  const query = queryAt === -1 ? "" : specifier.slice(queryAt);
  const extension = SOURCE_EXTENSION.exec(bare)?.[0] ?? "";
  return { base: bare.slice(0, bare.length - extension.length), extension, query };
}

function relativeSpecifier(fromDir: string, target: string): string {
  const relative = path.posix.relative(fromDir, target);
  return relative.startsWith(".") ? relative : `./${relative}`;
}

/** The new text of one specifier, or `null` when it does not change. */
function rewriteSpecifier(specifier: string, file: string, previous: string, map: PathMap): string | null {
  const { base, extension, query } = splitSpecifier(specifier);
  if (base.startsWith(ALIAS)) {
    const mapped = mapPath(base.slice(ALIAS.length), map);
    return mapped === null ? null : `${ALIAS}${mapped}${extension}${query}`;
  }
  if (!base.startsWith(".")) return null;
  const target = path.posix.normalize(path.posix.join(path.posix.dirname(previous), base));
  const moved = mapPath(target, map) ?? target;
  const rewritten = `${relativeSpecifier(path.posix.dirname(file), moved)}${extension}${query}`;
  return rewritten === specifier ? null : rewritten;
}

/** Every module-specifier string literal of a source: imports, re-exports, `import()`, import types, `vi.mock`. */
function specifierLiterals(file: string, source: string): ts.StringLiteralLike[] {
  const kind = file.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  const sourceFile = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, kind);
  const found: ts.StringLiteralLike[] = [];
  const add = (node: ts.Node | undefined) => {
    if (node !== undefined && ts.isStringLiteralLike(node)) found.push(node);
  };
  const visit = (node: ts.Node): void => {
    if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) {
      add(node.moduleSpecifier);
    } else if (ts.isImportTypeNode(node) && ts.isLiteralTypeNode(node.argument)) {
      add(node.argument.literal);
    } else if (ts.isCallExpression(node)) {
      const callee = node.expression;
      const isImport = callee.kind === ts.SyntaxKind.ImportKeyword;
      const isRequire = ts.isIdentifier(callee) && callee.text === "require";
      const isMock =
        ts.isPropertyAccessExpression(callee) &&
        ts.isIdentifier(callee.expression) &&
        callee.expression.text === "vi" &&
        MOCK_CALLS.has(callee.name.text);
      if (isImport || isRequire || isMock) add(node.arguments[0]);
    }
    ts.forEachChild(node, visit);
  };
  visit(sourceFile);
  return found;
}

/**
 * Rewrites the module specifiers of `source`, a file now at `file` (`src/`-relative), for the moves in
 * `map`. A moved file's relative imports are resolved from its previous location.
 */
export function rewriteImports(source: string, file: string, map: PathMap): string {
  const previous = previousLocation(file, map);
  const edits = specifierLiterals(file, source)
    .map((literal) => ({ literal, text: rewriteSpecifier(literal.text, file, previous, map) }))
    .filter((edit): edit is { literal: ts.StringLiteralLike; text: string } => edit.text !== null)
    .sort((a, b) => b.literal.getStart() - a.literal.getStart());
  let result = source;
  for (const { literal, text } of edits) {
    // Keep the original quotes: replace only what sits between them.
    const start = literal.getStart() + 1;
    const end = literal.getEnd() - 1;
    result = `${result.slice(0, start)}${text}${result.slice(end)}`;
  }
  return result;
}
