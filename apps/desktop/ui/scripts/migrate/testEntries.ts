/**
 * Import rewriting of tests onto the feature entries (TECHNICAL.md §5, rules R6 and R9): a test, or a
 * test helper, reaches another feature only through `@/features/<x>` (what the index exports) or
 * `@/features/<x>/testing` (everything else a test needs: fakes, fixtures, stores, adapter namespaces).
 * `vi.mock` of another feature's adapters stays as written; any other deep reference (a mock or a
 * `typeof import` of a component or store) is refused, to be fixed by hand. The rewrite returns the
 * re-exports the test entries need; `renderTestingEntry` writes them.
 */
import path from "node:path";
import ts from "typescript";
import { featureOf, isTestSupport, mergeEntryImports, targetOf, type EntryMap } from "./featureEntries.ts";

/** Per feature, what its `index.ts` re-exports under the original name → the module it comes from. */
export type PublicNames = ReadonlyMap<string, ReadonlyMap<string, string>>;

/** One re-export a feature's test entry must have: a value, a type, or a whole module (`* as name`). */
export interface TestExport {
  readonly feature: string;
  /** `src/`-relative module path, no extension. */
  readonly module: string;
  readonly name: string;
  readonly kind: "value" | "type" | "namespace";
}

const ALIAS = "@/";
const FEATURES = "features/";
const MOCK_CALLS = new Set(["mock", "doMock", "unmock", "doUnmock", "importActual", "importMock"]);
const ENTRY_FILES = new Set(["", "index", "i18n", "testing"]);
const ADAPTER_FOLDERS = new Set(["api", "adapters"]);
const SOURCE_EXTENSION = /(\.d)?\.tsx?$/;
const MAX_LINE = 120;

function parse(file: string, source: string): ts.SourceFile {
  const kind = file.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  return ts.createSourceFile(file, source, ts.ScriptTarget.Latest, true, kind);
}

/** Another feature's module that is not one of its entries, as seen from `file`; `null` otherwise. */
function deepTarget(specifier: string, file: string, entries: EntryMap): Deep | null {
  const module = targetOf(specifier, file);
  if (module === null) return null;
  const owner = featureOf(module, entries);
  if (owner === null || ENTRY_FILES.has(owner.rest)) return null;
  const from = featureOf(file.replace(SOURCE_EXTENSION, ""), entries);
  if (from?.feature === owner.feature) return null;
  return { feature: owner.feature, module, rest: owner.rest };
}

function isMockCall(node: ts.CallExpression): boolean {
  const callee = node.expression;
  return (
    ts.isPropertyAccessExpression(callee) &&
    ts.isIdentifier(callee.expression) &&
    callee.expression.text === "vi" &&
    MOCK_CALLS.has(callee.name.text)
  );
}

/**
 * Throws on a deep reference that is not an import declaration, a mock of an adapter, nor the fake a
 * mock of an adapter is made from (`import("<adapter>.fake")` inside `vi.mock("<adapter>", …)`).
 */
function checkOtherReferences(sourceFile: ts.SourceFile, file: string, entries: EntryMap): void {
  const check = (literal: ts.Node | undefined, allowAdapter: boolean) => {
    if (literal === undefined || !ts.isStringLiteralLike(literal)) return;
    const deep = deepTarget(literal.text, file, entries);
    if (deep === null) return;
    const adapter = ADAPTER_FOLDERS.has(deep.rest.split("/")[0] ?? "");
    if (!(allowAdapter && adapter)) throw new Error(`${file}: deep reference to ${deep.module}`);
  };
  const visit = (node: ts.Node, mocked: string | null): void => {
    let inside = mocked;
    if (ts.isImportTypeNode(node) && ts.isLiteralTypeNode(node.argument)) {
      check(node.argument.literal, mocked !== null);
    } else if (ts.isCallExpression(node)) {
      if (isMockCall(node)) {
        const target = node.arguments[0];
        const viaImport =
          target !== undefined && ts.isCallExpression(target) && target.expression.kind === ts.SyntaxKind.ImportKeyword
            ? target.arguments[0]
            : target;
        check(viaImport, true);
        inside = viaImport !== undefined && ts.isStringLiteralLike(viaImport) ? viaImport.text : "";
      } else if (node.expression.kind === ts.SyntaxKind.ImportKeyword) {
        // A module a mock factory loads is a value import, unless it is the mocked adapter's fake.
        const loaded = node.arguments[0];
        const ownFake = mocked !== null && loaded !== undefined && ts.isStringLiteralLike(loaded) && loaded.text === `${mocked}.fake`;
        check(loaded, ownFake);
      }
    } else if (ts.isExportDeclaration(node) && node.moduleSpecifier !== undefined) {
      check(node.moduleSpecifier, false);
    }
    ts.forEachChild(node, (child) => {
      visit(child, inside);
    });
  };
  visit(sourceFile, null);
}

