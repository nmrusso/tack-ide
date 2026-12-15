import { ChevronDown, ChevronRight, MessageSquare, Send } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useAgentsStore } from "@/features/agents";
import type { ChangeSetView_Serialize } from "@/bindings";
import { onBranchDiff, uncommittedDiff, useChangesStore, type DiffSource } from "@/features/changes";
import { isUnsent, reviewSubagentId, sendBlock, sentBatches, willQueue } from "@/features/reviews/domain/reviewComments";
import type { ReviewComment, ReviewTarget } from "@/features/reviews/domain/types";
import { useReviewContext } from "@/features/reviews/ui/hooks/useReviewContext";
import { useReviewsStore } from "@/features/reviews/ui/stores/reviewsStore";
import { sessionLabel } from "@/features/sessions";
import { useNow } from "@/shared/hooks/useNow";
import { formatRelativeTime } from "@/shared/lib/relativeTime";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { ReviewCommentItem } from "./ReviewCommentItem";
import { locationText, sendBlockText, targetText } from "./reviewText";
import { SendReviewDialog } from "./SendReviewDialog";
import { useReviewComments } from "../hooks/useReviewComments";

/** The diff a comment is on, from the worktree's change lists (uncommitted first); `null` when gone. */
function diffOf(changes: ChangeSetView_Serialize | null, worktreePath: string, comment: ReviewComment): DiffSource | null {
  if (changes?.root !== worktreePath) return null;
  const uncommitted = changes.uncommitted.find((f) => f.path === comment.file);
  if (uncommitted) return uncommittedDiff(changes, uncommitted);
  const onBranch = changes.onBranch.find((f) => f.path === comment.file);
  return onBranch ? onBranchDiff(changes, onBranch) : null;
}

function JumpHeading({ comment, source }: { comment: ReviewComment; source: DiffSource | null }) {
  const { t } = useTranslation();
  const location = locationText(t, comment);
  return (
    <button
      type="button"
      disabled={source === null}
      aria-label={t("reviews.comment.jump", { location })}
      title={location}
      onClick={() => {
        if (!source) return;
        void useChangesStore.getState().openDiff(source);
        useReviewsStore.getState().requestJump({ file: comment.file, side: comment.side, line: comment.startLine });
      }}
      className="min-w-0 truncate text-left font-mono text-[11px] text-primary hover:underline disabled:text-muted-foreground disabled:no-underline"
    >
      {location}
    </button>
  );
}

function SentHistory({
  comments,
  sourceOf,
}: {
  comments: readonly ReviewComment[];
  sourceOf: (comment: ReviewComment) => DiffSource | null;
}) {
  const { t, i18n } = useTranslation();
  const [open, setOpen] = useState(false);
  const now = useNow(30_000);
  const batches = sentBatches(comments);
  const total = batches.reduce((sum, batch) => sum + batch.comments.length, 0);
  if (total === 0) return null;
  return (
    <div className="flex flex-col gap-1">
      <button
        type="button"
        aria-expanded={open}
        onClick={() => {
          setOpen(!open);
        }}
        className="flex items-center gap-1 text-left text-xs text-muted-foreground hover:text-foreground"
      >
        {open ? <ChevronDown aria-hidden className="size-3" /> : <ChevronRight aria-hidden className="size-3" />}
        {t("reviews.bar.history", { count: total })}
      </button>
      {open &&
        batches.map((batch) => (
          <div key={batch.sentAt ?? "unknown"} className="flex flex-col gap-1 pl-4">
            <p className="text-[11px] text-muted-foreground">
              {t("reviews.bar.batch", {
                count: batch.comments.length,
                time: batch.sentAt === null ? "" : formatRelativeTime(batch.sentAt, now, i18n.language),
              })}
            </p>
            {batch.comments.map((comment) => (
              <ReviewCommentItem
                key={comment.id}
                comment={comment}
                heading={<JumpHeading comment={comment} source={sourceOf(comment)} />}
              />
            ))}
          </div>
        ))}
    </div>
  );
}

interface ReviewBarProps {
  /** The worktree root the comments are on, as Changes reports it; `null` while unknown. */
  worktreePath: string | null;
  /** Only that line (under a diff): the comments are beside their code. */
  compact?: boolean;
}

