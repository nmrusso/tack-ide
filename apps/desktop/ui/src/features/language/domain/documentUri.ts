const FILE_SCHEME = "file://";

/** `file://` URI of an absolute path, as language servers expect it (`/a b/c.ts` → `file:///a%20b/c.ts`). */
export function fileUri(path: string): string {
  return FILE_SCHEME + path.split("/").map(encodeURIComponent).join("/");
}

/** Absolute path of a `file://` URI; `null` for any other scheme. */
export function pathFromUri(uri: string): string | null {
  if (!uri.startsWith(FILE_SCHEME)) return null;
  try {
    return uri.slice(FILE_SCHEME.length).split("/").map(decodeURIComponent).join("/");
  } catch {
    return null;
  }
}
