import { isAbsolutePath, isInside, joinPath, pathStyle } from "./paths";

export function localLink(root: string, uri: string): string | null {
  try {
    let raw = uri.replace(/[?#].*$/, "");
    if (/^file:/i.test(uri)) {
      const url = new URL(uri);
      if (url.host) return null;
      raw = url.pathname;
      if (pathStyle() === "windows") raw = raw.replace(/^\/(?=[a-z]:)/i, "");
    } else if (!isAbsolutePath(raw) && /^[a-z][\w+.-]*:/i.test(raw)) return null;
    const value = decodeURIComponent(raw).replace(/:\d+(?::\d+)?$/, "");
    if (!value || value.includes("\0") || /^[\\/]{2}/.test(value)) return null;
    const path = joinPath(root, value);
    return isInside(root, path) ? path : null;
  } catch {
    return null;
  }
}
