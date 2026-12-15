/**
 * UI architecture rules R1–R10 (TECHNICAL.md §5, "Frontend architecture"), strict: any violation fails.
 *
 * Every import of every `.ts`/`.tsx` under `src/` is parsed with the TypeScript compiler API: static
 * imports and re-exports (with `import type` / all-`type` specifiers as type-only), dynamic `import()`,
 * `typeof import()` types and `vi.mock`-family call sites. Inside `vi.mock("<adapter>", factory)`,
 * `typeof import("<adapter>")` and `import("<adapter>.fake")` are part of the mock: the mock of an adapter
 * is made from that adapter's fake. Violations are stable strings `R<n> | <from> → <to>` (paths relative to
 * `src/`, packages by specifier, R7 by feature name).
 */
import path from "node:path";
import ts from "typescript";
import { describe, expect, it } from "vitest";
import { filesUnder, readSources, UI_SRC } from "./sourceTree";

// ---------------------------------------------------------------------------------------------
// Imports
// ---------------------------------------------------------------------------------------------

type ImportKind = "value" | "type" | "mock";

interface Edge {
  readonly from: string;
  /** `src/`-relative path for internal modules, the specifier for packages. */
  readonly to: string;
  readonly internal: boolean;
  readonly kind: ImportKind;
}

const MOCK_CALLS = new Set(["mock", "doMock", "unmock", "doUnmock", "importActual", "importMock"]);

function stringArgument(node: ts.Node | undefined): string | null {
  return node !== undefined && ts.isStringLiteralLike(node) ? node.text : null;
}

function isTypeOnlyImport(node: ts.ImportDeclaration): boolean {
  const clause = node.importClause;
  if (clause === undefined) return false;
  if (clause.phaseModifier === ts.SyntaxKind.TypeKeyword) return true;
  const named = clause.namedBindings;
  return (
    clause.name === undefined &&
    named !== undefined &&
    ts.isNamedImports(named) &&
    named.elements.length > 0 &&
    named.elements.every((element) => element.isTypeOnly)
  );
}

function isTypeOnlyExport(node: ts.ExportDeclaration): boolean {
  if (node.isTypeOnly) return true;
  const named = node.exportClause;
  return (
    named !== undefined &&
    ts.isNamedExports(named) &&
    named.elements.length > 0 &&
    named.elements.every((element) => element.isTypeOnly)
  );
}

/** Every module specifier a file names, with how it uses it. */
function importsOf(file: string, source: string): { specifier: string; kind: ImportKind }[] {
  const kind = file.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  const sourceFile = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, false, kind);
  const found: { specifier: string; kind: ImportKind }[] = [];
  const add = (specifier: string | null, how: ImportKind) => {
    if (specifier !== null) found.push({ specifier, kind: how });
  };

  // Inside a `vi.mock("x", factory)`, `typeof import("x")` (for `importOriginal`) is part of the mock, and
  // so is `import("x.fake")`: the mock of an adapter is made from that adapter's fake.
  const visit = (node: ts.Node, mocked: string | null): void => {
    if (ts.isImportDeclaration(node)) {
      add(stringArgument(node.moduleSpecifier), isTypeOnlyImport(node) ? "type" : "value");
    } else if (ts.isExportDeclaration(node) && node.moduleSpecifier !== undefined) {
      add(stringArgument(node.moduleSpecifier), isTypeOnlyExport(node) ? "type" : "value");
    } else if (ts.isImportTypeNode(node)) {
      const argument = node.argument;
      if (ts.isLiteralTypeNode(argument)) {
        const specifier = stringArgument(argument.literal);
        add(specifier, specifier !== null && specifier === mocked ? "mock" : "type");
      }
    } else if (ts.isCallExpression(node)) {
      const callee = node.expression;
      if (callee.kind === ts.SyntaxKind.ImportKeyword) {
        const specifier = stringArgument(node.arguments[0]);
        add(specifier, mocked !== null && specifier === `${mocked}.fake` ? "mock" : "value");
      } else if (
        ts.isPropertyAccessExpression(callee) &&
        ts.isIdentifier(callee.expression) &&
        callee.expression.text === "vi" &&
        MOCK_CALLS.has(callee.name.text)
      ) {
        const target = node.arguments[0];
        // `vi.mock(import("x"), …)` names its module through the import call: still a mock.
        const viaImport =
          target !== undefined && ts.isCallExpression(target) && target.expression.kind === ts.SyntaxKind.ImportKeyword
            ? target.arguments[0]
            : target;
        const specifier = stringArgument(viaImport);
        add(specifier, "mock");
        node.typeArguments?.forEach((child) => {
          visit(child, specifier);
        });
        node.arguments.slice(1).forEach((child) => {
          visit(child, specifier);
        });
        return;
      }
    }
    ts.forEachChild(node, (child) => {
      visit(child, mocked);
    });
  };
  visit(sourceFile, null);
  return found;
}

