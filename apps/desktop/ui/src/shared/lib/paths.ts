/**
 * POSIX path helpers for the UI (absolute paths as the backend sends them). Pure: the backend
 * validates every path again. A trailing slash never changes the answer (`/app/` is `/app`).
 */

/** `path` without trailing slashes (the root `/` stays). */
function trimmed(path: string): string {
  const end = path.replace(/\/+$/, "");
  return end === "" && path.startsWith("/") ? "/" : end;
}

function normalize(path: string): string {
  const out: string[] = [];
  for (const part of path.split("/")) {
    if (part === "" || part === ".") continue;
    if (part === "..") out.pop();
    else out.push(part);
  }
  return `/${out.join("/")}`;
}

/** `relative` resolved against `base` (an absolute `relative` wins), `..` and `.` folded. */
export function joinPath(base: string, relative: string): string {
  return normalize(relative.startsWith("/") ? relative : `${base}/${relative}`);
}

/** The last segment of `path` (`main.ts`, `app` for `/home/me/app/`); `""` for `/`. */
export function baseName(path: string): string {
  const clean = trimmed(path);
  return clean === "/" ? "" : clean.slice(clean.lastIndexOf("/") + 1);
}

/** The folder that holds `path` (`/` for a top-level entry and for `/` itself). */
export function parentOf(path: string): string {
  const clean = trimmed(path);
  const index = clean.lastIndexOf("/");
  return index <= 0 ? "/" : clean.slice(0, index);
}

/** Whether `path` is `root` or under it (`/app-old` is not under `/app`). */
export function isInside(root: string, path: string): boolean {
  const base = trimmed(root);
  const target = trimmed(path);
  return target === base || target.startsWith(base === "/" ? "/" : `${base}/`);
}

/** `path` relative to `root` (`"."` for the root itself); `path` unchanged when it is not inside. */
export function relativeTo(root: string, path: string): string {
  const base = trimmed(root);
  const target = trimmed(path);
  if (target === base) return ".";
  if (!isInside(base, target)) return path;
  return target.slice(base === "/" ? 1 : base.length + 1);
}

/** Where `path` is after `from` became `to` (a rename or move of it or one of its folders); `null` if unaffected. */
export function renamedPath(path: string, from: string, to: string): string | null {
  if (path === from) return to;
  return path.startsWith(`${from}/`) ? `${to}${path.slice(from.length)}` : null;
}
