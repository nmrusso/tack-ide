import { LanguageDescription, syntaxHighlighting } from "@codemirror/language";
import { languages } from "@codemirror/language-data";
import { goToNextChunk, goToPreviousChunk, MergeView, unifiedMergeView } from "@codemirror/merge";
import { Compartment, EditorState, type Extension } from "@codemirror/state";
import { oneDarkHighlightStyle } from "@codemirror/theme-one-dark";
import { EditorView, highlightActiveLine, lineNumbers } from "@codemirror/view";
import { classHighlighter } from "@lezer/highlight";
import { followColorScheme } from "@/shared/lib/codemirror/colorScheme";
import "@/shared/lib/codemirror/tokens.css";
import type { DiffAnnotations, DiffBlock, DiffEditorSide, DiffLinePick, DiffMode } from "../domain/types";
import {
  annotationsExtension,
  ANNOTATIONS_THEME,
  BlockHosts,
  blocksEffect,
  pickOf,
  selectedLines,
} from "./diffAnnotations";

export interface DiffEditorOptions {
  parent: HTMLElement;
  /** Left side (before). */
  original: string;
  /** Right side (after). */
  modified: string;
  mode: DiffMode;
  /** Picks the syntax highlighting (by extension or exact name). */
  fileName: string;
  /** Line picking and blocks under lines (review comments); none without it. */
  annotations?: DiffAnnotations;
  /** Long lines wrap (both sides) instead of scrolling sideways. */
  wrap?: boolean;
}

/** The slice of a CodeMirror diff the viewer drives; one per shown diff. */
export interface DiffEditor {
  /** Moves to the next / previous changed hunk (wrapping around); `false` when there is none. */
  nextHunk: () => boolean;
  previousHunk: () => boolean;
  focus: () => void;
  destroy: () => void;
  /** Shows these blocks (replacing the previous ones); a side the layout lacks shows none. */
  setBlocks: (blocks: readonly DiffBlock[]) => void;
  /** Moves the cursor to a line of a side, scrolls it into view and focuses that side. */
  revealLine: (side: DiffEditorSide, line: number) => void;
  /** The lines of the selection (or the cursor's line) of the side with the focus, if it is pickable. */
  pickAtCursor: () => DiffLinePick | null;
}

/** Colors from the app's CSS variables (index.css), so the diff follows the theme; the syntax: `followColorScheme`. */
const THEME = EditorView.theme({
  "&": { backgroundColor: "var(--background)", color: "var(--foreground)", fontSize: "13px" },
  ".cm-scroller": {
    fontFamily: '"JetBrains Mono", "Fira Code", "Cascadia Code", "Ubuntu Mono", Menlo, Consolas, monospace',
  },
  ".cm-gutters": { backgroundColor: "var(--background)", color: "var(--muted-foreground)", border: "none" },
  ".cm-activeLine, .cm-activeLineGutter": { backgroundColor: "color-mix(in oklch, var(--muted) 50%, transparent)" },
  ".cm-cursor": { borderLeftColor: "var(--foreground)" },
});

function baseExtensions(language: Compartment, extra: Extension = [], wrap = false): Extension[] {
  return [
    extra,
    wrap ? EditorView.lineWrapping : [],
    lineNumbers(),
    highlightActiveLine(),
    EditorState.readOnly.of(true),
    followColorScheme((scheme) => syntaxHighlighting(scheme === "dark" ? oneDarkHighlightStyle : classHighlighter)),
    THEME,
    language.of([]),
  ];
}

/**
 * The unified editor fills its host and scrolls itself; side by side, the merge view grows with the
 * text and the host scrolls both editors together.
 */
const FILL_HOST = EditorView.theme({ "&": { height: "100%" } });

const COLLAPSE_UNCHANGED = { margin: 3, minSize: 6 };

/** Loads the file's language and gives it to every editor of the diff (no highlighting if unknown). */
function loadLanguage(fileName: string, language: Compartment, views: () => EditorView[], alive: () => boolean) {
  const description = LanguageDescription.matchFilename(languages, fileName);
  if (!description) return;
  description.load().then(
    (support) => {
      if (!alive()) return;
      for (const view of views()) view.dispatch({ effects: language.reconfigure(support) });
    },
    (error: unknown) => {
      console.warn(`cannot load the language of ${fileName}`, error);
    },
  );
}

