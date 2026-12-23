import { Pencil, Trash2 } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { ReviewComment } from "@/features/reviews/domain/types";
import { useReviewsStore } from "@/features/reviews/ui/stores/reviewsStore";
import { useNow } from "@/shared/hooks/useNow";
import { formatRelativeTime } from "@/shared/lib/relativeTime";
import { showToast } from "@/shared/state/toasts";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { CommentEditor } from "./CommentEditor";
import { locationText } from "./reviewText";

function StateBadge({ comment }: { comment: ReviewComment }) {
  const { t, i18n } = useTranslation();
  const now = useNow(30_000);
  if (comment.state === "outdated") {
    return (
      <span
        title={t("reviews.comment.outdatedHelp")}
        className="rounded bg-warning/15 px-1 text-[10px] font-medium text-warning uppercase"
      >
        {t("reviews.comment.outdated")}
      </span>
    );
  }
  if (comment.state === "sent") {
    const time = comment.sentAt === null ? "" : formatRelativeTime(comment.sentAt, now, i18n.language);
    return <span className="text-[10px] text-muted-foreground">{t("reviews.comment.sent", { time })}</span>;
  }
  return null;
}

interface ReviewCommentItemProps {
  comment: ReviewComment;
  /** Shown first in its header (the review bar names where each comment is). */
  heading?: ReactNode;
  /** Called once an edit is saved or cancelled (the diff gives the keyboard back to its editor). */
  onEditDone?: () => void;
}

/**
 * One comment: its state (outdated ones quote the lines they were written on), its text, and Edit
 * (not once sent: it is what the agent got) and Delete.
 */
export function ReviewCommentItem({ comment, heading, onEditDone }: ReviewCommentItemProps) {
  const { t } = useTranslation();
  const [editing, setEditing] = useState(false);
  useEffect(() => {
    if (!editing) return undefined;
    const { setEditing: mark } = useReviewsStore.getState();
    mark(comment.id, true);
    return () => {
      mark(comment.id, false);
    };
  }, [editing, comment.id]);
  const location = locationText(t, comment);
  const sent = comment.state === "sent";

  const remove = async () => {
    const reason = await useReviewsStore.getState().remove(comment.id);
    if (reason !== null) showToast(t(`reviews.errors.${reason}`), "warning");
  };

  return (
    <article
      aria-label={location}
      className={cn("flex flex-col gap-1 rounded-md border border-border bg-card px-2 py-1.5 text-xs", sent && "opacity-90 dark:opacity-70")}
    >
      <header className="flex min-w-0 items-center gap-1.5">
        {heading}
        <StateBadge comment={comment} />
        <div className="ml-auto flex shrink-0 gap-0.5">
          {!sent && !editing && (
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label={t("reviews.comment.editLabel", { location })}
              title={t("reviews.comment.edit")}
              onClick={() => {
                setEditing(true);
              }}
            >
              <Pencil aria-hidden />
            </Button>
          )}
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t("reviews.comment.deleteLabel", { location })}
            title={t("reviews.comment.delete")}
            onClick={() => void remove()}
          >
            <Trash2 aria-hidden />
          </Button>
        </div>
      </header>
      {comment.state === "outdated" && (
        <pre className="overflow-x-auto rounded bg-muted/60 px-1.5 py-1 font-mono text-[11px] text-muted-foreground">
          {comment.snippet}
        </pre>
      )}
      {editing ? (
        <CommentEditor
          label={t("reviews.comment.editing", { location })}
          initial={comment.body}
          saveLabel={t("reviews.comment.save")}
          onSave={async (body) => {
            const reason = await useReviewsStore.getState().update(comment.id, body);
            if (reason === null) {
              setEditing(false);
              onEditDone?.();
            }
            return reason;
          }}
          onCancel={() => {
            setEditing(false);
            onEditDone?.();
          }}
        />
      ) : (
        <p className="break-words whitespace-pre-wrap text-foreground">{comment.body}</p>
      )}
    </article>
  );
}