const RESOLVE_SUFFIXES = ["", ".ts", ".tsx", ".d.ts", "/index.ts", "/index.tsx"];

function resolve(from: string, specifier: string, files: ReadonlySet<string>): Edge["to"] | null {
  const bare = specifier.replace(/\?.*$/, "");
  let base: string;
  if (bare.startsWith("@/")) base = bare.slice(2);
  else if (bare.startsWith(".")) base = path.posix.normalize(path.posix.join(path.posix.dirname(from), bare));
  else return null;
  for (const suffix of RESOLVE_SUFFIXES) {
    if (files.has(base + suffix)) return base + suffix;
  }
  // Assets (`.css`, `?raw` SVG…) and missing files keep their written path.
  return base;
}

function edgesOf(sources: ReadonlyMap<string, string>): Edge[] {
  const files = new Set(sources.keys());
  const edges: Edge[] = [];
  for (const [from, source] of sources) {
    if (placeOf(from).area === "bindings") continue; // generated, never edited
    for (const { specifier, kind } of importsOf(from, source)) {
      const resolved = resolve(from, specifier, files);
      edges.push(
        resolved === null
          ? { from, to: specifier, internal: false, kind }
          : { from, to: resolved, internal: true, kind },
      );
    }
  }
  return edges;
}

// ---------------------------------------------------------------------------------------------
// Where a file sits
// ---------------------------------------------------------------------------------------------

type DsLevel = "atom" | "molecule" | "organism" | "template";
type Layer = "domain" | "adapters" | "ui" | "entry";

type Place =
  | { readonly area: "app" }
  | { readonly area: "bindings" }
  | { readonly area: "other" }
  | { readonly area: "shared"; readonly sub: string; readonly level: DsLevel | null }
  | { readonly area: "feature"; readonly feature: string; readonly layer: Layer; readonly entry: string | null };

const DS_LEVELS: Record<string, DsLevel> = {
  atoms: "atom",
  molecules: "molecule",
  organisms: "organism",
  templates: "template",
};

/** R1: which design-system levels each level may use. */
const MAY_USE: Record<DsLevel, readonly DsLevel[]> = {
  atom: [],
  molecule: ["atom"],
  organism: ["atom", "molecule", "organism"],
  template: ["atom", "molecule", "organism", "template"],
};

/** R10: what `src/` holds, what `shared/` holds, and the fixed shape of a feature. */
const SRC_ROOT = new Set(["app", "features", "shared", "bindings.ts", "index.css"]);
const SHARED_FOLDERS = new Set(["adapters", "hooks", "i18n", "lib", "shortcuts", "state", "testing", "ui"]);
const FEATURE_LAYERS = new Set<string>(["domain", "adapters", "ui"]);
const FEATURE_ENTRIES = new Set(["index.ts", "i18n.ts", "testing.ts"]);
const FEATURE_UI_FOLDERS = new Set(["components", "hooks", "stores", "actions", "i18n"]);

function stripExtension(name: string): string {
  return name.replace(/(\.d)?\.tsx?$/, "");
}

function featurePlace(feature: string, rest: readonly string[]): Place {
  const [head, ...tail] = rest;
  if (head === undefined) return { area: "other" };
  if (tail.length === 0) return { area: "feature", feature, layer: "entry", entry: stripExtension(head) };
  // A folder outside the fixed layers is reported by R10; its imports are checked as `ui`.
  const layer: Layer = FEATURE_LAYERS.has(head) ? (head as Layer) : "ui";
  return { area: "feature", feature, layer, entry: null };
}

function placeOf(file: string): Place {
  const segments = file.split("/");
  const [first, second, third] = segments;
  if (file === "bindings.ts") return { area: "bindings" };
  if (first === "app" && segments.length > 1) return { area: "app" };
  if (first === "shared" && segments.length > 1) {
    const sub = segments.length > 2 ? (second ?? "") : "";
    // In `shared/ui/`, a level folder classifies everything under it; anything else is outside the
    // design system (reported by R1).
    const level = sub === "ui" && segments.length > 3 && third !== undefined ? (DS_LEVELS[third] ?? null) : null;
    return { area: "shared", sub, level };
  }
  if (first === "features" && second !== undefined) return featurePlace(second, segments.slice(2));
  return { area: "other" };
}

