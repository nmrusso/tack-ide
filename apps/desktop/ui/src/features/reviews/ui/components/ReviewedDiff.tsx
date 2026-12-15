import { useCallback, useMemo, useState } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";
import {
  DiffView,
  useChangesStore,
  type DiffAnnotations,
  type DiffBlock,
  type DiffBodyProps,
  type DiffEditorSide,
  type RevealRequest,
} from "@/features/changes";
import type { ReviewContext } from "@/features/reviews/domain/reviewContext";
import { scopeKey, threadsOf, type ReviewThread } from "@/features/reviews/domain/reviewComments";
import type { Composer, ReviewComment } from "@/features/reviews/domain/types";
import { useReviewContext } from "@/features/reviews/ui/hooks/useReviewContext";
import { useReviewsStore } from "@/features/reviews/ui/stores/reviewsStore";
import { Button } from "@/shared/ui/atoms/button";
import { CommentEditor } from "./CommentEditor";
import { ReviewCommentItem } from "./ReviewCommentItem";
import { locationText } from "./reviewText";
import { useReviewComments } from "../hooks/useReviewComments";

const SIDES: readonly DiffEditorSide[] = ["old", "new"];
const NEW_SIDE: readonly DiffEditorSide[] = ["new"];
const NO_SIDES: readonly DiffEditorSide[] = [];

/** A thread's block key: one block per side and line. */
function blockKey(side: DiffEditorSide, line: number): string {
  return `${side}:${line}`;
}

/** The file's threads on both sides, with the comment being written in its own (or a new) thread. */
function threadsWithComposer(
  comments: readonly ReviewComment[],
  file: string,
  composer: Composer | null,
): ReviewThread[] {
  return SIDES.flatMap((side) => {
    const threads = threadsOf(comments, file, side);
    if (composer?.side !== side) return threads;
    const own = threads.find((thread) => thread.line === composer.endLine);
    if (own) {
      own.from = Math.min(own.from, composer.startLine);
      return threads;
    }
    const added = { side, line: composer.endLine, from: composer.startLine, comments: [] };
    return [...threads, added].sort((a, b) => a.line - b.line);
  });
}

function ThreadView({
  thread,
  composer,
  context,
  onDone,
}: {
  thread: ReviewThread;
  composer: Composer | null;
  context: ReviewContext | null;
  onDone: () => void;
}) {
  const { t } = useTranslation();
  const writing = composer !== null && composer.side === thread.side && composer.endLine === thread.line;
  return (
    <div className="flex max-w-3xl flex-col gap-1.5">
      {thread.comments.map((comment) => (
        <ReviewCommentItem key={comment.id} comment={comment} onEditDone={onDone} />
      ))}
      {writing && (
        <CommentEditor
          label={t("reviews.composer.label", { location: locationText(t, composer) })}
          caption={locationText(t, composer)}
          saveLabel={t("reviews.composer.save")}
          onSave={async (body) => {
            const reason = await useReviewsStore.getState().add({ subagentId: context?.subagent?.id ?? null, body });
            if (reason === null) onDone();
            return reason;
          }}
          onCancel={() => {
            useReviewsStore.getState().closeComposer();
            onDone();
          }}
        />
      )}
    </div>
  );
}

/**
 * A file's diff that takes review comments (TECHNICAL.md §3.5 Reviews): a "+" beside each line of
 * the sides shown (drag for a range; `Ctrl+M` comments the selection), the comment box and every
 * comment of the context under its last line. Comments are the active session's on the diff's
 * worktree (for the subagent selected under it when its work is there); with no active session
 * nobody could get them, so there is no "+". In the unified layout the old lines are not lines:
 * their comments are counted, with a way back to side by side (a jump to one switches the layout,
 * `requestJump`). The diff pane's `Diff` slot (the workbench fills it).
 */