/**
 * In `vi.mock("<adapter>", factory)`, `(await import("<test entry>")).<name>` where `<name>` comes from
 * the adapter's own fake: the factory loads that fake instead. A factory that loads a test entry loads
 * whatever else the entry carries while the adapter is still being mocked, and those modules would
 * keep the real adapter.
 */
function factoryFakeEdits(
  sourceFile: ts.SourceFile,
  file: string,
  entries: EntryMap,
  fakeExports: ReadonlyMap<string, ReadonlySet<string>>,
): Edit[] {
  const edits: Edit[] = [];
  const inFactory = (node: ts.Node, mockTarget: ts.StringLiteralLike): void => {
    if (
      ts.isPropertyAccessExpression(node) &&
      ts.isParenthesizedExpression(node.expression) &&
      ts.isAwaitExpression(node.expression.expression) &&
      ts.isCallExpression(node.expression.expression.expression) &&
      node.expression.expression.expression.expression.kind === ts.SyntaxKind.ImportKeyword
    ) {
      const loaded = node.expression.expression.expression.arguments[0];
      const adapter = targetOf(mockTarget.text, file);
      const entry = loaded !== undefined && ts.isStringLiteralLike(loaded) ? targetOf(loaded.text, file) : null;
      const owner = entry === null ? null : featureOf(entry, entries);
      const fake = adapter === null ? undefined : fakeExports.get(`${adapter}.fake`);
      if (loaded !== undefined && owner?.rest === "testing" && fake?.has(node.name.text) === true) {
        edits.push({ start: loaded.getStart() + 1, end: loaded.getEnd() - 1, text: `${mockTarget.text}.fake` });
      }
    }
    ts.forEachChild(node, (child) => {
      inFactory(child, mockTarget);
    });
  };
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && isMockCall(node)) {
      const [target, ...factory] = node.arguments;
      if (target !== undefined && ts.isStringLiteralLike(target)) {
        for (const argument of factory) inFactory(argument, target);
      }
      return;
    }
    ts.forEachChild(node, visit);
  };
  visit(sourceFile);
  return edits;
}

function namedList(names: readonly string[]): string {
  return `{ ${names.join(", ")} }`;
}

