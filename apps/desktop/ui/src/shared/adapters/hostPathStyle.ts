import type { PathStyle } from "@/shared/lib/paths";

/** The path style of a user agent's system: `windows` on Windows (WebView2), `posix` elsewhere. */
export function pathStyleOf(userAgent: string): PathStyle {
  return /\bWindows\b/.test(userAgent) ? "windows" : "posix";
}

/**
 * The path style of the machine the app runs on, read from the webview. The composition root reads it
 * once, at startup, and gives it to the path helpers (`setPathStyle`).
 */
export function hostPathStyle(): PathStyle {
  return pathStyleOf(navigator.userAgent);
}
