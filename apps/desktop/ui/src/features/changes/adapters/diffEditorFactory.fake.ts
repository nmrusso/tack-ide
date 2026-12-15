import { vi } from "vitest";
import type { DiffBlock, DiffLinePick } from "../domain/types";
import type { DiffEditor, DiffEditorOptions } from "./diffEditorFactory";

/** Test double of `DiffEditor`: records what it was created with and every call. */
export class FakeDiffEditor implements DiffEditor {
  readonly host: HTMLElement;

  constructor(readonly options: DiffEditorOptions) {
    this.host = document.createElement("div");
    this.host.dataset.testid = "fake-diff-editor";
    this.host.tabIndex = -1;
    options.parent.append(this.host);
  }

  nextHunk = vi.fn(() => true);
  previousHunk = vi.fn(() => true);
  focus = vi.fn(() => {
    this.host.focus();
  });
  destroy = vi.fn(() => {
    for (const key of [...this.blocks.keys()]) this.dropBlock(key);
    this.host.remove();
  });

  /** Block nodes by key, appended to the fake's host like the real ones sit under their line. */
  readonly blocks = new Map<string, HTMLElement>();

  setBlocks = vi.fn((blocks: readonly DiffBlock[]) => {
    const unified = this.options.mode === "unified";
    const shown = blocks.filter((block) => !(unified && block.side === "old"));
    const keys = new Set(shown.map((block) => block.key));
    for (const key of [...this.blocks.keys()]) if (!keys.has(key)) this.dropBlock(key);
    for (const block of shown) {
      if (this.blocks.has(block.key)) continue;
      const node = document.createElement("div");
      node.dataset.block = block.key;
      this.host.append(node);
      this.blocks.set(block.key, node);
      this.options.annotations?.onBlockHost(block.key, node);
    }
  });

  revealLine = vi.fn();
  pickAtCursor = vi.fn((): DiffLinePick | null => null);

  /** What clicking the gutter "+" (or dragging over lines) would do. */
  pick(pick: DiffLinePick): void {
    this.options.annotations?.onPick(pick);
  }

  private dropBlock(key: string): void {
    this.blocks.get(key)?.remove();
    this.blocks.delete(key);
    this.options.annotations?.onBlockHost(key, null);
  }
}

/** Every fake created, in order; tests clear it in `beforeEach`. */
export const fakeDiffEditors: FakeDiffEditor[] = [];

export function createFakeDiffEditor(options: DiffEditorOptions): FakeDiffEditor {
  const editor = new FakeDiffEditor(options);
  fakeDiffEditors.push(editor);
  return editor;
}

/** The mock factory for `vi.mock("@/features/changes/adapters/diffEditorFactory", …)`: every editor is a `FakeDiffEditor`. */
export function mockDiffEditorFactory(): { createDiffEditor: typeof createFakeDiffEditor } {
  return { createDiffEditor: createFakeDiffEditor };
}
