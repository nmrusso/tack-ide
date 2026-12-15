import { describe, expect, it } from "vitest";
import { exportNamesOf, mockedModules, publicNamesOf, renderTestingEntry, rewriteTestImports, type PublicNames } from "./testEntries";

const ENTRIES = {
  sessions: "sessions",
  "sessions/sets": "session-sets",
  "sessions/status": "session-status",
  terminals: "terminals",
  files: "files",
};

/** What `features/<x>/index.ts` exports, by name, with the module each comes from. */
const PUBLIC: PublicNames = new Map([
  [
    "sessions",
    new Map([
      ["useSessionsStore", "sessions/store/sessionsStore"],
      ["SessionView", "sessions/api/sessionsApi"],
    ]),
  ],
  ["terminals", new Map([["TerminalView", "terminals/components/TerminalView"]])],
]);

describe("rewriteTestImports", () => {
  it("points a test's deep named imports at the public entry, or at the test entry when the index lacks them", () => {
    const { source, exports } = rewriteTestImports(
      [
        `import { describe } from "vitest";`,
        `import { useSessionsStore, sessionMoves } from "@/sessions/store/sessionsStore";`,
        `import { resetTerminalPool } from "../../terminals/components/terminalPool";`,
        `import { TerminalView } from "@/terminals/components/TerminalView";`,
      ].join("\n"),
      "runs/components/runs.test.tsx",
      ENTRIES,
      PUBLIC,
    );
    expect(source).toBe(
      [
        `import { describe } from "vitest";`,
        `import { useSessionsStore } from "@/features/sessions";`,
        `import { sessionMoves } from "@/features/sessions/testing";`,
        `import { resetTerminalPool } from "@/features/terminals/testing";`,
        `import { TerminalView } from "@/features/terminals";`,
      ].join("\n"),
    );
    expect(exports).toEqual([
      { feature: "sessions", module: "sessions/store/sessionsStore", name: "sessionMoves", kind: "value" },
      { feature: "terminals", module: "terminals/components/terminalPool", name: "resetTerminalPool", kind: "value" },
    ]);
  });

  it("takes another feature's adapters from the mocks (vi.importMock), or as they are when nothing mocks them", () => {
    const { source, exports } = rewriteTestImports(
      [
        `import { resetAppBackend } from "@/app/testing/appBackend";`,
        `import { describe } from "vitest";`,
        `import * as sessionsApi from "@/sessions/api/sessionsApi";`,
        `import * as statusApi from "@/sessions/status/api/sessionStatusApi";`,
        `import { isSetsCommandError, listSets as sets } from "@/sessions/sets/api/sessionSetsApi";`,
        `import { session } from "@/sessions/testing";`,
        ``,
        `vi.mock("@/sessions/api/sessionsApi");`,
        ``,
        `function aSession(): sessionsApi.SessionView {`,
        `  return session(sessionsApi.terminalIdOf("s-1")) as sessionsApi.SessionView & statusApi.Status;`,
        `}`,
        `type Api = typeof sessionsApi;`,
      ].join("\n"),
      "app/App.test.tsx",
      ENTRIES,
      PUBLIC,
      new Map([["app/testing/appBackend", new Set(["sessions/status/api/sessionStatusApi"])]]),
    );
    expect(source).toBe(
      [
        `import { resetAppBackend } from "@/app/testing/appBackend";`,
        `import { describe, vi } from "vitest";`,
        `import type { SessionView } from "@/features/sessions";`,
        `import type { Status } from "@/features/session-status/testing";`,
        `import { session } from "@/sessions/testing";`,
        ``,
        `vi.mock("@/sessions/api/sessionsApi", async (importOriginal) => vi.mockObject(await importOriginal()));`,
        ``,
        `// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.`,
        `const sessionsApi = await vi.importMock<typeof import("@/sessions/api/sessionsApi")>("@/sessions/api/sessionsApi");`,
        `const statusApi = await vi.importMock<typeof import("@/sessions/status/api/sessionStatusApi")>(`,
        `  "@/sessions/status/api/sessionStatusApi",`,
        `);`,
        `const { isSetsCommandError, listSets: sets } = await vi.importActual<`,
        `  typeof import("@/sessions/sets/api/sessionSetsApi")`,
        `>("@/sessions/sets/api/sessionSetsApi");`,
        ``,
        `function aSession(): SessionView {`,
        `  return session(sessionsApi.terminalIdOf("s-1")) as SessionView & Status;`,
        `}`,
        `type Api = typeof sessionsApi;`,
      ].join("\n"),
    );
    expect(exports).toEqual([
      { feature: "session-status", module: "sessions/status/api/sessionStatusApi", name: "Status", kind: "type" },
    ]);
  });

  it("gives an automocked adapter a factory, so its handle is the module the code under test gets", () => {
    expect(
      rewriteTestImports(
        [
          `import { vi } from "vitest";`,
          `import * as providersApi from "@/files/api/filesApi";`,
          ``,
          `vi.mock("@/files/api/filesApi");`,
        ].join("\n"),
        "runs/components/runs.test.tsx",
        ENTRIES,
        PUBLIC,
      ).source,
    ).toBe(
      [
        `import { vi } from "vitest";`,
        ``,
        `vi.mock("@/files/api/filesApi", async (importOriginal) => vi.mockObject(await importOriginal()));`,
        ``,
        `// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.`,
        `const providersApi = await vi.importMock<typeof import("@/files/api/filesApi")>("@/files/api/filesApi");`,
      ].join("\n"),
    );
  });

  it("imports a type-only module namespace from the test entry under the module's name", () => {
    const { source, exports } = rewriteTestImports(
      [`import { vi } from "vitest";`, `import type * as setsApi from "@/sessions/sets/api/sessionSetsApi";`].join("\n"),
      "app/App.test.tsx",
      ENTRIES,
      PUBLIC,
    );
    expect(source).toBe(
      [`import { vi } from "vitest";`, `import type { sessionSetsApi as setsApi } from "@/features/session-sets/testing";`].join(
        "\n",
      ),
    );
    expect(exports).toEqual([
      { feature: "session-sets", module: "sessions/sets/api/sessionSetsApi", name: "sessionSetsApi", kind: "namespace" },
    ]);
  });

  it("adds the vitest import when the test has none", () => {
    expect(
      rewriteTestImports(
        [`import { x } from "./x";`, `import * as filesApi from "@/files/api/filesApi";`, ``, `x(filesApi);`].join("\n"),
        "runs/components/x.test.ts",
        ENTRIES,
        PUBLIC,
      ).source,
    ).toBe(
      [
        `import { x } from "./x";`,
        `import { vi } from "vitest";`,
        ``,
        `// Other features' adapters: as the mocks made them (to stub and inspect their calls), or as they are.`,
        `const filesApi = await vi.importActual<typeof import("@/files/api/filesApi")>("@/files/api/filesApi");`,
        ``,
        `x(filesApi);`,
      ].join("\n"),
    );
  });

  it("makes an adapter's mock from that adapter's own fake, not through a test entry", () => {
    const fakes = new Map([
      ["sessions/api/sessionsApi.fake", new Set(["mockSessionsApi"])],
      ["terminals/api/xtermFactory.fake", new Set(["mockXtermFactory"])],
    ]);
    const source = [
      `vi.mock("@/sessions/api/sessionsApi", async (importOriginal) =>`,
      `  (await import("@/features/sessions/testing")).mockSessionsApi(importOriginal),`,
      `);`,
      `vi.mock("@/terminals/api/xtermFactory", async () => (await import("@/terminals/testing")).mockXtermFactory());`,
      `vi.mock("@/bindings", async () => quiet((await import("@/features/sessions/testing")).three()));`,
      `vi.mock("@/sessions/api/restoreApi", async () => (await import("@/features/sessions/testing")).mockRestoreApi());`,
    ].join("\n");
    expect(rewriteTestImports(source, "runs/components/runs.test.tsx", ENTRIES, PUBLIC, new Map(), fakes).source).toBe(
      [
        `vi.mock("@/sessions/api/sessionsApi", async (importOriginal) =>`,
        `  (await import("@/sessions/api/sessionsApi.fake")).mockSessionsApi(importOriginal),`,
        `);`,
        `vi.mock("@/terminals/api/xtermFactory", async () => (await import("@/terminals/api/xtermFactory.fake")).mockXtermFactory());`,
        `vi.mock("@/bindings", async () => quiet((await import("@/features/sessions/testing")).three()));`,
        `vi.mock("@/sessions/api/restoreApi", async () => (await import("@/features/sessions/testing")).mockRestoreApi());`,
      ].join("\n"),
    );
  });

  it("points another feature's fakes and fixtures at its test entry", () => {
    const { source, exports } = rewriteTestImports(
      [
        `import { fakeXterms, type FakeXterm } from "@/terminals/api/xtermFactory.fake";`,
        `import { three } from "../../sessions/sessions.fixtures";`,
      ].join("\n"),
      "runs/components/runs.test.tsx",
      ENTRIES,
      PUBLIC,
    );
    expect(source).toBe(
      [
        `import { fakeXterms, type FakeXterm } from "@/features/terminals/testing";`,
        `import { three } from "@/features/sessions/testing";`,
      ].join("\n"),
    );
    expect(exports).toEqual([
      { feature: "terminals", module: "terminals/api/xtermFactory.fake", name: "fakeXterms", kind: "value" },
      { feature: "terminals", module: "terminals/api/xtermFactory.fake", name: "FakeXterm", kind: "type" },
      { feature: "sessions", module: "sessions/sessions.fixtures", name: "three", kind: "value" },
    ]);
  });

  it("keeps type-only imports type-only and merges what names the same entry", () => {
    const { source, exports } = rewriteTestImports(
      [
        `import type { LaunchOptions } from "@/sessions/api/sessionsApi";`,
        `import { type Moves, sessionMoves } from "@/sessions/store/sessionsStore";`,
      ].join("\n"),
      "runs/store/runsStore.test.ts",
      ENTRIES,
      PUBLIC,
    );
    expect(source).toBe(`import { sessionMoves, type LaunchOptions, type Moves } from "@/features/sessions/testing";`);
    expect(exports).toEqual([
      { feature: "sessions", module: "sessions/api/sessionsApi", name: "LaunchOptions", kind: "type" },
      { feature: "sessions", module: "sessions/store/sessionsStore", name: "Moves", kind: "type" },
      { feature: "sessions", module: "sessions/store/sessionsStore", name: "sessionMoves", kind: "value" },
    ]);
  });

  it("leaves production code, own-feature imports, entries, shared, packages and adapter mocks alone", () => {
    const test = [
      `import { useSessionsStore } from "../store/sessionsStore";`,
      `import { session } from "@/sessions/testing";`,
      `import { useSessionsStore as store } from "@/features/sessions";`,
      `import { settle } from "@/shared/testing/settle";`,
      `import { render } from "@testing-library/react";`,
      `vi.mock("@/terminals/api/terminalsApi", async (importOriginal) => ({`,
      `  ...(await importOriginal<typeof import("@/terminals/api/terminalsApi")>()),`,
      `}));`,
    ].join("\n");
    expect(rewriteTestImports(test, "sessions/components/sessions.test.tsx", ENTRIES, PUBLIC)).toEqual({
      source: test,
      exports: [],
    });
    const production = `import { resetTerminalPool } from "@/terminals/components/terminalPool";`;
    expect(rewriteTestImports(production, "sessions/components/x.ts", ENTRIES, PUBLIC).source).toBe(production);
  });

  it("refuses a test that mocks or loads another feature's module other than an adapter", () => {
    expect(() =>
      rewriteTestImports(
        `vi.mock("@/terminals/components/TerminalView", () => ({}));`,
        "app/app.render.test.tsx",
        ENTRIES,
        PUBLIC,
      ),
    ).toThrow("app/app.render.test.tsx: deep reference to terminals/components/TerminalView");
    expect(() =>
      rewriteTestImports(
        `type Pool = typeof import("@/terminals/components/terminalPool");`,
        "runs/components/runs.test.tsx",
        ENTRIES,
        PUBLIC,
      ),
    ).toThrow("runs/components/runs.test.tsx: deep reference to terminals/components/terminalPool");
    expect(() =>
      rewriteTestImports(
        `vi.mock("@/terminals/api/terminalsApi", async () => (await import("@/terminals/api/xtermFactory.fake")).mock());`,
        "runs/components/runs.test.tsx",
        ENTRIES,
        PUBLIC,
      ),
    ).toThrow("runs/components/runs.test.tsx: deep reference to terminals/api/xtermFactory.fake");
    const ownFake = `vi.mock("@/terminals/api/terminalsApi", async () => (await import("@/terminals/api/terminalsApi.fake")).mock());`;
    expect(rewriteTestImports(ownFake, "runs/components/runs.test.tsx", ENTRIES, PUBLIC).source).toBe(ownFake);
  });
});

