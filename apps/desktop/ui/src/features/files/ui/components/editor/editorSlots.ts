import type { Extension } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { createElement, type ComponentType, type ReactNode } from "react";

/** The open text file an editor shows, for what is plugged into it. */
export interface EditedFile {
  /** The tree root the file belongs to. */
  root: string;
  /** Absolute path of the file. */
  path: string;
  /** The version read or last saved (its hash); `null` until read. */
  version: string | null;
  /** The file's CodeMirror view, once it shows. */
  view: EditorView | null;
}

/** What is plugged into one file's editor. */
export interface EditorContribution {
  /** CodeMirror extensions, after the extra ones (the LSP's). Keep the array stable between renders. */
  extensions: readonly Extension[];
  /** Rendered under the editor (e.g. portals into the editor's widgets). */
  panel: ReactNode;
}

/** The two versions of a file in conflict, side by side: the disk's and the buffer. */
export interface CompareProps {
  sourceKey: string;
  original: string;
  modified: string;
  fileName: string;
  labels: { original: string; modified: string };
  className?: string;
}

/** The file the editor does not show. */
export interface UnshownActionProps {
  /** Absolute path of the file. */
  path: string;
}

/**
 * What features above files plug into the code editor (slots; TECHNICAL.md §5): the workbench fills
 * them once, before the first editor shows (the composition root sets them).
 */
export interface EditorSlots {
  /**
   * A React hook the editor calls on every render, for its file: the changes' gutter and the code
   * assistant. Set it once; it must stay the same function while editors are mounted.
   */
  contribute?: (file: EditedFile) => EditorContribution;
  /** Shows a conflict's two versions (without it, the conflict banner offers no diff). */
  Compare?: ComponentType<CompareProps>;
  /** What can be done with a file the editor does not show, too large or not text (without it, nothing is offered). */
  UnshownAction?: ComponentType<UnshownActionProps>;
}

const NOTHING: EditorContribution = { extensions: [], panel: null };
const NO_SLOTS: EditorSlots = {};

let slots: EditorSlots = NO_SLOTS;

/** Fills the editor's slots. Returns the function that puts back the ones set before. */
export function setEditorSlots(next: EditorSlots): () => void {
  const previous = slots;
  slots = next;
  return () => {
    if (slots === next) slots = previous;
  };
}

/** What is plugged into the editor of `file` (nothing while no slot is filled). */
export function useEditorContribution(file: EditedFile): EditorContribution {
  const contribute = slots.contribute;
  return contribute ? contribute(file) : NOTHING;
}

/** Whether a view that shows a conflict's two versions is plugged in. */
export function canCompare(): boolean {
  return slots.Compare !== undefined;
}

/** A conflict's two versions, in the view plugged in (nothing without one). */
export function ConflictCompare(props: CompareProps): ReactNode {
  const Compare = slots.Compare;
  return Compare ? createElement(Compare, props) : null;
}

/** What is offered for a file the editor does not show (nothing without a slot). */
export function UnshownFileAction(props: UnshownActionProps): ReactNode {
  const Action = slots.UnshownAction;
  return Action ? createElement(Action, props) : null;
}
