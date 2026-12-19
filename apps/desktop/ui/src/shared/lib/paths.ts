/**
 * Path helpers for the UI (absolute paths as the backend sends them). Pure: the backend validates
 * every path again. A trailing separator never changes the answer (`/app/` is `/app`).
 *
 * The system's path style is decided once, at startup, by the composition root (`setPathStyle`, from
 * `shared/adapters/hostPathStyle`), as the key platform is; nothing else asks the system:
 * - `posix` (Linux, macOS): `/`-separated, rooted at `/`, case matters;
 * - `windows`: rooted at a drive (`C:\`) or a share (`\\server\share\`), `\` or `/` separate alike,
 *   paths the helpers build use `\`, and the case never matters (`C:\App` is `c:\app`).
 *
 * Paths relative to a folder (`relativeTo`, and those the backend sends: a file in a worktree, a
 * change) are always `/`-separated, on every system.
 */
export type PathStyle = "posix" | "windows";

let style: PathStyle = "posix";

/** The path style the helpers follow now. */
export function pathStyle(): PathStyle {
  return style;
}

/** Sets the system's path style (the composition root, once at startup; tests of Windows). */
export function setPathStyle(next: PathStyle): void {
  style = next;
}

const isWindows = (): boolean => style === "windows";

/** The separator the helpers write: `\` on Windows, `/` elsewhere. */
export function pathSeparator(): string {
  return isWindows() ? "\\" : "/";
}

const isSeparator = (char: string | undefined): boolean => char === "/" || (isWindows() && char === "\\");

/** The index of the last separator of `path`, -1 without one. */
function lastSeparator(path: string): number {
  return isWindows() ? Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")) : path.lastIndexOf("/");
}

/**
 * The root of `path` with the system's separators (`/`, `C:\`, `\\server\share\`), `""` for a relative
 * one. A drive letter is upper case, as the backend writes it.
 */
function rootOf(path: string): string {
  if (!isWindows()) return path.startsWith("/") ? "/" : "";
  const drive = /^([A-Za-z]):[\\/]/.exec(path);
  if (drive) return `${(drive[1] ?? "").toUpperCase()}:\\`;
  const share = /^[\\/]{2}([^\\/]+)[\\/]+([^\\/]+)/.exec(path);
  if (share) return `\\\\${share[1] ?? ""}\\${share[2] ?? ""}\\`;
  return "";
}

/** Whether `path` is absolute on this system (`/a`; `C:\a` or `\\server\share` on Windows). */
export function isAbsolutePath(path: string): boolean {
  return rootOf(path) !== "";
}

/** `path` split into its root and its components (empty ones and `.` dropped). */
function parse(path: string): { root: string; parts: string[] } {
  const root = rootOf(path);
  const rest = isWindows() && root.startsWith("\\\\") ? path.replace(/^[\\/]{2}[^\\/]+[\\/]+[^\\/]+/, "") : path;
  const parts = rest
    .slice(isWindows() && /^[A-Za-z]:/.test(rest) ? 2 : 0)
    .split(isWindows() ? /[\\/]/ : "/")
    .filter((part) => part !== "" && part !== ".");
  return { root, parts };
}

/** `path` without trailing separators (a root stays a root), with the system's separators. */
export function trimmedPath(path: string): string {
  const { root } = parse(path);
  let end = path.length;
  while (end > 0 && isSeparator(path[end - 1])) end -= 1;
  const clean = path.slice(0, end);
  if (root !== "" && clean.length < root.length) return root;
  return isWindows() ? clean.replace(/\//g, "\\") : clean;
}

/**
 * The key of the file `path` names, for maps and sets: two paths have the same key when they name the
 * same file (`trimmedPath`, and without case on Windows).
 */
export function pathKey(path: string): string {
  const clean = trimmedPath(path);
  return isWindows() ? clean.toLowerCase() : clean;
}

function normalize(path: string): string {
  const { root, parts } = parse(path);
  const out: string[] = [];
  for (const part of parts) {
    if (part === "..") out.pop();
    else out.push(part);
  }
  return `${root === "" ? pathSeparator() : root}${out.join(pathSeparator())}`;
}

/** `relative` resolved against `base` (an absolute `relative` wins), `..` and `.` folded. */
export function joinPath(base: string, relative: string): string {
  return normalize(isAbsolutePath(relative) ? relative : `${base}${pathSeparator()}${relative}`);
}

/** The last segment of `path` (`main.ts`, `app` for `/home/me/app/`); `""` for a root. */
export function baseName(path: string): string {
  const clean = trimmedPath(path);
  if (clean === rootOf(clean) && clean !== "") return "";
  return clean.slice(lastSeparator(clean) + 1);
}

/** The folder that holds `path` (the root for a top-level entry and for the root itself). */
export function parentOf(path: string): string {
  const clean = trimmedPath(path);
  const root = rootOf(clean) || pathSeparator();
  const index = lastSeparator(clean);
  return index < root.length ? root : clean.slice(0, index);
}

/** Whether `path` is `root` or under it (`/app-old` is not under `/app`). */
export function isInside(root: string, path: string): boolean {
  const base = pathKey(root);
  const target = pathKey(path);
  const separator = pathSeparator();
  return target === base || target.startsWith(base.endsWith(separator) ? base : `${base}${separator}`);
}

/**
 * `path` relative to `root`, `/`-separated (`"."` for the root itself); `path` unchanged when it is
 * not inside.
 */
export function relativeTo(root: string, path: string): string {
  if (!isInside(root, path)) return path;
  const base = trimmedPath(root);
  const target = trimmedPath(path);
  if (target.length === base.length) return ".";
  const rest = target.slice(base.endsWith(pathSeparator()) ? base.length : base.length + 1);
  return isWindows() ? rest.replace(/\\/g, "/") : rest;
}

/** Whether `a` and `b` name the same file (on Windows, whatever their case and separators). */
export function isSamePath(a: string, b: string): boolean {
  return pathKey(a) === pathKey(b);
}

/** Where `path` is after `from` became `to` (a rename or move of it or one of its folders); `null` if unaffected. */
export function renamedPath(path: string, from: string, to: string): string | null {
  if (isSamePath(path, from)) return to;
  return isInside(from, path) ? `${trimmedPath(to)}${trimmedPath(path).slice(trimmedPath(from).length)}` : null;
}