/** R10: whether a file (any kind) sits where the source layout puts files. */
function inSourceLayout(file: string): boolean {
  const segments = file.split("/");
  const [first, second, third, fourth] = segments;
  if (first === undefined || !SRC_ROOT.has(first)) return false;
  if (first === "bindings.ts" || first === "index.css") return segments.length === 1;
  if (segments.length === 1) return false;
  if (first === "app") return true;
  if (first === "shared") return second !== undefined && SHARED_FOLDERS.has(second) && segments.length > 2;
  // features/<x>/…
  if (third === undefined) return false;
  if (segments.length === 3) return FEATURE_ENTRIES.has(third);
  if (third === "ui") return fourth !== undefined && FEATURE_UI_FOLDERS.has(fourth) && segments.length > 4;
  return FEATURE_LAYERS.has(third);
}

function isTest(file: string): boolean {
  return /\.(test|spec)\.tsx?$/.test(file);
}

/** R9: modules only tests may import. */
function isTestOnlyModule(file: string): boolean {
  const name = path.posix.basename(file);
  return /^testing\.tsx?$/.test(name) || /\.(fake|fixtures)\.tsx?$/.test(name);
}

function isTestSupport(file: string): boolean {
  return (
    isTest(file) || isTestOnlyModule(file) || file.startsWith("shared/testing/") || file.startsWith("app/testing/")
  );
}

// ---------------------------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------------------------

const DS_PACKAGES = [
  /^react(-dom)?(\/|$)/,
  /^radix-ui(\/|$)/,
  /^@radix-ui\//,
  /^lucide-react(\/|$)/,
  /^class-variance-authority(\/|$)/,
  /^clsx(\/|$)/,
  /^tailwind-merge(\/|$)/,
  /^cmdk(\/|$)/,
  /^codemirror(\/|$)/,
  /^@codemirror\//,
  /^@lezer\//,
  /^react-markdown(\/|$)/,
  /^remark-/,
  /^rehype-/,
  /^@tanstack\/react-virtual(\/|$)/,
];
const REACT = /^react(-dom)?(\/|$)/;
const ZUSTAND = /^zustand(\/|$)/;
const I18NEXT = /^(react-)?i18next(\/|$)/;

function isPlatform(edge: Edge, to: Place): boolean {
  return edge.internal ? to.area === "bindings" : edge.to.startsWith("@tauri-apps/");
}

function isSharedAdapters(place: Place): boolean {
  return place.area === "shared" && place.sub === "adapters";
}

function isPublicEntry(place: Place, entry: string): boolean {
  return place.area === "feature" && place.layer === "entry" && place.entry === entry;
}

/** R1–R6, R8, R9 for one import. R7 needs the whole graph; R10 looks at paths only. */
function edgeViolations(edge: Edge): string[] {
  const from = placeOf(edge.from);
  const to: Place = edge.internal ? placeOf(edge.to) : { area: "other" };
  const test = isTestSupport(edge.from);
  const rules: string[] = [];

  // R1 and R2: the design system composes by level and stays pure (production code only).
  const fromLevel = from.area === "shared" && !test ? from.level : null;
  const toLevel = to.area === "shared" ? to.level : null;
  if (fromLevel !== null) {
    if (toLevel !== null) {
      if (!MAY_USE[fromLevel].includes(toLevel)) rules.push("R1");
    } else if (edge.internal) {
      if (!(to.area === "shared" && (to.sub === "lib" || to.sub === "hooks"))) rules.push("R2");
    } else if (!DS_PACKAGES.some((pattern) => pattern.test(edge.to))) {
      rules.push("R2");
    }
  }

  // R3: shared knows no feature and no app.
  if (from.area === "shared" && (to.area === "feature" || to.area === "app")) rules.push("R3");

  // R4: layers inside a feature (production value imports; types may come from anywhere).
  if (from.area === "feature" && !test && edge.kind === "value" && !isPlatform(edge, to)) {
    if (from.layer === "domain") {
      const allowed = edge.internal
        ? (to.area === "feature" && to.feature === from.feature && to.layer === "domain") ||
          (to.area === "shared" && to.sub === "lib")
        : !(REACT.test(edge.to) || ZUSTAND.test(edge.to) || I18NEXT.test(edge.to));
      if (!allowed) rules.push("R4");
    } else if (from.layer === "adapters") {
      const allowed = edge.internal
        ? (to.area === "feature" && (to.layer === "domain" || to.layer === "adapters")) ||
          isSharedAdapters(to) ||
          (to.area === "shared" && to.sub === "lib")
        : !(REACT.test(edge.to) || ZUSTAND.test(edge.to));
      if (!allowed) rules.push("R4");
    }
  }

  // R5: platform values only in adapters (`import type` from the bindings is fine everywhere).
  if (!test && edge.kind === "value" && isPlatform(edge, to)) {
    const adapters = (from.area === "feature" && from.layer === "adapters") || isSharedAdapters(from);
    if (!adapters) rules.push("R5");
  }

  // R6: between features only public entries.
  if ((from.area === "feature" || from.area === "app") && to.area === "feature") {
    const crossing = from.area === "app" || from.feature !== to.feature;
    const allowed =
      isPublicEntry(to, "index") ||
      (test && isPublicEntry(to, "testing")) ||
      (test && edge.kind === "mock" && to.layer === "adapters") ||
      (from.area === "app" && edge.from.startsWith("app/i18n/") && isPublicEntry(to, "i18n"));
    if (crossing && !allowed) rules.push("R6");
  }

  // R8: workbench and app are sinks.
  const intoApp = to.area === "app" && from.area !== "app";
  const intoWorkbench =
    to.area === "feature" &&
    to.feature === "workbench" &&
    from.area !== "app" &&
    !(from.area === "feature" && from.feature === "workbench");
  if (intoApp || intoWorkbench) rules.push("R8");

  // R9: fakes, fixtures and testing entries are test-only.
  if (edge.internal && isTestOnlyModule(edge.to) && !test) rules.push("R9");

  return rules;
}

