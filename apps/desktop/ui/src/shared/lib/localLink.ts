import { isAbsolutePath, isInside, joinPath, pathStyle } from "./paths";

/**
 * The file under `root` a link of a terminal names, or `null` when it names none there: another folder
 * (`~/…` too: only the backend knows the home folder), another machine or no file at all.
 */
export function localLink(root: string, uri: string): string | null {
  try {
    // A place in the file (`a.md#intro`), but not the name's own sign (`a#b.png`).
    let raw = uri.replace(/(?<=\.\w{1,10})[?#].*$|[?#][^.\\/]*$/, "");
    if (/^file:/i.test(uri)) {
      const url = new URL(uri);
      if (url.host) return null;
      raw = url.pathname;
      if (pathStyle() === "windows") raw = raw.replace(/^\/(?=[a-z]:)/i, "");
    } else if (!isAbsolutePath(raw) && /^[a-z][\w+.-]*:/i.test(raw)) return null;
    const value = decodeURIComponent(raw).replace(/:\d+(?::\d+)?$/, "");
    if (!value || value.includes("\0") || /^[\\/]{2}/.test(value)) return null;
    if (/^~(?:[\\/]|$)/.test(value)) return null;
    const path = joinPath(root, value);
    return isInside(root, path) ? path : null;
  } catch {
    return null;
  }
}
