import { pathStyle } from "@/shared/lib/paths";

const FILE_SCHEME = "file://";

const encoded = (parts: readonly string[]): string => parts.map(encodeURIComponent).join("/");

/**
 * `file://` URI of an absolute path, as language servers expect it: `/a b/c.ts` → `file:///a%20b/c.ts`;
 * on Windows as VS Code writes it, the drive lower case with its colon escaped (`C:\a b\c.ts` →
 * `file:///c%3A/a%20b/c.ts`), a share as the URI's host (`\\server\share\a` → `file://server/share/a`).
 */
export function fileUri(path: string): string {
  if (pathStyle() !== "windows") return FILE_SCHEME + encoded(path.split("/"));
  if (/^[\\/]{2}[^\\/]/.test(path)) {
    const [host = "", ...rest] = path.slice(2).split(/[\\/]/);
    return `${FILE_SCHEME}${host}/${encoded(rest)}`;
  }
  const [drive = "", ...rest] = path.split(/[\\/]/);
  return `${FILE_SCHEME}/${encoded([drive.toLowerCase(), ...rest])}`;
}

/**
 * Absolute path of a `file://` URI; `null` for any other scheme. On Windows a path of the system's
 * (`C:\a\b.ts`, its drive upper case as the backend writes it), whichever way the server spelled the
 * drive (`file:///c%3A/…`, `file:///C:/…`).
 */
export function pathFromUri(uri: string): string | null {
  if (!uri.startsWith(FILE_SCHEME)) return null;
  let parts: string[];
  try {
    parts = uri.slice(FILE_SCHEME.length).split("/").map(decodeURIComponent);
  } catch {
    return null;
  }
  if (pathStyle() !== "windows") return parts.join("/");
  const [host = "", first = "", ...rest] = parts;
  if (host !== "") return `\\\\${[host, first, ...rest].join("\\")}`;
  if (/^[A-Za-z]:$/.test(first)) return `${first.toUpperCase()}\\${rest.join("\\")}`;
  return [first, ...rest].join("\\");
}

/**
 * A server's message with every `file://` URI in it written as `fileUri` writes it (Windows only: a
 * server may spell a drive `C:` where the editor opened `c%3A`, and the editor keys files by URI).
 * Elsewhere, or for a message that is no JSON, the message as it is.
 */
export function withEditorFileUris(message: string): string {
  if (pathStyle() !== "windows" || !message.includes(FILE_SCHEME)) return message;
  let parsed: unknown;
  try {
    parsed = JSON.parse(message);
  } catch {
    return message;
  }
  const rewrite = (value: unknown): unknown => {
    if (typeof value === "string") {
      const path = value.startsWith(FILE_SCHEME) ? pathFromUri(value) : null;
      return path === null ? value : fileUri(path);
    }
    if (Array.isArray(value)) return value.map(rewrite);
    if (value !== null && typeof value === "object") {
      return Object.fromEntries(Object.entries(value).map(([key, inner]) => [rewrite(key) as string, rewrite(inner)]));
    }
    return value;
  };
  return JSON.stringify(rewrite(parsed));
}