/** R7: every feature-to-feature edge that sits inside a cycle (production imports only). */
function cycleViolations(edges: readonly Edge[]): string[] {
  const graph = new Map<string, Set<string>>();
  for (const edge of edges) {
    if (!edge.internal || edge.kind === "mock" || isTestSupport(edge.from)) continue;
    const from = placeOf(edge.from);
    const to = placeOf(edge.to);
    if (from.area !== "feature" || to.area !== "feature" || from.feature === to.feature) continue;
    const targets = graph.get(from.feature) ?? new Set<string>();
    targets.add(to.feature);
    graph.set(from.feature, targets);
  }

  // Tarjan's strongly connected components.
  const index = new Map<string, number>();
  const low = new Map<string, number>();
  const component = new Map<string, number>();
  const stack: string[] = [];
  const onStack = new Set<string>();
  let counter = 0;
  let components = 0;
  const connect = (node: string): void => {
    index.set(node, counter);
    low.set(node, counter);
    counter += 1;
    stack.push(node);
    onStack.add(node);
    for (const next of graph.get(node) ?? []) {
      if (!index.has(next)) {
        connect(next);
        low.set(node, Math.min(low.get(node) ?? 0, low.get(next) ?? 0));
      } else if (onStack.has(next)) {
        low.set(node, Math.min(low.get(node) ?? 0, index.get(next) ?? 0));
      }
    }
    if (low.get(node) === index.get(node)) {
      let member: string | undefined;
      do {
        member = stack.pop();
        if (member === undefined) break;
        onStack.delete(member);
        component.set(member, components);
      } while (member !== node);
      components += 1;
    }
  };
  for (const node of graph.keys()) if (!index.has(node)) connect(node);

  const violations: string[] = [];
  for (const [from, targets] of graph) {
    for (const to of targets) {
      if (component.get(from) === component.get(to)) violations.push(`R7 | ${from} → ${to}`);
    }
  }
  return violations;
}

const OUTSIDE_LEVELS = "(code outside a level folder)";
const OUTSIDE_LAYOUT = "(outside the source layout)";

/** R1: design-system code lives in a level folder of `shared/ui/`. */
function designSystemPlacementViolations(sources: ReadonlyMap<string, string>): string[] {
  const violations: string[] = [];
  for (const file of sources.keys()) {
    const place = placeOf(file);
    if (place.area !== "shared" || place.sub !== "ui" || isTestSupport(file)) continue;
    if (place.level === null) violations.push(`R1 | ${file} → ${OUTSIDE_LEVELS}`);
  }
  return violations;
}

/**
 * R10: `src/` holds only `app/`, `features/`, `shared/`, `bindings.ts` and `index.css`; `shared/` only its
 * fixed folders; a feature only its entries (`index.ts`, `i18n.ts`, `testing.ts`), `domain/`, `adapters/`
 * and `ui/{components,hooks,stores,actions,i18n}/`. Checks every file, not only code.
 */
function layoutViolations(files: Iterable<string>): string[] {
  return [...files].filter((file) => !inSourceLayout(file)).map((file) => `R10 | ${file} → ${OUTSIDE_LAYOUT}`);
}

/**
 * All violations of R1–R10 in a set of `src/`-relative sources (and other files, for R10), sorted and
 * without duplicates.
 */
function analyze(sources: ReadonlyMap<string, string>, otherFiles: readonly string[] = []): string[] {
  const edges = edgesOf(sources);
  const found = new Set([
    ...cycleViolations(edges),
    ...designSystemPlacementViolations(sources),
    ...layoutViolations([...sources.keys(), ...otherFiles]),
  ]);
  for (const edge of edges) {
    for (const rule of edgeViolations(edge)) found.add(`${rule} | ${edge.from} → ${edge.to}`);
  }
  return [...found].sort();
}

