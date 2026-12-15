import { ChevronDown, ChevronUp } from "lucide-react";
import { useEffect, useImperativeHandle, useRef, type KeyboardEvent as ReactKeyboardEvent, type Ref } from "react";
import { useTranslation } from "react-i18next";
import type { DiffAnnotations, DiffBlock, DiffEditorSide, DiffMode } from "@/features/changes/domain/types";
import { matchesShortcut, useShortcutTitle, type ShortcutId } from "@/shared/shortcuts";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { createDiffEditor, type DiffEditor } from "../../adapters/diffEditorFactory";

/** A request to show a line (a new `seq` asks again for the same line). */
export interface RevealRequest {
  side: DiffEditorSide;
  line: number;
  seq: number;
}

const NO_BLOCKS: readonly DiffBlock[] = [];
const NO_SIDES: readonly DiffEditorSide[] = [];

/** What a diff view's owner may ask of it: to take the keyboard (its pane was focused). */
export interface DiffViewHandle {
  focus(): void;
}

/** Shows the requested line unless that request was shown already; `true` when it moved. */
function applyReveal(editor: DiffEditor, request: RevealRequest | null, shown: { current: number | null }): boolean {
  if (!request || request.seq === shown.current) return false;
  shown.current = request.seq;
  editor.revealLine(request.side, request.line);
  return true;
}

interface DiffViewProps {
  /** Identifies the file shown: opening another one (or another layout) takes the keyboard. */
  sourceKey: string;
  original: string;
  modified: string;
  mode: DiffMode;
  fileName: string;
  /** Long lines wrap instead of scrolling sideways. */
  wrap?: boolean;
  /** `Esc` inside the diff; without it `Esc` is left alone. */
  onEscape?: () => void;
  /** Names of the two sides, shown over them side by side (e.g. "On disk" / "Your edits"). */
  labels?: { original: string; modified: string };
  /**
   * Line picking and blocks under lines (review comments). Its `pickable` array is followed by
   * identity (a new one rebuilds the editor): the caller memoizes it.
   */
  annotations?: DiffAnnotations;
  /** The blocks shown under lines (needs `annotations`). */
  blocks?: readonly DiffBlock[];
  reveal?: RevealRequest | null;
  /** A new value gives the keyboard back to the diff (e.g. after a comment box closes). */
  focusRequest?: number;
  /** Receives the view's handle (its pane gives it the keyboard). */
  handleRef?: Ref<DiffViewHandle> | undefined;
  className?: string;
}

function isShortcut(id: ShortcutId, event: KeyboardEvent): boolean {
  return matchesShortcut(id, event);
}

/**
 * The app's one diff view (changes, and the editor's conflict banner): the CodeMirror diff of one
 * file, side by side or unified, with hunk navigation. Its shortcuts (`F7`, `Shift+F7`, `Esc`) are
 * scoped: they are handled here, so they never fire while the terminal (or anything else) has focus.
 */
