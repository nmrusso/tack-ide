import { RangeSet, StateEffect, StateField, type EditorState, type Extension, type Range } from "@codemirror/state";
import {
  Decoration,
  EditorView,
  gutter,
  GutterMarker,
  gutterLineClass,
  ViewPlugin,
  WidgetType,
  type DecorationSet,
} from "@codemirror/view";
import type { DiffAnnotations, DiffBlock, DiffEditorSide, DiffLinePick } from "../domain/types";

/** Where block DOM nodes are handed out: one node per key at a time. */
export class BlockHosts {
  private readonly hosts = new Map<string, HTMLElement>();
  /** Called when a block's content changed size (the diff re-aligns its sides). */
  onResize: () => void = () => undefined;

  constructor(private readonly notify: (key: string, host: HTMLElement | null) => void) {}

  mount(key: string, host: HTMLElement): void {
    this.hosts.set(key, host);
    this.notify(key, host);
  }

  release(key: string, host: HTMLElement): void {
    if (this.hosts.get(key) !== host) return;
    this.hosts.delete(key);
    this.notify(key, null);
  }
}

const resizeObservers = new WeakMap<HTMLElement, ResizeObserver>();

class BlockWidget extends WidgetType {
  constructor(
    readonly key: string,
    readonly hosts: BlockHosts,
  ) {
    super();
  }

  override eq(other: BlockWidget): boolean {
    return other.key === this.key && other.hosts === this.hosts;
  }

  toDOM(view: EditorView): HTMLElement {
    const host = document.createElement("div");
    host.className = "cm-diff-block";
    host.dataset.block = this.key;
    // Its content is rendered after the editor measured it: when it resizes, measure again (the
    // two sides of a split diff re-align).
    if (typeof ResizeObserver !== "undefined") {
      const observer = new ResizeObserver(() => {
        view.requestMeasure();
        this.hosts.onResize();
      });
      observer.observe(host);
      resizeObservers.set(host, observer);
    }
    this.hosts.mount(this.key, host);
    return host;
  }

  override destroy(dom: HTMLElement): void {
    resizeObservers.get(dom)?.disconnect();
    resizeObservers.delete(dom);
    this.hosts.release(this.key, dom);
  }

  /** Its content (a form) handles its own events; the editor stays out of them. */
  override ignoreEvent(): boolean {
    return true;
  }

  override get estimatedHeight(): number {
    return 64;
  }
}

const setBlocks = StateEffect.define<readonly DiffBlock[]>();
const setPicking = StateEffect.define<{ from: number; to: number } | null>();
const setHover = StateEffect.define<number | null>();

const commentedLine = Decoration.line({ class: "cm-commented-line" });
const pickingLine = Decoration.line({ class: "cm-picking-line" });

function lineDecorations(state: EditorState, from: number, to: number, decoration: Decoration): Range<Decoration>[] {
  const last = Math.min(to, state.doc.lines);
  const ranges: Range<Decoration>[] = [];
  for (let n = Math.max(1, from); n <= last; n += 1) ranges.push(decoration.range(state.doc.line(n).from));
  return ranges;
}

function blockDecorations(state: EditorState, blocks: readonly DiffBlock[], hosts: BlockHosts): DecorationSet {
  const ranges: Range<Decoration>[] = [];
  for (const block of blocks) {
    if (block.line < 1 || block.line > state.doc.lines) continue;
    ranges.push(...lineDecorations(state, block.from, block.line, commentedLine));
    ranges.push(
      Decoration.widget({ widget: new BlockWidget(block.key, hosts), block: true, side: 1 }).range(
        state.doc.line(block.line).to,
      ),
    );
  }
  return Decoration.set(ranges, true);
}

class PickMarker extends GutterMarker {
  constructor(
    readonly label: string,
    readonly line: number,
  ) {
    super();
  }

  override eq(other: PickMarker): boolean {
    return other.label === this.label && other.line === this.line;
  }

  override toDOM(): Node {
    const marker = document.createElement("span");
    marker.className = "cm-pick-add";
    marker.textContent = "+";
    marker.title = this.label;
    marker.dataset.line = String(this.line);
    return marker;
  }
}