/** A read-only CodeMirror diff: two editors side by side, or one with the original interleaved. */
export function createDiffEditor({
  parent,
  original,
  modified,
  mode,
  fileName,
  annotations,
  wrap = false,
}: DiffEditorOptions): DiffEditor {
  const language = new Compartment();
  let destroyed = false;
  const hosts = new BlockHosts((key, host) => {
    annotations?.onBlockHost(key, host);
  });
  const pickable = (side: DiffEditorSide) => annotations?.pickable.includes(side) ?? false;
  /** The side's extras: its blocks, its "+" gutter if pickable, and which side last had the focus. */
  const sideExtensions = (side: DiffEditorSide): Extension =>
    annotations
      ? [
          annotationsExtension(side, { ...annotations, pickable: pickable(side) }, hosts),
          ANNOTATIONS_THEME,
          EditorView.updateListener.of((update) => {
            if (update.focusChanged && update.view.hasFocus) lastFocused = side;
          }),
        ]
      : [];
  let lastFocused: DiffEditorSide = "new";

  let views: EditorView[];
  let target: EditorView;
  let destroyAll: () => void;
  /** Aligns the two sides again (side by side) after blocks changed their height. */
  let realign: () => void = () => undefined;
  /** The editor of each side the layout shows (unified: only `new`; its old lines are not lines). */
  let bySide: Partial<Record<DiffEditorSide, EditorView>>;

  if (mode === "split") {
    const merge = new MergeView({
      a: { doc: original, extensions: baseExtensions(language, sideExtensions("old"), wrap) },
      b: { doc: modified, extensions: baseExtensions(language, sideExtensions("new"), wrap) },
      parent,
      gutter: true,
      highlightChanges: true,
      collapseUnchanged: COLLAPSE_UNCHANGED,
    });
    views = [merge.a, merge.b];
    target = merge.b;
    bySide = { old: merge.a, new: merge.b };
    // A height change right after a dispatch is missed by the merge view's own check (it is
    // already waiting to measure, and then finds nothing that forces it): `reconfigure` forces it.
    realign = () => {
      if (!destroyed) merge.reconfigure({});
    };
    hosts.onResize = realign;
    destroyAll = () => {
      merge.destroy();
    };
  } else {
    const view = new EditorView({
      parent,
      state: EditorState.create({
        doc: modified,
        extensions: [
          ...baseExtensions(language, sideExtensions("new"), wrap),
          FILL_HOST,
          unifiedMergeView({ original, mergeControls: false, gutter: true, collapseUnchanged: COLLAPSE_UNCHANGED }),
        ],
      }),
    });
    views = [view];
    target = view;
    bySide = { new: view };
    destroyAll = () => {
      view.destroy();
    };
  }

  loadLanguage(fileName, language, () => views, () => !destroyed);

  return {
    nextHunk: () => goToNextChunk(target),
    previousHunk: () => goToPreviousChunk(target),
    focus: () => {
      target.focus();
    },
    destroy: () => {
      if (destroyed) return;
      destroyed = true;
      destroyAll();
    },
    setBlocks: (blocks) => {
      if (destroyed || !annotations) return;
      for (const side of ["old", "new"] as const) bySide[side]?.dispatch({ effects: blocksEffect(blocks, side) });
      realign();
    },
    revealLine: (side, line) => {
      const view = bySide[side];
      if (destroyed || !view) return;
      const { doc } = view.state;
      const pos = doc.line(Math.min(Math.max(1, line), doc.lines)).from;
      view.dispatch({ selection: { anchor: pos }, effects: EditorView.scrollIntoView(pos, { y: "center" }) });
      view.focus();
    },
    pickAtCursor: () => {
      const focused = (["old", "new"] as const).find((side) => bySide[side]?.hasFocus) ?? lastFocused;
      const view = bySide[focused];
      if (destroyed || !view || !pickable(focused)) return null;
      const { from, to } = selectedLines(view.state);
      return pickOf(view.state, focused, from, to);
    },
  };
}
