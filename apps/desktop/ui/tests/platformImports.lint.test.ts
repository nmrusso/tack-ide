/**
 * The ESLint side of architecture rule R5 (TECHNICAL.md §5): the generated bindings and the Tauri
 * packages are imported as values only by adapters; `import type` is fine everywhere, and tests may
 * value-import them (to mock them). Probe files exist only in memory, at their final paths
 * (`features/<x>/adapters/`, `shared/adapters/`; TECHNICAL.md §5).
 */
import path from "node:path";
import { ESLint } from "eslint";
import tseslint from "typescript-eslint";
import { beforeAll, describe, expect, it } from "vitest";

const RULE = "@typescript-eslint/no-restricted-imports";
const UI_ROOT = path.resolve(import.meta.dirname, "..");

let eslint: ESLint;

beforeAll(() => {
  // The project's own config, without type information: probe files exist only in memory.
  eslint = new ESLint({ cwd: UI_ROOT, overrideConfig: [tseslint.configs.disableTypeChecked] });
});

/** The restricted-import messages ESLint reports for `code` saved at `file` (relative to `src/`). */
async function restricted(file: string, code: string): Promise<string[]> {
  const [result] = await eslint.lintText(code, { filePath: path.join(UI_ROOT, "src", file) });
  const messages = result?.messages ?? [];
  const fatal = messages.find((message) => message.fatal === true);
  if (fatal) throw new Error(fatal.message);
  return messages.filter((message) => message.ruleId === RULE).map((message) => message.message);
}

const VALUE_BINDINGS = 'import { commands } from "@/bindings";\nexport const probe = commands;\n';
const TYPE_BINDINGS = 'import type { RestorableSessionView } from "@/bindings";\nexport type Probe = RestorableSessionView;\n';
const VALUE_TAURI = 'import { invoke } from "@tauri-apps/api/core";\nexport const probe = invoke;\n';
const TYPE_TAURI = 'import type { UnlistenFn } from "@tauri-apps/api/event";\nexport type Probe = UnlistenFn;\n';
const VALUE_PLUGIN = 'import { open } from "@tauri-apps/plugin-dialog";\nexport const probe = open;\n';

describe("platform imports (ESLint)", () => {
  it("rejects a component that value-imports the bindings", async () => {
    expect(await restricted("features/sessions/ui/components/LintProbe.tsx", VALUE_BINDINGS)).toHaveLength(1);
  });

  it("accepts `import type` from the bindings anywhere", async () => {
    expect(await restricted("features/sessions/ui/components/LintProbe.tsx", TYPE_BINDINGS)).toEqual([]);
    expect(await restricted("features/sessions/ui/stores/lintProbe.ts", TYPE_BINDINGS)).toEqual([]);
  });

  it("rejects a value import of any Tauri package outside adapters; types pass", async () => {
    expect(await restricted("features/sessions/ui/stores/lintProbe.ts", VALUE_TAURI)).toHaveLength(1);
    expect(await restricted("shared/state/lintProbe.ts", VALUE_PLUGIN)).toHaveLength(1);
    expect(await restricted("features/sessions/ui/stores/lintProbe.ts", TYPE_TAURI)).toEqual([]);
  });

  it("lets adapters value-import the bindings and Tauri", async () => {
    expect(await restricted("features/sessions/adapters/lintProbe.ts", VALUE_BINDINGS)).toEqual([]);
    expect(await restricted("features/sessions/adapters/lintProbe.ts", VALUE_TAURI)).toEqual([]);
    expect(await restricted("shared/adapters/lintProbe.ts", VALUE_PLUGIN)).toEqual([]);
  });

  it("rejects them in a feature's domain and in shared code outside shared/adapters", async () => {
    expect(await restricted("features/sessions/domain/lintProbe.ts", VALUE_BINDINGS)).toHaveLength(1);
    expect(await restricted("shared/lib/lintProbe.ts", VALUE_TAURI)).toHaveLength(1);
    // An `api/` folder (the layout before features/) is not an adapter.
    expect(await restricted("features/sessions/api/lintProbe.ts", VALUE_BINDINGS)).toHaveLength(1);
  });

  it("lets tests value-import them", async () => {
    expect(await restricted("features/sessions/ui/components/lintProbe.test.tsx", VALUE_BINDINGS)).toEqual([]);
    expect(await restricted("features/sessions/adapters/lintProbe.fake.ts", VALUE_TAURI)).toEqual([]);
  });
}, 60_000);
