import { describe, expect, it } from "vitest";
import { rewriteImports } from "./movePaths";

const MOVES = {
  "shared/ui/button": "shared/ui/atoms/button",
  "shared/ui/path-text": "shared/ui/atoms/path-text",
  "shared/ui/path-text.test": "shared/ui/atoms/path-text.test",
  "sessions/sets": "features/session-sets",
};

describe("rewriteImports", () => {
  it("rewrites aliased specifiers in every import form and keeps the quotes", () => {
    const source = [
      `import { Button } from "@/shared/ui/button";`,
      `import type { ButtonProps } from '@/shared/ui/button';`,
      `export { buttonVariants } from "@/shared/ui/button";`,
      `const lazy = () => import("@/shared/ui/button");`,
      `vi.mock("@/shared/ui/button", async (importOriginal) => ({`,
      `  ...(await importOriginal<typeof import("@/shared/ui/button")>()),`,
      `}));`,
      `const text = "@/shared/ui/button";`,
    ].join("\n");
    expect(rewriteImports(source, "files/components/Tree.tsx", MOVES)).toBe(
      source.replace(/@\/shared\/ui\/button(?=["'])/g, "@/shared/ui/atoms/button").replace(
        `const text = "@/shared/ui/atoms/button";`,
        `const text = "@/shared/ui/button";`,
      ),
    );
  });

  it("leaves packages, unmapped paths and look-alike prefixes alone", () => {
    const source = [
      `import { cn } from "@/shared/lib/utils";`,
      `import { Slot } from "radix-ui";`,
      `import { ButtonGroup } from "@/shared/ui/button-group";`,
    ].join("\n");
    expect(rewriteImports(source, "files/components/Tree.tsx", MOVES)).toBe(source);
  });

  it("maps folders by prefix and keeps relative specifiers relative", () => {
    expect(
      rewriteImports(
        [`import { SavedSets } from "../sets/components/SavedSets";`, `import { x } from "@/sessions/sets";`].join("\n"),
        "sessions/components/Sidebar.tsx",
        MOVES,
      ),
    ).toBe(
      [
        `import { SavedSets } from "../../features/session-sets/components/SavedSets";`,
        `import { x } from "@/features/session-sets";`,
      ].join("\n"),
    );
  });

  it("resolves a moved file's relative imports from where it used to be", () => {
    expect(
      rewriteImports(
        [
          `import { useSessionsStore } from "../../store/sessionsStore";`,
          `import { SetRow } from "./SetRow";`,
          `import { PathText } from "../../../shared/ui/path-text";`,
        ].join("\n"),
        "features/session-sets/components/SavedSets.tsx",
        MOVES,
      ),
    ).toBe(
      [
        `import { useSessionsStore } from "../../../sessions/store/sessionsStore";`,
        `import { SetRow } from "./SetRow";`,
        `import { PathText } from "../../../shared/ui/atoms/path-text";`,
      ].join("\n"),
    );
  });

  it("keeps a sibling import of a file that moved with its test", () => {
    const source = `import { PathText } from "./path-text";`;
    expect(rewriteImports(source, "shared/ui/atoms/path-text.test.tsx", MOVES)).toBe(source);
  });

  it("keeps a written extension and query", () => {
    expect(
      rewriteImports(`import raw from "@/shared/ui/button.tsx?raw";`, "app/App.tsx", MOVES),
    ).toBe(`import raw from "@/shared/ui/atoms/button.tsx?raw";`);
  });
});