/** The modules `source` mocks with `vi.mock` / `vi.doMock` (`src/`-relative, no extension). */
export function mockedModules(source: string, file: string): Set<string> {
  const mocked = new Set<string>();
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && isMockCall(node)) {
      const callee = node.expression as ts.PropertyAccessExpression;
      const target = node.arguments[0];
      if (["mock", "doMock"].includes(callee.name.text) && target !== undefined && ts.isStringLiteralLike(target)) {
        const module = targetOf(target.text, file);
        if (module !== null) mocked.add(module);
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(parse(file, source));
  return mocked;
}

function isAdapter(deep: { rest: string }): boolean {
  return ADAPTER_FOLDERS.has(deep.rest.split("/")[0] ?? "") && !/\.(fake|fixtures)$/.test(deep.rest);
}

/** `const <binding> = await vi.<call><typeof import("<specifier>")>("<specifier>");`, wrapped past 120. */
function adapterHandle(binding: string, call: "importMock" | "importActual", specifier: string): string {
  const head = `const ${binding} = await vi.${call}<`;
  const type = `typeof import("${specifier}")`;
  const oneLine = `${head}${type}>("${specifier}");`;
  if (oneLine.length <= MAX_LINE) return oneLine;
  const argumentLine = `${head}${type}>(`;
  if (argumentLine.length <= MAX_LINE) return [argumentLine, `  "${specifier}",`, `);`].join("\n");
  return [head, `  ${type}`, `>("${specifier}");`].join("\n");
}

interface Deep {
  readonly feature: string;
  readonly module: string;
  readonly rest: string;
}

/** Where a type of a deep module is imported from: the index when it exports it, else the test entry. */
function typeSource(deep: Deep, name: string, publicNames: PublicNames): "index" | "testing" {
  return publicNames.get(deep.feature)?.get(name) === deep.module ? "index" : "testing";
}

function importLines(
  deep: Deep,
  keyword: "import" | "import type",
  fromIndex: readonly string[],
  fromTesting: readonly string[],
): string[] {
  const entry = `${ALIAS}${FEATURES}${deep.feature}`;
  return [
    ...(fromIndex.length > 0 ? [`${keyword} ${namedList(fromIndex)} from "${entry}";`] : []),
    ...(fromTesting.length > 0 ? [`${keyword} ${namedList(fromTesting)} from "${entry}/testing";`] : []),
  ];
}

/** What replaces one deep import: import declarations, adapter handles, and the test-entry re-exports. */
interface Replacement {
  readonly text: string;
  readonly handles: string[];
  readonly exports: TestExport[];
  /** A value namespace turned into a handle: its `ns.Type` references become `Type`. */
  readonly namespace: string | null;
}

function replacementOf(
  declaration: ts.ImportDeclaration,
  deep: Deep,
  publicNames: PublicNames,
  mocked: ReadonlySet<string>,
  namespaceTypes: ReadonlyMap<string, ReadonlySet<string>>,
): Replacement {
  const clause = declaration.importClause;
  if (clause === undefined || clause.name !== undefined) {
    throw new Error(`unsupported import of ${deep.module} (side effect or default)`);
  }
  const typeOnly = clause.phaseModifier === ts.SyntaxKind.TypeKeyword;
  const keyword = typeOnly ? "import type" : "import";
  const bindings = clause.namedBindings;
  if (bindings === undefined) throw new Error(`unsupported import of ${deep.module}`);
  const specifier = `${ALIAS}${deep.module}`;
  const call = mocked.has(deep.module) ? "importMock" : "importActual";
  const exports: TestExport[] = [];

  if (ts.isNamespaceImport(bindings)) {
    const local = bindings.name.text;
    if (!typeOnly && isAdapter(deep)) {
      // The handle replaces the namespace; the types it named come from the entries.
      const fromIndex: string[] = [];
      const fromTesting: string[] = [];
      for (const name of [...(namespaceTypes.get(local) ?? [])].sort()) {
        if (typeSource(deep, name, publicNames) === "index") fromIndex.push(name);
        else {
          fromTesting.push(name);
          exports.push({ feature: deep.feature, module: deep.module, name, kind: "type" });
        }
      }
      return {
        text: importLines(deep, "import type", fromIndex, fromTesting).join("\n"),
        handles: [adapterHandle(local, call, specifier)],
        exports,
        namespace: local,
      };
    }
    if (!typeOnly) throw new Error(`unsupported namespace import of ${deep.module}`);
    const name = path.posix.basename(deep.module);
    return {
      text: `import type ${namedList([local === name ? name : `${name} as ${local}`])} from "${ALIAS}${FEATURES}${deep.feature}/testing";`,
      handles: [],
      exports: [{ feature: deep.feature, module: deep.module, name, kind: "namespace" }],
      namespace: null,
    };
  }

  const fromIndex: string[] = [];
  const fromTesting: string[] = [];
  const handleValues: string[] = [];
  for (const element of bindings.elements) {
    const imported = (element.propertyName ?? element.name).text;
    const local = element.name.text;
    const isType = typeOnly || element.isTypeOnly;
    if (!isType && isAdapter(deep)) {
      handleValues.push(imported === local ? local : `${imported}: ${local}`);
      continue;
    }
    const written = `${element.isTypeOnly ? "type " : ""}${imported === local ? local : `${imported} as ${local}`}`;
    if (typeSource(deep, imported, publicNames) === "index") {
      fromIndex.push(written);
    } else {
      fromTesting.push(written);
      exports.push({ feature: deep.feature, module: deep.module, name: imported, kind: isType ? "type" : "value" });
    }
  }
  return {
    text: importLines(deep, keyword, fromIndex, fromTesting).join("\n"),
    handles: handleValues.length > 0 ? [adapterHandle(`{ ${handleValues.join(", ")} }`, call, specifier)] : [],
    exports,
    namespace: null,
  };
}

/** Per namespace import, the `ns.Type` names its type references use. */
function namespaceTypeNames(sourceFile: ts.SourceFile): Map<string, Set<string>> {
  const names = new Map<string, Set<string>>();
  const visit = (node: ts.Node): void => {
    if (ts.isTypeReferenceNode(node) && ts.isQualifiedName(node.typeName) && ts.isIdentifier(node.typeName.left)) {
      const set = names.get(node.typeName.left.text) ?? new Set<string>();
      set.add(node.typeName.right.text);
      names.set(node.typeName.left.text, set);
    }
    ts.forEachChild(node, visit);
  };
  visit(sourceFile);
  return names;
}

/** `ns.Type` type references of the given namespaces, to rewrite as `Type`. */
function qualifiedTypeEdits(sourceFile: ts.SourceFile, namespaces: ReadonlySet<string>): Edit[] {
  const edits: Edit[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isTypeReferenceNode(node) && ts.isQualifiedName(node.typeName) && ts.isIdentifier(node.typeName.left)) {
      if (namespaces.has(node.typeName.left.text)) {
        edits.push({ start: node.typeName.getStart(), end: node.typeName.getEnd(), text: node.typeName.right.text });
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(sourceFile);
  return edits;
}

interface Edit {
  start: number;
  end: number;
  text: string;
}

function applyEdits(source: string, edits: readonly Edit[]): string {
  let result = source;
  for (const { start, end, text } of [...edits].sort((a, b) => b.start - a.start)) {
    result = `${result.slice(0, start)}${text}${result.slice(end)}`;
  }
  return result;
}

/** A replaced declaration's edit; an empty replacement drops its whole line. */
function declarationEdit(source: string, declaration: ts.ImportDeclaration, text: string): Edit {
  const start = declaration.getStart();
  const end = declaration.getEnd();
  if (text !== "") return { start, end, text };
  const lineStart = source.lastIndexOf("\n", start - 1) + 1;
  return { start: lineStart, end: source[end] === "\n" ? end + 1 : end, text: "" };
}

/**
 * `vi.mock("<adapter>")` with no factory, for the adapters given a handle: `vi.importMock` would make
 * another automock, so the call gets a factory making the same automock (`vi.mockObject`).
 */
function automockEdits(sourceFile: ts.SourceFile, file: string, handled: ReadonlySet<string>): Edit[] {
  const edits: Edit[] = [];
  for (const statement of sourceFile.statements) {
    if (!isTopLevelMock(statement)) continue;
    const call = (statement as ts.ExpressionStatement).expression as ts.CallExpression;
    const [target, ...rest] = call.arguments;
    const callee = call.expression as ts.PropertyAccessExpression;
    if (callee.name.text !== "mock" || rest.length > 0 || target === undefined || !ts.isStringLiteralLike(target)) continue;
    const module = targetOf(target.text, file);
    if (module === null || !handled.has(module)) continue;
    edits.push({
      start: target.getEnd(),
      end: target.getEnd(),
      text: ", async (importOriginal) => vi.mockObject(await importOriginal())",
    });
  }
  return edits;
}

function isTopLevelMock(statement: ts.Statement): boolean {
  return (
    ts.isExpressionStatement(statement) && ts.isCallExpression(statement.expression) && isMockCall(statement.expression)
  );
}

const HANDLES_COMMENT =
  "// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.";

/** Adds `vi` to the vitest import (or the import itself), then the handles after the imports and mocks. */
function insertHandles(file: string, source: string, handles: readonly string[]): string {
  let sourceFile = parse(file, source);
  const vitest = sourceFile.statements.find(
    (statement): statement is ts.ImportDeclaration =>
      ts.isImportDeclaration(statement) &&
      ts.isStringLiteralLike(statement.moduleSpecifier) &&
      statement.moduleSpecifier.text === "vitest",
  );
  let withVi = source;
  const named = vitest?.importClause?.namedBindings;
  if (vitest === undefined) {
    const imports = sourceFile.statements.filter(ts.isImportDeclaration);
    const last = imports[imports.length - 1];
    const at = last === undefined ? 0 : last.getEnd();
    withVi = `${source.slice(0, at)}${last === undefined ? "" : "\n"}import { vi } from "vitest";${source.slice(at)}`;
  } else if (named !== undefined && ts.isNamedImports(named) && !named.elements.some((e) => e.name.text === "vi")) {
    const names = [...named.elements.map((element) => element.getText()), "vi"].sort((a, b) =>
      a.localeCompare(b, "en", { sensitivity: "base" }),
    );
    withVi = applyEdits(source, [{ start: named.getStart(), end: named.getEnd(), text: namedList(names) }]);
  }
  sourceFile = parse(file, withVi);
  const anchors = sourceFile.statements.filter((statement) => ts.isImportDeclaration(statement) || isTopLevelMock(statement));
  const anchor = anchors[anchors.length - 1];
  const at = anchor === undefined ? 0 : anchor.getEnd();
  const block = `\n\n${HANDLES_COMMENT}\n${handles.join("\n")}`;
  return `${withVi.slice(0, at)}${block}${withVi.slice(at)}`;
}

/**
 * Rewrites the deep imports of other features in `source` (a test or test helper at `file`,
 * `src/`-relative) onto their public and test entries. Values of another feature's adapters become
 * handles of the module the test runs against: `vi.importMock` when the test, or a harness it imports
 * (`harnessMocks`: harness module → the modules it mocks), mocks it; `vi.importActual` otherwise. Mock
 * factories load the adapter's own fake (`fakeExports`: fake module → its export names) rather than a
 * test entry. Production code is returned unchanged.
 */
export function rewriteTestImports(
  source: string,
  file: string,
  entries: EntryMap,
  publicNames: PublicNames,
  harnessMocks: ReadonlyMap<string, ReadonlySet<string>> = new Map(),
  fakeExports: ReadonlyMap<string, ReadonlySet<string>> = new Map(),
): { source: string; exports: TestExport[] } {
  if (!isTestSupport(file)) return { source, exports: [] };
  const sourceFile = parse(file, source);
  checkOtherReferences(sourceFile, file, entries);

  const mocked = mockedModules(source, file);
  for (const statement of sourceFile.statements) {
    if (!ts.isImportDeclaration(statement) || !ts.isStringLiteralLike(statement.moduleSpecifier)) continue;
    const target = targetOf(statement.moduleSpecifier.text, file);
    for (const module of (target === null ? undefined : harnessMocks.get(target)) ?? []) mocked.add(module);
  }
  const namespaceTypes = namespaceTypeNames(sourceFile);

  const edits: Edit[] = [];
  const exports: TestExport[] = [];
  const handles: string[] = [];
  const namespaces = new Set<string>();
  const handled = new Set<string>();
  for (const statement of sourceFile.statements) {
    if (!ts.isImportDeclaration(statement) || !ts.isStringLiteralLike(statement.moduleSpecifier)) continue;
    const deep = deepTarget(statement.moduleSpecifier.text, file, entries);
    if (deep === null) continue;
    if (isAdapter(deep)) handled.add(deep.module);
    const replacement = replacementOf(statement, deep, publicNames, mocked, namespaceTypes);
    edits.push(declarationEdit(source, statement, replacement.text));
    exports.push(...replacement.exports);
    handles.push(...replacement.handles);
    if (replacement.namespace !== null) namespaces.add(replacement.namespace);
  }
  edits.push(...factoryFakeEdits(sourceFile, file, entries, fakeExports));
  if (edits.length === 0) return { source, exports };
  edits.push(...qualifiedTypeEdits(sourceFile, namespaces));
  edits.push(...automockEdits(sourceFile, file, handled));
  const merged = mergeEntryImports(file, applyEdits(source, edits));
  return { source: handles.length === 0 ? merged : insertHandles(file, merged, handles), exports };
}

/** What a feature's `index.ts` (at `file`) re-exports under the original name, by module. */
export function publicNamesOf(source: string, file: string): Map<string, string> {
  const names = new Map<string, string>();
  for (const statement of parse(file, source).statements) {
    if (!ts.isExportDeclaration(statement) || statement.moduleSpecifier === undefined) continue;
    if (!ts.isStringLiteralLike(statement.moduleSpecifier)) continue;
    const clause = statement.exportClause;
    if (clause === undefined || !ts.isNamedExports(clause)) continue;
    const module = targetOf(statement.moduleSpecifier.text, file);
    if (module === null) continue;
    for (const element of clause.elements) {
      if (element.propertyName === undefined) names.set(element.name.text, module);
    }
  }
  return names;
}

/** The value names a module exports (declarations and re-exports). */
export function exportNamesOf(source: string, file: string): Set<string> {
  const names = new Set<string>();
  const exported = (node: ts.Node) =>
    ts.canHaveModifiers(node) && (ts.getModifiers(node) ?? []).some((m) => m.kind === ts.SyntaxKind.ExportKeyword);
  for (const statement of parse(file, source).statements) {
    if ((ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement)) && exported(statement)) {
      if (statement.name !== undefined) names.add(statement.name.text);
    } else if (ts.isVariableStatement(statement) && exported(statement)) {
      for (const declaration of statement.declarationList.declarations) {
        if (ts.isIdentifier(declaration.name)) names.add(declaration.name.text);
      }
    } else if (ts.isExportDeclaration(statement) && !statement.isTypeOnly) {
      const clause = statement.exportClause;
      if (clause !== undefined && ts.isNamedExports(clause)) {
        for (const element of clause.elements) if (!element.isTypeOnly) names.add(element.name.text);
      }
    }
  }
  return names;
}

/** The names a test entry already exports. */
function exportedNames(source: string): Set<string> {
  const names = new Set<string>();
  for (const statement of parse("testing.ts", source).statements) {
    if (!ts.isExportDeclaration(statement)) continue;
    const clause = statement.exportClause;
    if (clause === undefined) continue;
    if (ts.isNamespaceExport(clause)) names.add(clause.name.text);
    else for (const element of clause.elements) names.add(element.name.text);
  }
  return names;
}

function formatExport(typeOnly: boolean, names: readonly string[], specifier: string): string {
  const keyword = typeOnly ? "export type" : "export";
  const line = `${keyword} ${namedList(names)} from "${specifier}";`;
  if (line.length <= MAX_LINE) return line;
  return [`${keyword} {`, ...names.map((name) => `  ${name},`), `} from "${specifier}";`].join("\n");
}

/**
 * The test entry `features/<feature>/testing.ts` with the re-exports of `requested` it lacks appended
 * (`existing` is its current text, `null` when it does not exist yet). Per module, sorted by path: the
 * namespace first, then one named re-export, values before types. A value request wins over a type one.
 */
export function renderTestingEntry(existing: string | null, feature: string, requested: readonly TestExport[]): string {
  const have = existing === null ? new Set<string>() : exportedNames(existing);
  const byModule = new Map<string, { namespace: string | null; values: Set<string>; types: Set<string> }>();
  for (const request of requested) {
    if (request.feature !== feature || have.has(request.name)) continue;
    const group = byModule.get(request.module) ?? { namespace: null, values: new Set(), types: new Set() };
    if (request.kind === "namespace") group.namespace = request.name;
    else if (request.kind === "value") group.values.add(request.name);
    else group.types.add(request.name);
    byModule.set(request.module, group);
  }
  const lines: string[] = [];
  for (const module of [...byModule.keys()].sort()) {
    const group = byModule.get(module);
    if (group === undefined) continue;
    const specifier = path.posix.relative(`${FEATURES}${feature}`, module);
    if (group.namespace !== null) lines.push(`export type * as ${group.namespace} from "${specifier}";`);
    const values = [...group.values].sort();
    const types = [...group.types].filter((name) => !group.values.has(name)).sort();
    if (values.length > 0) {
      lines.push(formatExport(false, [...values, ...types.map((name) => `type ${name}`)], specifier));
    } else if (types.length > 0) {
      lines.push(formatExport(true, types, specifier));
    }
  }
  const head =
    existing === null
      ? `/** Test entry of the ${feature} feature (R6, R9): fakes, fixtures, and what other tests drive. */\n`
      : existing.endsWith("\n")
        ? existing
        : `${existing}\n`;
  return lines.length === 0 ? head : `${head}${lines.join("\n")}\n`;
}
