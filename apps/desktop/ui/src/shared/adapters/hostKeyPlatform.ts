import type { KeyPlatform } from "@/shared/shortcuts";

/** The keyboard convention a user agent's system follows: `mac` on macOS (WKWebView), `pc` elsewhere. */
export function keyPlatformOf(userAgent: string): KeyPlatform {
  return /\bMacintosh\b|\bMac OS X\b/.test(userAgent) ? "mac" : "pc";
}

/**
 * The keyboard convention of the machine the app runs on, read from the webview. The composition root
 * reads it once, at startup, and gives it to the shortcut registry (`setKeyPlatform`).
 */
export function hostKeyPlatform(): KeyPlatform {
  return keyPlatformOf(navigator.userAgent);
}