export function ReviewedDiff({ source, original, modified, mode, wrap = false, onEscape, diffRef }: DiffBodyProps) {
  const { t } = useTranslation();
  const context = useReviewContext(source.worktree);
  const { comments } = useReviewComments(context?.scope ?? null);
  const file = source.file.path;
  const key = context === null ? null : scopeKey(context.scope);
  const composer = useReviewsStore((s) =>
    s.composer && key === scopeKey(s.composer.scope) && s.composer.file === file ? s.composer : null,
  );
  const jump = useReviewsStore((s) => s.jump);

  const threads = useMemo(() => threadsWithComposer(comments, file, composer), [comments, file, composer]);
  const blocks = useMemo<DiffBlock[]>(
    () => threads.map((thread) => ({ key: blockKey(thread.side, thread.line), side: thread.side, line: thread.line, from: thread.from })),
    [threads],
  );

  const [hosts, setHosts] = useState<ReadonlyMap<string, HTMLElement>>(() => new Map());
  const onBlockHost = useCallback((blockId: string, host: HTMLElement | null) => {
    setHosts((current) => {
      if ((current.get(blockId) ?? null) === host) return current;
      const next = new Map(current);
      if (host) next.set(blockId, host);
      else next.delete(blockId);
      return next;
    });
  }, []);

  const [focusRequest, setFocusRequest] = useState(0);
  const backToDiff = useCallback(() => {
    setFocusRequest((n) => n + 1);
  }, []);

  const reviewable = context !== null;
  const hasOld = source.left !== null;
  const hasNew = source.right !== null;
  // The sides shown that have lines to comment on; the same array until they change (`DiffView`
  // rebuilds its editor for a new one).
  const pickable = useMemo(() => {
    if (!reviewable) return NO_SIDES;
    return (mode === "split" ? SIDES : NEW_SIDE).filter((side) => (side === "old" ? hasOld : hasNew));
  }, [reviewable, mode, hasOld, hasNew]);
  const scope = context?.scope ?? null;
  const annotations: DiffAnnotations = {
    pickable,
    pickLabel: t("reviews.gutter.add"),
    onPick: (pick) => {
      if (scope) useReviewsStore.getState().openComposer(scope, { file, ...pick });
    },
    onBlockHost,
  };

  // A comment of the old side is only a line side by side (the jump switched the layout).
  const jumpHere = jump !== null && jump.file === file;
  const needsSplit = jumpHere && jump.side === "old" && mode === "unified";
  const reveal = useMemo<RevealRequest | null>(
    () => (jumpHere && !needsSplit ? { side: jump.side, line: jump.line, seq: jump.seq } : null),
    [jumpHere, needsSplit, jump],
  );

  const oldSideCount = mode === "unified" ? comments.filter((c) => c.file === file && c.side === "old").length : 0;

  return (
    <>
      {oldSideCount > 0 && (
        <div className="flex items-center gap-2 border-b border-border px-2 py-1 text-xs text-muted-foreground">
          <span>{t("reviews.unified.oldSide", { count: oldSideCount })}</span>
          <Button
            variant="link"
            size="xs"
            className="h-auto px-0"
            onClick={() => {
              useChangesStore.getState().setDiffMode("split");
            }}
          >
            {t("reviews.unified.showSplit")}
          </Button>
        </div>
      )}
      <DiffView
        sourceKey={source.key}
        original={original}
        modified={modified}
        mode={mode}
        wrap={wrap}
        fileName={file}
        {...(onEscape ? { onEscape } : {})}
        annotations={annotations}
        blocks={blocks}
        reveal={reveal}
        focusRequest={focusRequest}
        handleRef={diffRef}
      />
      {threads.map((thread) => {
        const id = blockKey(thread.side, thread.line);
        const host = hosts.get(id);
        return host
          ? createPortal(<ThreadView thread={thread} composer={composer} context={context} onDone={backToDiff} />, host, id)
          : null;
      })}
    </>
  );
}