describe("mockedModules", () => {
  it("lists the modules a file mocks", () => {
    expect(
      mockedModules(
        [
          `vi.mock("@/bindings", () => ({}));`,
          `vi.mock("@/sessions/api/sessionsApi", async (importOriginal) => ({}));`,
          `vi.doMock("../../files/api/filesApi");`,
          `vi.importMock("@/terminals/api/terminalsApi");`,
        ].join("\n"),
        "app/testing/appBackend.ts",
      ),
    ).toEqual(new Set(["bindings", "sessions/api/sessionsApi", "files/api/filesApi"]));
  });
});

describe("exportNamesOf", () => {
  it("lists the values a module exports", () => {
    expect(
      exportNamesOf(
        [
          `export function mockFilesApi() {}`,
          `export const emitFilesChanged = () => {}, other = 1;`,
          `export class FakeXterm {}`,
          `export { a, b as c, type T } from "./x";`,
          `export type Shape = string;`,
          `function local() {}`,
        ].join("\n"),
        "files/api/filesApi.fake.ts",
      ),
    ).toEqual(new Set(["mockFilesApi", "emitFilesChanged", "other", "FakeXterm", "a", "c"]));
  });
});

describe("publicNamesOf", () => {
  it("lists what an index re-exports under its own name, with the module it comes from", () => {
    expect(
      publicNamesOf(
        [
          `export { useSessionsStore, type SessionsState } from "../../sessions/store/sessionsStore";`,
          `export type { SessionView } from "../../sessions/api/sessionsApi";`,
          `export { closeSession as close } from "../../sessions/components/sessionActions";`,
          `export { CodeView } from "@/shared/ui/organisms/code-view";`,
        ].join("\n"),
        "features/sessions/index.ts",
      ),
    ).toEqual(
      new Map([
        ["useSessionsStore", "sessions/store/sessionsStore"],
        ["SessionsState", "sessions/store/sessionsStore"],
        ["SessionView", "sessions/api/sessionsApi"],
        ["CodeView", "shared/ui/organisms/code-view"],
      ]),
    );
  });
});