/** Every internal module `start` loads at run time (value imports, followed), itself included. */
function valueClosure(edges: readonly Edge[], start: string): string[] {
  const seen = new Set([start]);
  const queue = [start];
  for (let file = queue.shift(); file !== undefined; file = queue.shift()) {
    for (const edge of edges) {
      if (edge.from !== file || !edge.internal || edge.kind !== "value" || seen.has(edge.to)) continue;
      seen.add(edge.to);
      queue.push(edge.to);
    }
  }
  return [...seen].sort();
}

/** The elements a feature opens a dialog with; what they hold is the dialog's body. */
const DIALOG_BODIES = new Set(["DialogContent", "CommandDialog"]);

/** Where a feature draws a dialog's body with no `DialogBoundary` in it (TECHNICAL.md §5, Render errors). */
function unboundedDialogs(sources: ReadonlyMap<string, string>): string[] {
  const found: string[] = [];
  for (const [file, source] of sources) {
    if (!file.startsWith("features/") || !file.endsWith(".tsx") || isTestSupport(file)) continue;
    const sourceFile = ts.createSourceFile(file, source, ts.ScriptTarget.Latest, false, ts.ScriptKind.TSX);
    const tagOf = (node: ts.Node) => (ts.isJsxElement(node) ? node.openingElement.tagName.getText(sourceFile) : null);
    const isBounded = (node: ts.Node): boolean =>
      tagOf(node) === "DialogBoundary" || (ts.forEachChild(node, (child) => isBounded(child) || undefined) ?? false);
    const visit = (node: ts.Node): void => {
      const tag = tagOf(node);
      if (tag !== null && DIALOG_BODIES.has(tag) && !isBounded(node)) found.push(`${file}: <${tag}>`);
      ts.forEachChild(node, visit);
    };
    visit(sourceFile);
  }
  return found;
}

// ---------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------

function violationsOf(files: Record<string, string>, otherFiles: readonly string[] = []): string[] {
  return analyze(new Map(Object.entries(files)), otherFiles);
}