/** The line a gutter press is on: the "+" names it; elsewhere in the cell, its block. */
function pressedLine(view: EditorView, blockFrom: number, event: MouseEvent): number {
  const marker = event.target instanceof Element ? event.target.closest<HTMLElement>(".cm-pick-add") : null;
  const named = Number(marker?.dataset.line);
  if (Number.isInteger(named) && named >= 1 && named <= view.state.doc.lines) return named;
  return view.state.doc.lineAt(blockFrom).number;
}

const hoverClass = new (class extends GutterMarker {
  override elementClass = "cm-pick-hover";
})();

/** The text of lines `from`–`to` (1-based) of a document, joined by `\n`. */
function linesText(state: EditorState, from: number, to: number): string {
  return state.sliceDoc(state.doc.line(from).from, state.doc.line(to).to);
}

/** The lines of the main selection (a selection ending at a line's start leaves that line out). */
export function selectedLines(state: EditorState): { from: number; to: number } {
  const { from, to, empty } = state.selection.main;
  const first = state.doc.lineAt(from);
  let last = state.doc.lineAt(to);
  if (!empty && to === last.from && last.number > first.number) last = state.doc.line(last.number - 1);
  return { from: first.number, to: last.number };
}

export function pickOf(state: EditorState, side: DiffEditorSide, from: number, to: number): DiffLinePick {
  const start = Math.min(from, to);
  const end = Math.max(from, to);
  return { side, startLine: start, endLine: end, snippet: linesText(state, start, end) };
}

/** The line under a vertical position on screen. */
function lineAtY(view: EditorView, clientY: number): number {
  const block = view.lineBlockAtHeight(clientY - view.documentTop);
  return view.state.doc.lineAt(block.from).number;
}

/**
 * Keeps blocks as wide as the visible text area and pinned to its left edge, however long the
 * lines are and wherever the editor is scrolled sideways (a long line would otherwise widen them
 * past the view, and focusing their form would scroll the code away).
 */
const blockFrame = ViewPlugin.fromClass(
  class {
    constructor(readonly view: EditorView) {
      this.measure();
    }

    update(update: { geometryChanged: boolean; viewportChanged: boolean }) {
      if (update.geometryChanged || update.viewportChanged) this.measure();
    }

    measure() {
      this.view.requestMeasure({
        key: this,
        read: (view) => {
          const scroller = view.scrollDOM.getBoundingClientRect();
          const content = view.contentDOM.getBoundingClientRect();
          const left = content.left - scroller.left + view.scrollDOM.scrollLeft;
          return { left, width: view.scrollDOM.clientWidth - left };
        },
        write: ({ left, width }, view) => {
          if (width <= 0) return;
          view.dom.style.setProperty("--cm-block-left", `${String(left)}px`);
          view.dom.style.setProperty("--cm-block-width", `${String(width)}px`);
        },
      });
    }
  },
);