describe("renderTestingEntry", () => {
  it("appends the missing re-exports, grouped by module, skipping names the entry already has", () => {
    const existing = [
      `/** Test doubles of the sessions feature, for other features' tests (R6, R9). */`,
      `export { mockSessionsApi } from "../../sessions/api/sessionsApi.fake";`,
      ``,
    ].join("\n");
    expect(
      renderTestingEntry(existing, "sessions", [
        { feature: "sessions", module: "sessions/api/sessionsApi.fake", name: "mockSessionsApi", kind: "value" },
        { feature: "sessions", module: "sessions/api/sessionsApi", name: "sessionsApi", kind: "namespace" },
        { feature: "sessions", module: "sessions/store/sessionsStore", name: "sessionMoves", kind: "value" },
        { feature: "sessions", module: "sessions/store/sessionsStore", name: "Moves", kind: "type" },
        { feature: "sessions", module: "sessions/store/sessionsStore", name: "addMove", kind: "value" },
        { feature: "sessions", module: "sessions/api/sessionsApi", name: "SessionView", kind: "type" },
        { feature: "sessions", module: "sessions/store/sessionsStore", name: "sessionMoves", kind: "type" },
      ]),
    ).toBe(
      [
        `/** Test doubles of the sessions feature, for other features' tests (R6, R9). */`,
        `export { mockSessionsApi } from "../../sessions/api/sessionsApi.fake";`,
        `export type * as sessionsApi from "../../sessions/api/sessionsApi";`,
        `export type { SessionView } from "../../sessions/api/sessionsApi";`,
        `export { addMove, sessionMoves, type Moves } from "../../sessions/store/sessionsStore";`,
        ``,
      ].join("\n"),
    );
  });

  it("starts a new entry with its doc comment", () => {
    expect(
      renderTestingEntry(null, "updates", [
        { feature: "updates", module: "updates/api/updatesApi", name: "UpdateView", kind: "type" },
      ]),
    ).toBe(
      [
        `/** Test entry of the updates feature (R6, R9): fakes, fixtures, and what other tests drive. */`,
        `export type { UpdateView } from "../../updates/api/updatesApi";`,
        ``,
      ].join("\n"),
    );
  });
});
