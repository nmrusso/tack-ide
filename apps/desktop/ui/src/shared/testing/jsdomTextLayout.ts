/**
 * jsdom has no layout: `Range` lacks `getClientRects` / `getBoundingClientRect`, which CodeMirror
 * calls when it measures. Call once in a test file that mounts an `EditorView`.
 */
export function stubTextLayout(): void {
  const proto = Range.prototype as Partial<Range>;
  proto.getClientRects ??= () => [] as unknown as DOMRectList;
  proto.getBoundingClientRect ??= () => new DOMRect();
}
