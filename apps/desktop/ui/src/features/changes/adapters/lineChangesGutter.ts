import { Facet, RangeSet, RangeSetBuilder, StateEffect, StateField, type EditorState, type Extension } from "@codemirror/state";
import { EditorView, gutter, GutterMarker } from "@codemirror/view";
import type { LineChangeKindView, LineHunkView } from "@/bindings";

export type LineChangeLabels = Readonly<Record<LineChangeKindView, string>>;

/** Replaces the marked lines with these hunks (lines of the document as it is now, 1-based). */
export const setLineChanges = StateEffect.define<readonly LineHunkView[]>();

class LineChangeMarker extends GutterMarker {
  constructor(
    readonly kind: LineChangeKindView,
    readonly label: string,
  ) {
    super();
  }

  override eq(other: GutterMarker): boolean {
    return other instanceof LineChangeMarker && other.kind === this.kind && other.label === this.label;
  }

  override toDOM(): Node {
    const marker = document.createElement("div");
    marker.className = `cm-git-marker cm-git-${this.kind}`;
    marker.title = this.label;
    marker.dataset.gitChange = this.kind;
    return marker;
  }
}

const labelsFacet = Facet.define<LineChangeLabels, LineChangeLabels>({
  combine: (values) => values[0] ?? { added: "", modified: "", deleted: "" },
});

function markersOf(state: EditorState, hunks: readonly LineHunkView[]): RangeSet<GutterMarker> {
  const labels = state.facet(labelsFacet);
  const lines = new Map<number, LineChangeKindView>();
  const last = state.doc.lines;
  for (const hunk of hunks) {
    for (let line = Math.max(1, hunk.startLine); line <= Math.min(hunk.endLine, last); line += 1) {
      if (!lines.has(line)) lines.set(line, hunk.kind);
    }
  }
  const builder = new RangeSetBuilder<GutterMarker>();
  for (const line of [...lines.keys()].sort((a, b) => a - b)) {
    const kind = lines.get(line) ?? "modified";
    const from = state.doc.line(line).from;
    builder.add(from, from, new LineChangeMarker(kind, labels[kind]));
  }
  return builder.finish();
}

/** The marked lines; follows the buffer's edits until new hunks arrive. One per editor state. */
const lineChangesField = StateField.define<RangeSet<GutterMarker>>({
  create: () => RangeSet.empty,
  update(markers, transaction) {
    let next = markers.map(transaction.changes);
    for (const effect of transaction.effects) {
      if (effect.is(setLineChanges)) next = markersOf(transaction.state, effect.value);
    }
    return next;
  },
});

/** What is marked now, line by line (tests, integrations). */
export function markedLines(state: EditorState): { line: number; kind: LineChangeKindView }[] {
  const marked: { line: number; kind: LineChangeKindView }[] = [];
  const markers = state.field(lineChangesField, false);
  markers?.between(0, state.doc.length, (from, _to, marker) => {
    if (marker instanceof LineChangeMarker) marked.push({ line: state.doc.lineAt(from).number, kind: marker.kind });
  });
  return marked;
}

const gutterTheme = EditorView.baseTheme({
  ".cm-git-gutter": { minWidth: "6px" },
  ".cm-git-gutter .cm-gutterElement": { padding: "0 1px", cursor: "pointer" },
  ".cm-git-marker": { height: "100%", width: "3px" },
  ".cm-git-added": { backgroundColor: "var(--git-added)" },
  ".cm-git-modified": { backgroundColor: "var(--git-modified)" },
  // A small triangle on the line's bottom edge: lines were removed right after it.
  ".cm-git-deleted": { position: "relative", width: "0" },
  ".cm-git-deleted::after": {
    content: '""',
    position: "absolute",
    left: "0",
    bottom: "-4px",
    borderLeft: "5px solid var(--git-deleted)",
    borderTop: "4px solid transparent",
    borderBottom: "4px solid transparent",
  },
});

/**
 * The editor gutter of a file's changes vs `HEAD`: a green bar on added lines, an amber bar on
 * modified ones, a red triangle where lines were deleted. Hunks arrive with `setLineChanges`;
 * clicking a marker calls `onOpen` (the file's diff).
 */
export function lineChangesGutter({ labels, onOpen }: { labels: LineChangeLabels; onOpen: () => void }): Extension {
  return [
    labelsFacet.of(labels),
    lineChangesField,
    gutter({
      class: "cm-git-gutter",
      markers: (view) => view.state.field(lineChangesField),
      domEventHandlers: {
        mousedown: (view, line) => {
          const cursor = view.state.field(lineChangesField).iter(line.from);
          const marked = cursor.value !== null && cursor.from === line.from;
          if (marked) onOpen();
          return marked;
        },
      },
    }),
    gutterTheme,
  ];
}
