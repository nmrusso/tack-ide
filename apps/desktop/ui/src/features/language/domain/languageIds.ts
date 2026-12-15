/** LSP language ids by file extension (lowercase, without the dot). */
const BY_EXTENSION: Readonly<Record<string, string>> = {
  ts: "typescript",
  mts: "typescript",
  cts: "typescript",
  tsx: "typescriptreact",
  js: "javascript",
  mjs: "javascript",
  cjs: "javascript",
  jsx: "javascriptreact",
  rs: "rust",
  php: "php",
  py: "python",
  pyi: "python",
  sql: "sql",
  json: "json",
  jsonc: "jsonc",
  css: "css",
  scss: "scss",
  html: "html",
  htm: "html",
  yaml: "yaml",
  yml: "yaml",
  sh: "shellscript",
  bash: "shellscript",
  zsh: "shellscript",
  md: "markdown",
  markdown: "markdown",
};

/** Files whose name decides the language over their extension. */
const BY_NAME: Readonly<Record<string, string>> = {
  "tsconfig.json": "jsonc",
  "jsconfig.json": "jsonc",
  ".bashrc": "shellscript",
  ".bash_profile": "shellscript",
  ".bash_aliases": "shellscript",
  ".profile": "shellscript",
  ".zshrc": "shellscript",
  ".zprofile": "shellscript",
};

/** The LSP language id of a file (`/w/App.tsx` → `typescriptreact`), or `null` when it has none. */
export function languageIdForPath(path: string): string | null {
  const name = path.split(/[\\/]/).at(-1)?.toLowerCase() ?? "";
  const byName = BY_NAME[name];
  if (byName) return byName;
  const dot = name.lastIndexOf(".");
  if (dot <= 0) return null;
  return BY_EXTENSION[name.slice(dot + 1)] ?? null;
}
