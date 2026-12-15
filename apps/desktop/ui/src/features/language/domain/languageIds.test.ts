import { describe, expect, it } from "vitest";
import { languageIdForPath } from "./languageIds";

describe("languageIdForPath", () => {
  it.each([
    ["/w/src/main.ts", "typescript"],
    ["/w/src/types.d.mts", "typescript"],
    ["/w/src/config.cts", "typescript"],
    ["/w/src/App.tsx", "typescriptreact"],
    ["/w/index.js", "javascript"],
    ["/w/vite.config.mjs", "javascript"],
    ["/w/old.cjs", "javascript"],
    ["/w/Widget.jsx", "javascriptreact"],
    ["/w/crates/a/src/lib.rs", "rust"],
    ["/w/public/index.php", "php"],
    ["/w/app.py", "python"],
    ["/w/stubs.pyi", "python"],
    ["/w/migrations/001.sql", "sql"],
    ["/w/package.json", "json"],
    ["/w/.vscode/settings.jsonc", "jsonc"],
    ["/w/tsconfig.json", "jsonc"],
    ["/w/jsconfig.json", "jsonc"],
    ["/w/style.css", "css"],
    ["/w/style.scss", "scss"],
    ["/w/index.html", "html"],
    ["/w/page.htm", "html"],
    ["/w/ci.yaml", "yaml"],
    ["/w/.github/workflows/ci.yml", "yaml"],
    ["/w/run.sh", "shellscript"],
    ["/w/setup.bash", "shellscript"],
    ["/w/env.zsh", "shellscript"],
    ["/home/me/.bashrc", "shellscript"],
    ["/w/README.md", "markdown"],
    ["/w/notes.markdown", "markdown"],
  ])("maps %s to %s", (path, id) => {
    expect(languageIdForPath(path)).toBe(id);
  });

  it("ignores the case of the extension", () => {
    expect(languageIdForPath("/w/MAIN.TS")).toBe("typescript");
    expect(languageIdForPath("/w/Readme.MD")).toBe("markdown");
  });

  it("accepts Windows separators", () => {
    expect(languageIdForPath("C:\\w\\src\\lib.rs")).toBe("rust");
  });

  it("has no language for files it does not know, folders or dotfiles without one", () => {
    expect(languageIdForPath("/w/notes.txt")).toBeNull();
    expect(languageIdForPath("/w/Makefile")).toBeNull();
    expect(languageIdForPath("/w/.gitignore")).toBeNull();
    expect(languageIdForPath("/w/src/")).toBeNull();
    expect(languageIdForPath("")).toBeNull();
  });

  it("only looks at the file name, not at dots in folders", () => {
    expect(languageIdForPath("/w/my.ts.project/Makefile")).toBeNull();
  });
});