describe("architecture rules on fixtures", () => {
  it("R1: an atom importing a molecule is reported; a molecule importing an atom is not", () => {
    expect(
      violationsOf({
        "shared/ui/atoms/badge.tsx": `import { Alert } from "@/shared/ui/molecules/alert";`,
        "shared/ui/molecules/alert.tsx": `import { Badge } from "../atoms/badge";`,
      }),
    ).toEqual(["R1 | shared/ui/atoms/badge.tsx → shared/ui/molecules/alert.tsx"]);
  });

  it("R1: design-system code outside a level folder is reported, and so is a level importing it", () => {
    expect(
      violationsOf({
        "shared/ui/atoms/button.tsx": `import { cn } from "@/shared/lib/utils";`,
        "shared/lib/utils.ts": "",
        "shared/ui/button.ts": `export * from "./atoms/button";`,
        "shared/ui/widgets/x.tsx": `export const X = 1;`,
        "shared/ui/molecules/field.tsx": `import { Button } from "@/shared/ui/button";`,
        "shared/ui/molecules/field.test.tsx": `import { Field } from "./field";`,
      }),
    ).toEqual([
      "R1 | shared/ui/button.ts → (code outside a level folder)",
      "R1 | shared/ui/widgets/x.tsx → (code outside a level folder)",
      "R2 | shared/ui/molecules/field.tsx → shared/ui/button.ts",
    ]);
  });

  it("R2: the design system takes text through props and uses only allowed packages", () => {
    expect(
      violationsOf({
        "shared/ui/molecules/notice.tsx": [
          `import { useTranslation } from "react-i18next";`,
          `import { cn } from "@/shared/lib/utils";`,
          `import { showToast } from "@/shared/state/toasts";`,
          `import { Popover } from "radix-ui";`,
        ].join("\n"),
        "shared/lib/utils.ts": "",
        "shared/state/toasts.ts": "",
        "shared/ui/molecules/notice.test.tsx": `import { render } from "@testing-library/react";`,
      }),
    ).toEqual([
      "R2 | shared/ui/molecules/notice.tsx → react-i18next",
      "R2 | shared/ui/molecules/notice.tsx → shared/state/toasts.ts",
    ]);
  });

  it("R3: shared importing a feature or the app is reported, from its tests too", () => {
    expect(
      violationsOf({
        "shared/lib/format.ts": `import { useSessionsStore } from "@/features/sessions/ui/stores/sessionsStore";`,
        "shared/testing/renderApp.tsx": `import { App } from "@/app/App";`,
        "features/sessions/ui/stores/sessionsStore.ts": "",
        "app/App.tsx": "",
      }),
    ).toEqual([
      "R3 | shared/lib/format.ts → features/sessions/ui/stores/sessionsStore.ts",
      "R3 | shared/testing/renderApp.tsx → app/App.tsx",
      "R8 | shared/testing/renderApp.tsx → app/App.tsx",
    ]);
  });

  it("R4: adapters use no store or react; domain imports values only from its domain and shared/lib", () => {
    expect(
      violationsOf({
        "features/runs/adapters/runsApi.ts": [
          `import { useRunsStore } from "../ui/stores/runsStore";`,
          `import type { RunsState } from "../ui/stores/runsStore";`,
          `import { useEffect } from "react";`,
          `import { cn } from "@/shared/lib/utils";`,
        ].join("\n"),
        "features/runs/ui/stores/runsStore.ts": "",
        "shared/lib/utils.ts": "",
        "features/runs/domain/run.ts": [
          `import { create } from "zustand";`,
          `import type { RunsState } from "@/features/runs/ui/stores/runsStore";`,
          `import { port } from "./port";`,
        ].join("\n"),
        "features/runs/domain/port.ts": "",
      }),
    ).toEqual([
      "R4 | features/runs/adapters/runsApi.ts → features/runs/ui/stores/runsStore.ts",
      "R4 | features/runs/adapters/runsApi.ts → react",
      "R4 | features/runs/domain/run.ts → zustand",
    ]);
  });

  it("R5: a component value-importing the bindings or Tauri is reported; type imports are not", () => {
    expect(
      violationsOf({
        "bindings.ts": `import { invoke } from "@tauri-apps/api/core";`,
        "features/runs/ui/components/RunPane.tsx": [
          `import { commands } from "@/bindings";`,
          `import type { Run } from "@/bindings";`,
          `import { type RunStatus } from "@/bindings";`,
          `import { listen } from "@tauri-apps/api/event";`,
        ].join("\n"),
        "features/runs/adapters/runsApi.ts": `import { commands } from "@/bindings";\nimport { listen } from "@tauri-apps/api/event";`,
        "shared/adapters/opener.ts": `import { openUrl } from "@tauri-apps/plugin-opener";`,
        "features/runs/ui/components/RunPane.test.tsx": `import { commands } from "@/bindings";`,
      }),
    ).toEqual([
      "R5 | features/runs/ui/components/RunPane.tsx → @tauri-apps/api/event",
      "R5 | features/runs/ui/components/RunPane.tsx → bindings.ts",
    ]);
  });

  it("R6: a deep cross-feature import is reported; public entries, testing and mocked adapters are not", () => {
    expect(
      violationsOf({
        "features/sessions/index.ts": "",
        "features/sessions/testing.ts": "",
        "features/sessions/adapters/sessionsApi.ts": "",
        "features/sessions/ui/stores/sessionsStore.ts": "",
        "features/runs/ui/components/RunPane.tsx": [
          `import { useSessionsStore } from "@/features/sessions/ui/stores/sessionsStore";`,
          `import { sessionName } from "@/features/sessions";`,
          `const lazy = () => import("@/features/sessions/adapters/sessionsApi");`,
        ].join("\n"),
        "features/runs/ui/components/RunPane.test.tsx": [
          `import { fakeSession } from "@/features/sessions/testing";`,
          `vi.mock("@/features/sessions/adapters/sessionsApi");`,
          `vi.mock("@/features/sessions/ui/stores/sessionsStore");`,
          `type Api = typeof import("@/features/sessions/adapters/sessionsApi");`,
          `vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) => ({`,
          `  ...(await importOriginal<typeof import("@/features/sessions/adapters/sessionsApi")>()),`,
          `}));`,
        ].join("\n"),
        "app/App.tsx": `import { SessionList } from "@/features/sessions/ui/stores/sessionsStore";`,
        "app/i18n/resources.ts": `import { sessionsTranslations } from "@/features/sessions/i18n";`,
        "features/sessions/i18n.ts": "",
      }),
    ).toEqual([
      "R6 | app/App.tsx → features/sessions/ui/stores/sessionsStore.ts",
      "R6 | features/runs/ui/components/RunPane.test.tsx → features/sessions/adapters/sessionsApi.ts",
      "R6 | features/runs/ui/components/RunPane.test.tsx → features/sessions/ui/stores/sessionsStore.ts",
      "R6 | features/runs/ui/components/RunPane.tsx → features/sessions/adapters/sessionsApi.ts",
      "R6 | features/runs/ui/components/RunPane.tsx → features/sessions/ui/stores/sessionsStore.ts",
    ]);
  });

  it("R6: a mock of an adapter may load that adapter's fake; any other module it loads is an import", () => {
    const modules = {
      "features/sessions/adapters/sessionsApi.ts": "",
      "features/sessions/adapters/sessionsApi.fake.ts": "",
      "features/sessions/adapters/restoreApi.fake.ts": "",
      "features/sessions/ui/stores/sessionsStore.ts": "",
    };
    expect(
      violationsOf({
        ...modules,
        "features/runs/ui/components/RunPane.test.tsx": [
          `vi.mock("@/features/sessions/adapters/sessionsApi", async (importOriginal) =>`,
          `  (await import("@/features/sessions/adapters/sessionsApi.fake")).mockSessionsApi(importOriginal),`,
          `);`,
        ].join("\n"),
      }),
    ).toEqual([]);
    expect(
      violationsOf({
        ...modules,
        "features/runs/ui/components/RunPane.test.tsx": [
          `vi.mock("@/features/sessions/adapters/sessionsApi", async () => ({`,
          `  ...(await import("@/features/sessions/adapters/restoreApi.fake")),`,
          `  ...(await import("@/features/sessions/ui/stores/sessionsStore")),`,
          `}));`,
          `const lazy = () => import("@/features/sessions/adapters/sessionsApi.fake");`,
        ].join("\n"),
      }),
    ).toEqual([
      "R6 | features/runs/ui/components/RunPane.test.tsx → features/sessions/adapters/restoreApi.fake.ts",
      "R6 | features/runs/ui/components/RunPane.test.tsx → features/sessions/adapters/sessionsApi.fake.ts",
      "R6 | features/runs/ui/components/RunPane.test.tsx → features/sessions/ui/stores/sessionsStore.ts",
    ]);
  });

  it("R7: every feature edge inside a cycle is reported; test imports make no cycle", () => {
    expect(
      violationsOf({
        "features/sessions/index.ts": `export { RunButton } from "@/features/runs";`,
        "features/runs/index.ts": `export { useSession } from "@/features/sessions";`,
        "features/files/index.ts": `export type { Session } from "@/features/sessions";`,
        "features/sessions/ui/components/x.test.ts": `import { tree } from "@/features/files";`,
      }),
    ).toEqual(["R7 | runs → sessions", "R7 | sessions → runs"]);
  });

  it("R8: nothing imports app and no feature imports the workbench", () => {
    expect(
      violationsOf({
        "features/workbench/index.ts": `import { FileTree } from "@/features/files";`,
        "features/files/index.ts": "",
        "features/runs/ui/components/RunPane.tsx": `import { PaneGrid } from "@/features/workbench";`,
        "features/runs/ui/components/RunPane.test.tsx": `import { App } from "@/app/App";`,
        "app/App.tsx": `import { PaneGrid } from "@/features/workbench";`,
      }),
    ).toEqual([
      "R8 | features/runs/ui/components/RunPane.test.tsx → app/App.tsx",
      "R8 | features/runs/ui/components/RunPane.tsx → features/workbench/index.ts",
    ]);
  });

  it("R9: fakes, fixtures and testing entries are imported only by tests or other fakes", () => {
    expect(
      violationsOf({
        "features/runs/adapters/runsApi.fake.ts": `import { aRun } from "../domain/runs.fixtures";`,
        "features/runs/domain/runs.fixtures.ts": "",
        "features/runs/ui/stores/runsStore.ts": `import { fakeRunsApi } from "../../adapters/runsApi.fake";`,
        "features/runs/ui/stores/runsStore.test.ts": `import { fakeRunsApi } from "../../adapters/runsApi.fake";`,
        "features/runs/testing.ts": `export { fakeRunsApi } from "./adapters/runsApi.fake";`,
        "features/runs/index.ts": `export { fakeRunsApi } from "./testing";`,
      }),
    ).toEqual([
      "R9 | features/runs/index.ts → features/runs/testing.ts",
      "R9 | features/runs/ui/stores/runsStore.ts → features/runs/adapters/runsApi.fake.ts",
    ]);
  });

  it("R10: src/ holds only app, features, shared, the bindings and index.css, each in its fixed shape", () => {
    expect(
      violationsOf(
        {
          "bindings.ts": "",
          "app/main.tsx": "",
          "app/testing/appBackend.ts": "",
          "features/runs/index.ts": "",
          "features/runs/i18n.ts": "",
          "features/runs/testing.ts": "",
          "features/runs/domain/runs.ts": "",
          "features/runs/adapters/lsp/connection.ts": "",
          "features/runs/ui/components/pane/RunPane.tsx": "",
          "features/runs/ui/i18n/en.ts": "",
          "shared/lib/format.ts": "",
          "shared/testing/settle.ts": "",
          "App.tsx": "",
          "architecture.test.ts": "",
          "runs/api/runsApi.ts": "",
          "shared/format.ts": "",
          "shared/api/opener.ts": "",
          "features/runs/helpers.ts": "",
          "features/runs/store/runsStore.ts": "",
          "features/runs/ui/RunPane.tsx": "",
          "features/runs/ui/widgets/RunPane.tsx": "",
        },
        ["index.css", "app/i18n/__snapshots__/i18n.test.ts.snap", "features/files/ui/components/icons/a.svg", "logo.svg"],
      ),
    ).toEqual([
      "R10 | App.tsx → (outside the source layout)",
      "R10 | architecture.test.ts → (outside the source layout)",
      "R10 | features/runs/helpers.ts → (outside the source layout)",
      "R10 | features/runs/store/runsStore.ts → (outside the source layout)",
      "R10 | features/runs/ui/RunPane.tsx → (outside the source layout)",
      "R10 | features/runs/ui/widgets/RunPane.tsx → (outside the source layout)",
      "R10 | logo.svg → (outside the source layout)",
      "R10 | runs/api/runsApi.ts → (outside the source layout)",
      "R10 | shared/api/opener.ts → (outside the source layout)",
      "R10 | shared/format.ts → (outside the source layout)",
    ]);
  });

  it("a dialog whose body has no DialogBoundary is reported; tests and the design system are not", () => {
    const unbounded = `export const D = () => <Dialog open><DialogContent><p>text</p></DialogContent></Dialog>;`;
    expect(
      unboundedDialogs(
        new Map([
          ["features/runs/ui/components/Bare.tsx", unbounded],
          ["features/runs/ui/components/Bare.test.tsx", unbounded],
          ["shared/ui/organisms/command-dialog.tsx", unbounded],
          [
            "features/runs/ui/components/Two.tsx",
            `export const D = () => <><DialogContent><div>{open && <DialogBoundary>a</DialogBoundary>}</div></DialogContent><CommandDialog>b</CommandDialog></>;`,
          ],
        ]),
      ),
    ).toEqual(["features/runs/ui/components/Bare.tsx: <DialogContent>", "features/runs/ui/components/Two.tsx: <CommandDialog>"]);
  });

  it("places files in the target model", () => {
    expect(placeOf("features/files/adapters/filesApi.ts")).toEqual({
      area: "feature",
      feature: "files",
      layer: "adapters",
      entry: null,
    });
    expect(placeOf("features/session-sets/ui/stores/setsStore.ts")).toMatchObject({ feature: "session-sets", layer: "ui" });
    expect(placeOf("features/files/domain/openFile.ts")).toMatchObject({ layer: "domain" });
    expect(placeOf("features/files/index.ts")).toMatchObject({ feature: "files", layer: "entry", entry: "index" });
    expect(placeOf("features/files/testing.ts")).toMatchObject({ layer: "entry", entry: "testing" });
    expect(placeOf("shared/ui/organisms/dock.tsx")).toEqual({ area: "shared", sub: "ui", level: "organism" });
    expect(placeOf("shared/ui/atoms/extra/part.tsx")).toEqual({ area: "shared", sub: "ui", level: "atom" });
    expect(placeOf("shared/ui/button.ts")).toEqual({ area: "shared", sub: "ui", level: null });
    expect(placeOf("shared/adapters/opener.ts")).toEqual({ area: "shared", sub: "adapters", level: null });
    expect(placeOf("app/App.tsx")).toEqual({ area: "app" });
    expect(placeOf("app/testing/appBackend.ts")).toEqual({ area: "app" });
    expect(placeOf("bindings.ts")).toEqual({ area: "bindings" });
    expect(placeOf("sessions/store/sessionsStore.ts")).toEqual({ area: "other" });
  });
});

