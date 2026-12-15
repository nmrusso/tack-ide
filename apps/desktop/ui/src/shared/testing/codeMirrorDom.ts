/**
 * jsdom lays nothing out and lacks the Range geometry CodeMirror measures with. These stubs return
 * empty boxes so editors mount and update in tests. Idempotent.
 */
export function installCodeMirrorDomStubs(): void {
  const emptyRect = (): DOMRect => new DOMRect(0, 0, 0, 0);
  const emptyList = (): DOMRectList => {
    const list: DOMRect[] & { item: (index: number) => DOMRect | null } = Object.assign([], {
      item: () => null,
    });
    return list;
  };
  Range.prototype.getBoundingClientRect = emptyRect;
  Range.prototype.getClientRects = emptyList;
}