export function DiffView({
  sourceKey,
  original,
  modified,
  mode,
  fileName,
  wrap = false,
  onEscape,
  labels,
  annotations,
  blocks = NO_BLOCKS,
  reveal = null,
  focusRequest = 0,
  handleRef,
  className,
}: DiffViewProps) {
  const { t } = useTranslation();
  const previousHunkLabel = t("changes.diff.previousHunk");
  const nextHunkLabel = t("changes.diff.nextHunk");
  const previousHunkTitle = useShortcutTitle(previousHunkLabel, "diff.previousHunk");
  const nextHunkTitle = useShortcutTitle(nextHunkLabel, "diff.nextHunk");
  const hostRef = useRef<HTMLDivElement>(null);
  const editorRef = useRef<DiffEditor | null>(null);
  /** The file and layout that last took the keyboard; a reload of the same one does not steal it. */
  const focusedFor = useRef<string | null>(null);
  const hadFocus = useRef(false);
  const focusToken = `${sourceKey}\n${mode}`;
  // The callbacks change on every render; the editor reads the latest through this ref.
  const annotationsRef = useRef(annotations);
  const blocksRef = useRef(blocks);
  const revealRef = useRef(reveal);
  const revealedSeq = useRef<number | null>(null);
  useEffect(() => {
    annotationsRef.current = annotations;
    blocksRef.current = blocks;
    revealRef.current = reveal;
  });
  const annotated = annotations !== undefined;
  const pickable = annotations?.pickable ?? NO_SIDES;
  const pickLabel = annotations?.pickLabel ?? "";

  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    const editor = createDiffEditor({
      parent: host,
      original,
      modified,
      mode,
      fileName,
      wrap,
      ...(annotated
        ? {
            annotations: {
              pickable,
              pickLabel,
              onPick: (pick) => annotationsRef.current?.onPick(pick),
              onBlockHost: (key, node) => annotationsRef.current?.onBlockHost(key, node),
            },
          }
        : {}),
    });
    editorRef.current = editor;
    editor.setBlocks(blocksRef.current);
    // A line asked for before the diff was read is shown now (and takes the keyboard).
    if (applyReveal(editor, revealRef.current, revealedSeq)) {
      focusedFor.current = focusToken;
    } else if (hadFocus.current || focusedFor.current !== focusToken) {
      focusedFor.current = focusToken;
      editor.focus();
    }
    return () => {
      hadFocus.current = host.contains(document.activeElement);
      editor.destroy();
      editorRef.current = null;
    };
  }, [original, modified, mode, fileName, wrap, focusToken, annotated, pickable, pickLabel]);

  useEffect(() => {
    editorRef.current?.setBlocks(blocks);
  }, [blocks]);

  useEffect(() => {
    if (editorRef.current) applyReveal(editorRef.current, reveal, revealedSeq);
  }, [reveal]);

  useEffect(() => {
    if (focusRequest > 0) editorRef.current?.focus();
  }, [focusRequest]);

  useImperativeHandle(handleRef, () => ({ focus: () => editorRef.current?.focus() }), []);

  const onKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    const native = event.nativeEvent;
    // Keys typed in a block (a comment being written) are the block's.
    if (event.target instanceof Element && event.target.closest(".cm-diff-block")) return;
    if (annotations && isShortcut("review.addComment", native)) {
      const pick = editorRef.current?.pickAtCursor();
      if (pick) {
        event.preventDefault();
        annotations.onPick(pick);
      }
    } else if (isShortcut("diff.nextHunk", native)) {
      event.preventDefault();
      editorRef.current?.nextHunk();
    } else if (isShortcut("diff.previousHunk", native)) {
      event.preventDefault();
      editorRef.current?.previousHunk();
    } else if (onEscape && isShortcut("terminal.focus", native)) {
      event.preventDefault();
      onEscape();
    }
  };

  const hunkButton = (id: ShortcutId, label: string, title: string) => (
    <Button
      variant="ghost"
      size="icon-xs"
      aria-label={label}
      title={title}
      onClick={() => {
        if (id === "diff.nextHunk") editorRef.current?.nextHunk();
        else editorRef.current?.previousHunk();
      }}
    >
      {id === "diff.nextHunk" ? <ChevronDown aria-hidden /> : <ChevronUp aria-hidden />}
    </Button>
  );

  return (
    <div className={cn("flex min-h-0 flex-1 flex-col", className)} onKeyDown={onKeyDown}>
      <div className="flex items-center justify-end gap-1 border-b border-border px-2 py-0.5 text-xs text-muted-foreground">
        {labels && mode === "split" && (
          <div className="grid flex-1 grid-cols-2">
            <span>{labels.original}</span>
            <span>{labels.modified}</span>
          </div>
        )}
        {hunkButton("diff.previousHunk", previousHunkLabel, previousHunkTitle)}
        {hunkButton("diff.nextHunk", nextHunkLabel, nextHunkTitle)}
      </div>
      <div ref={hostRef} className="min-h-0 flex-1 overflow-auto" />
    </div>
  );
}
