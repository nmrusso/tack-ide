import { describe, expect, it } from "vitest";
import { rewriteToEntries } from "./featureEntries";

const ENTRIES = {
  sessions: "sessions",
  "sessions/sets": "session-sets",
  terminals: "terminals",
  files: "files",
};

describe("rewriteToEntries", () => {
  it("points production imports of another feature's modules at its public entry", () => {
    expect(
      rewriteToEntries(
        [
          `import { useSessionsStore } from "@/sessions/store/sessionsStore";`,
          `import { connectTerminal } from "../../terminals/components/terminalPool";`,
          `import type { OpenFile } from "@/files/store/editorStore";`,
        ].join("\n"),
        "runs/components/runActions.ts",
        ENTRIES,
      ),
    ).toBe(
      [
        `import { useSessionsStore } from "@/features/sessions";`,
        `import { connectTerminal } from "@/features/terminals";`,
        `import type { OpenFile } from "@/features/files";`,
      ].join("\n"),
    );
  });

  it("leaves imports inside a feature, packages, shared and other public entries alone", () => {
    const source = [
      `import { useSessionsStore } from "../store/sessionsStore";`,
      `import { create } from "zustand";`,
      `import { Button } from "@/shared/ui/button";`,
      `import { filesEn } from "@/files/i18n";`,
      `import { textFile } from "@/files/testing";`,
      `import icon from "@/files/components/icons/ts.svg?raw";`,
    ].join("\n");
    expect(rewriteToEntries(source, "sessions/components/SessionPane.tsx", ENTRIES)).toBe(source);
  });

  it("tells a sub-feature from its parent folder", () => {
    expect(
      rewriteToEntries(
        [`import { closeSession } from "@/sessions/components/sessionActions";`, `import { x } from "@/sessions/sets";`].join(
          "\n",
        ),
        "sessions/sets/components/SavedSetsGroup.tsx",
        ENTRIES,
      ),
    ).toBe([`import { closeSession } from "@/features/sessions";`, `import { x } from "@/features/session-sets";`].join("\n"));
  });

  it("moves every import of a legacy entry, tests and mocks included (merged once moved)", () => {
    expect(
      rewriteToEntries(
        [
          `import { useSessionsStore } from "@/sessions";`,
          `import { y } from "../sessions/index";`,
          `vi.mock("@/sessions", () => ({}));`,
        ].join("\n"),
        "app/App.test.tsx",
        ENTRIES,
      ),
    ).toBe(
      [
        `import { useSessionsStore, y } from "@/features/sessions";`,
        `vi.mock("@/features/sessions", () => ({}));`,
      ].join("\n"),
    );
  });

  it("leaves the deep imports and mocks of tests and their support to the test entries", () => {
    const source = [
      `import { useSessionsStore } from "@/sessions/store/sessionsStore";`,
      `vi.mock("@/terminals/components/terminalPool");`,
    ].join("\n");
    expect(rewriteToEntries(source, "runs/components/runs.test.tsx", ENTRIES)).toBe(source);
    expect(rewriteToEntries(source, "runs/api/runsApi.fake.ts", ENTRIES)).toBe(source);
    expect(rewriteToEntries(source, "app/testing/appBackend.ts", ENTRIES)).toBe(source);
  });

  it("merges the named imports that now name the same entry, values before types, each sorted", () => {
    expect(
      rewriteToEntries(
        [
          `import { useEffect } from "react";`,
          `import { activateSession } from "@/sessions";`,
          `import type { SessionView } from "@/sessions/api/sessionsApi";`,
          `import { useSessionsStore } from "@/sessions/store/sessionsStore";`,
          `import { activateSession as again } from "@/sessions";`,
          `import * as pool from "@/terminals/components/terminalPool";`,
          ``,
          `export const x = 1;`,
        ].join("\n"),
        "app/App.tsx",
        ENTRIES,
      ),
    ).toBe(
      [
        `import { useEffect } from "react";`,
        `import { activateSession, activateSession as again, useSessionsStore, type SessionView } from "@/features/sessions";`,
        `import * as pool from "@/features/terminals";`,
        ``,
        `export const x = 1;`,
      ].join("\n"),
    );
  });

  it("keeps an all-type merge type-only and wraps a long one", () => {
    expect(
      rewriteToEntries(
        [
          `import type { SessionView } from "@/sessions/api/sessionsApi";`,
          `import type { SessionErrorKind } from "@/sessions/components/sessionActions";`,
        ].join("\n"),
        "reviews/store/reviewContext.ts",
        ENTRIES,
      ),
    ).toBe(`import type { SessionErrorKind, SessionView } from "@/features/sessions";`);
    expect(
      rewriteToEntries(
        [
          `import { connectTerminal, disposeTerminal, markTerminalStart } from "@/terminals/components/terminalPool";`,
          `import { copyTerminalSelection, copyTerminalText } from "@/terminals/components/terminalClipboard";`,
          `import { TerminalView } from "@/terminals/components/TerminalView";`,
        ].join("\n"),
        "runs/components/runActions.ts",
        ENTRIES,
      ),
    ).toBe(
      [
        `import {`,
        `  TerminalView,`,
        `  connectTerminal,`,
        `  copyTerminalSelection,`,
        `  copyTerminalText,`,
        `  disposeTerminal,`,
        `  markTerminalStart,`,
        `} from "@/features/terminals";`,
      ].join("\n"),
    );
  });
});