describe("UI architecture of src/", () => {
  const sources = readSources(UI_SRC);

  it("follows R1–R10, with no exception", () => {
    const otherFiles = filesUnder(UI_SRC).filter((file) => !sources.has(file));
    expect(analyze(sources, otherFiles), "Architecture violations (fix them; see the rules above)").toEqual([]);
  }, 30_000);

  it("has the composition root in app/ and every feature's public entry at features/<x>/index.ts", () => {
    expect(sources.has("app/App.tsx") && sources.has("app/main.tsx")).toBe(true);
    const features = new Set(
      [...sources.keys()].map(placeOf).flatMap((place) => (place.area === "feature" ? [place.feature] : [])),
    );
    expect(features.size).toBeGreaterThan(0);
    expect([...features].filter((feature) => !sources.has(`features/${feature}/index.ts`))).toEqual([]);
  });

  it("wraps the body of every feature's dialog in a DialogBoundary", () => {
    expect(unboundedDialogs(sources), "Dialogs to wrap (from @/features/layout)").toEqual([]);
  }, 30_000);

  it("keeps the settings test entry to fakes, fixtures and test helpers (bindings mocks load it)", () => {
    // A `vi.mock("@/bindings", factory)` builds its answers from these fixtures: if the entry loaded
    // production code, that code would import the bindings while they are being mocked.
    const loaded = valueClosure(edgesOf(sources), "features/settings/testing.ts");
    expect(loaded).toContain("features/settings/domain/appSettings.fixtures.ts");
    expect(loaded.filter((file) => !isTestSupport(file))).toEqual([]);
  });
});