/**
 * The review of the work in a worktree (TECHNICAL.md §3.5 Reviews): "Review (N)" with the unsent
 * comments (each jumps to its line, and can be edited or deleted), who it goes to, Send (disabled
 * with the reason while the session cannot take it) and the reviews sent before. One line; in the
 * Changes tab its title opens the rest.
 */
export function ReviewBar({ worktreePath, compact = false }: ReviewBarProps) {
  const { t } = useTranslation();
  const context = useReviewContext(worktreePath);
  const { comments, loadState } = useReviewComments(context?.scope ?? null);
  const changes = useChangesStore((s) => s.changes);
  const [sending, setSending] = useState(false);
  const [open, setOpen] = useState(false);
  const unsent = comments.filter(isUnsent);
  const subagentId = context === null ? null : reviewSubagentId(context.subagent?.id ?? null, unsent);
  const run = useAgentsStore((s) =>
    context === null || subagentId === null ? undefined : s.runs[context.scope.sessionId]?.find((r) => r.id === subagentId),
  );

  if (context === null || worktreePath === null) {
    return compact ? null : <p className="truncate text-xs text-muted-foreground">{t("reviews.bar.noSession")}</p>;
  }
  if (compact && comments.length === 0) return null;

  const target: ReviewTarget =
    subagentId === null
      ? { kind: "session" }
      : { kind: "subagent", agentId: subagentId, agentType: run?.agentType ?? null, description: run?.description ?? null };
  const session = sessionLabel(t, context.session);
  const title = t("reviews.bar.title", { count: unsent.length });
  const Chevron = open ? ChevronDown : ChevronRight;
  const block = sendBlock(context.session.status);
  const blockReason = block === null ? undefined : sendBlockText(t, block);
  const sourceOf = (comment: ReviewComment) => diffOf(changes, worktreePath, comment);

  return (
    <section
      aria-label={t("reviews.bar.label")}
      className={cn(
        "flex flex-col gap-2 text-xs",
        compact && "border-t border-border px-2 py-1",
        !compact && open && "rounded-md border border-border bg-card/40 p-2",
      )}
    >
      <div className="flex min-w-0 items-center gap-2">
        {compact ? (
          <>
            <MessageSquare aria-hidden className="size-3.5 shrink-0 text-muted-foreground" />
            <span className="shrink-0 font-medium">{title}</span>
          </>
        ) : (
          <button
            type="button"
            aria-expanded={open}
            onClick={() => {
              setOpen(!open);
            }}
            className="flex shrink-0 items-center gap-1 rounded-sm font-medium outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
          >
            <Chevron aria-hidden className="size-3 text-muted-foreground" />
            {title}
          </button>
        )}
        <span className="min-w-0 flex-1 truncate text-muted-foreground" title={targetText(t, target, session)}>
          {targetText(t, target, session)}
        </span>
        <span title={blockReason} className="shrink-0">
          <Button
            size="xs"
            aria-label={t("reviews.bar.sendLabel")}
            disabled={block !== null || unsent.length === 0}
            onClick={() => {
              setSending(true);
            }}
          >
            <Send aria-hidden />
            {t("reviews.bar.send")}
          </Button>
        </span>
      </div>
      {!compact && loadState === "failed" && (
        <p role="alert" className="text-destructive">
          {t("reviews.bar.loadFailed")}{" "}
          <Button
            variant="link"
            size="xs"
            className="h-auto px-0"
            onClick={() => void useReviewsStore.getState().load(context.scope)}
          >
            {t("common.retry")}
          </Button>
        </p>
      )}
      {!compact && open && (
        <>
          {blockReason !== undefined && unsent.length > 0 && <p className="text-warning">{blockReason}</p>}
          {loadState === "loaded" && comments.length === 0 && (
            <p className="text-muted-foreground">{t("reviews.bar.empty")}</p>
          )}
          {unsent.length > 0 && (
            <ul className="flex flex-col gap-1.5">
              {unsent.map((comment) => (
                <li key={comment.id}>
                  <ReviewCommentItem
                    comment={comment}
                    heading={<JumpHeading comment={comment} source={sourceOf(comment)} />}
                  />
                </li>
              ))}
            </ul>
          )}
          <SentHistory comments={comments} sourceOf={sourceOf} />
        </>
      )}
      <SendReviewDialog
        open={sending}
        onOpenChange={setSending}
        context={context}
        subagentId={subagentId}
        target={target}
        unsent={unsent}
        block={block}
        queued={willQueue(context.session.status)}
      />
    </section>
  );
}