/** The blocks and line marks of one side; `pickable` adds the "+" gutter. */
export function annotationsExtension(
  side: DiffEditorSide,
  config: Pick<DiffAnnotations, "pickLabel" | "onPick"> & { pickable: boolean },
  hosts: BlockHosts,
): Extension {
  const blocks = StateField.define<{ list: readonly DiffBlock[]; decorations: DecorationSet }>({
    create: () => ({ list: [], decorations: Decoration.none }),
    update(value, tr) {
      let next = value;
      for (const effect of tr.effects) {
        if (effect.is(setBlocks)) next = { list: effect.value, decorations: blockDecorations(tr.state, effect.value, hosts) };
      }
      return next;
    },
    provide: (field) => EditorView.decorations.from(field, (value) => value.decorations),
  });
  if (!config.pickable) return [blocks, blockFrame];

  const picking = StateField.define<{ from: number; to: number } | null>({
    create: () => null,
    update(value, tr) {
      let next = value;
      for (const effect of tr.effects) if (effect.is(setPicking)) next = effect.value;
      return next;
    },
  });

  const pickingDecorations = EditorView.decorations.compute([picking], (state) => {
    const range = state.field(picking);
    if (range === null) return Decoration.none;
    return Decoration.set(lineDecorations(state, Math.min(range.from, range.to), Math.max(range.from, range.to), pickingLine));
  });

  const hover = StateField.define<number | null>({
    create: () => null,
    update(value, tr) {
      let next = value;
      for (const effect of tr.effects) if (effect.is(setHover)) next = effect.value;
      return next;
    },
  });

  const hoverLine = gutterLineClass.compute([hover], (state) => {
    const line = state.field(hover);
    if (line === null || line > state.doc.lines) return RangeSet.of<GutterMarker>([]);
    return RangeSet.of([hoverClass.range(state.doc.line(line).from)]);
  });

  /** Starts picking at `line`: dragging extends the range; releasing the button picks it. */
  const startPicking = (view: EditorView, line: number, event: MouseEvent) => {
    const selected = selectedLines(view.state);
    const inSelection = !view.state.selection.main.empty && line >= selected.from && line <= selected.to;
    const anchor = event.shiftKey && !view.state.selection.main.empty ? selected.from : line;
    let head = line;
    view.dispatch({ effects: setPicking.of({ from: anchor, to: head }) });

    const move = (e: MouseEvent) => {
      const next = lineAtY(view, e.clientY);
      if (next === head) return;
      head = next;
      view.dispatch({ effects: setPicking.of({ from: anchor, to: head }) });
    };
    const up = () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
      view.dispatch({ effects: setPicking.of(null) });
      const range = anchor === head && inSelection && !event.shiftKey ? selected : { from: anchor, to: head };
      config.onPick(pickOf(view.state, side, range.from, range.to));
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
  };

  return [
    blocks,
    blockFrame,
    picking,
    pickingDecorations,
    hover,
    hoverLine,
    gutter({
      class: "cm-pick-gutter",
      lineMarker: (view, block) => new PickMarker(config.pickLabel, view.state.doc.lineAt(block.from).number),
      initialSpacer: () => new PickMarker(config.pickLabel, 0),
      domEventHandlers: {
        mousedown(view, block, event) {
          if (!(event instanceof MouseEvent) || event.button !== 0) return false;
          event.preventDefault();
          startPicking(view, pressedLine(view, block.from, event), event);
          return true;
        },
      },
    }),
    EditorView.domEventHandlers({
      mousemove(event, view) {
        const line = lineAtY(view, event.clientY);
        if (view.state.field(hover) !== line) view.dispatch({ effects: setHover.of(line) });
        return false;
      },
      mouseleave(_event, view) {
        if (view.state.field(hover) !== null) view.dispatch({ effects: setHover.of(null) });
        return false;
      },
    }),
  ];
}

/** Shows `blocks` in an editor of the diff (only the ones of its side). */
export function blocksEffect(blocks: readonly DiffBlock[], side: DiffEditorSide): StateEffect<readonly DiffBlock[]> {
  return setBlocks.of(blocks.filter((block) => block.side === side));
}

/** Styles of the gutter, the marked lines and the blocks (colors from the app's CSS variables). */
export const ANNOTATIONS_THEME = EditorView.theme({
  ".cm-pick-gutter .cm-gutterElement": { cursor: "pointer", padding: "0 2px", userSelect: "none" },
  ".cm-pick-add": {
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    width: "14px",
    height: "14px",
    borderRadius: "3px",
    fontWeight: "700",
    lineHeight: "1",
    color: "var(--primary-foreground)",
    backgroundColor: "var(--primary)",
    opacity: "0",
  },
  ".cm-pick-gutter .cm-gutterElement:hover .cm-pick-add, .cm-pick-hover .cm-pick-add": { opacity: "1" },
  ".cm-commented-line": { boxShadow: "inset 2px 0 0 var(--primary)" },
  ".cm-picking-line": { backgroundColor: "color-mix(in oklch, var(--primary) 22%, transparent)" },
  ".cm-diff-block": {
    position: "sticky",
    left: "var(--cm-block-left, 0)",
    width: "var(--cm-block-width, auto)",
    maxWidth: "48rem",
    boxSizing: "border-box",
    padding: "4px 8px 6px",
    fontFamily: "var(--font-sans, system-ui)",
    whiteSpace: "normal",
  },
});
