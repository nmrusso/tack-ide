import type { EditorState } from "@codemirror/state";
import type { AssistTarget } from "./types";

/** Lines of code sent before and after the target, by default. */
const CONTEXT_LINES = 40;

/** What a request is about, read from the editor's main selection. */
export interface AssistTargetSnapshot {
  target: AssistTarget;
  /** The document range a result replaces: the selection's whole lines, or the cursor (empty). */
  range: { from: number; to: number };
  contextBefore: string;
  contextAfter: string;
}

/**
 * The request's target: a selection is widened to its whole lines (a selection ending at the very
 * start of a line leaves that line out); with nothing selected, the cursor's line and column. Lines
 * and columns are 1-based. The context is up to `contextLines` lines on each side.
 */
export function assistTargetOf(state: EditorState, contextLines = CONTEXT_LINES): AssistTargetSnapshot {
  const { doc } = state;
  const main = state.selection.main;
  const contextStart = (line: number) => doc.line(Math.max(1, line - contextLines)).from;
  const contextEnd = (line: number) => doc.line(Math.min(doc.lines, line + contextLines)).to;

  if (main.empty) {
    const line = doc.lineAt(main.head);
    return {
      target: { kind: "cursor", line: line.number, column: main.head - line.from + 1 },
      range: { from: main.head, to: main.head },
      contextBefore: doc.sliceString(contextStart(line.number), main.head),
      contextAfter: doc.sliceString(main.head, contextEnd(line.number)),
    };
  }

  const first = doc.lineAt(main.from);
  let last = doc.lineAt(main.to);
  if (main.to === last.from && last.number > first.number) last = doc.line(last.number - 1);
  const range = { from: first.from, to: last.to };
  return {
    target: { kind: "selection", startLine: first.number, endLine: last.number, text: doc.sliceString(range.from, range.to) },
    range,
    contextBefore: doc.sliceString(contextStart(first.number), first.from),
    contextAfter: doc.sliceString(last.to, contextEnd(last.number)),
  };
}
