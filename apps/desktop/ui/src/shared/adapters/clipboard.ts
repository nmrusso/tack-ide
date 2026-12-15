/** Puts text on the system clipboard (the webview's async Clipboard API). */
export function writeClipboardText(text: string): Promise<void> {
  return navigator.clipboard.writeText(text);
}
