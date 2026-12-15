import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import type { ReviewContext } from "@/features/reviews/domain/reviewContext";
import { unsentKey, type SendBlock } from "@/features/reviews/domain/reviewComments";
import type { ReviewComment, ReviewErrorReason, ReviewTarget } from "@/features/reviews/domain/types";
import { useReviewsStore } from "@/features/reviews/ui/stores/reviewsStore";
import { activateSession, sessionLabel } from "@/features/sessions";
import { PREVIEW_DELAY_MS, useDebouncedRequest } from "@/shared/hooks/useDebouncedRequest";
import { showToast } from "@/shared/state/toasts";
import { Button } from "@/shared/ui/atoms/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/ui/atoms/dialog";
import { Label } from "@/shared/ui/atoms/label";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { Notice } from "@/shared/ui/molecules/notice";
import { ReviewWarnings } from "./ReviewWarnings";
import { sendBlockText, targetText } from "./reviewText";

interface SendReviewDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  context: ReviewContext;
  subagentId: string | null;
  /** Who it is about until the preview says it (the backend's word). */
  target: ReviewTarget;
  /** The comments it carries; they can change while the dialog is open. */
  unsent: readonly ReviewComment[];
  block: SendBlock | null;
  queued: boolean;
}

/** The backend refused to compose the message for the note asked. */
class PreviewRefused extends Error {
  constructor(readonly reason: ReviewErrorReason) {
    super(reason);
  }
}

function SendReviewForm({
  context,
  subagentId,
  target,
  unsent,
  block,
  queued,
  onSent,
}: Omit<SendReviewDialogProps, "open" | "onOpenChange"> & { onSent: () => void }) {
  const { t } = useTranslation();
  const [note, setNote] = useState("");
  const { sessionId, worktreePath } = context.scope;
  /** What the review is of and for, the note aside. */
  const subjectKey = JSON.stringify([sessionId, worktreePath, subagentId, unsentKey(unsent)]);
  /** The same as it was when the user last read the message (or opened the dialog). */
  const [readKey, setReadKey] = useState(subjectKey);
  /** How many times the backend refused the previewed message because the review reads differently now. */
  const [refusals, setRefusals] = useState(0);
  const [outdated, setOutdated] = useState(false);
  /** What the message being sent was previewed for; sending marks its comments, which asks nothing again. */
  const [sendingKey, setSendingKey] = useState<string | null>(null);
  const sending = sendingKey !== null;
  const [error, setError] = useState<ReviewErrorReason | null>(null);
  const noteId = useId();
  const session = sessionLabel(t, context.session);
  const request = { sessionId, worktreePath, subagentId, note: note.trim() === "" ? null : note };
  const requestedNote = request.note;

  const previewKey = JSON.stringify([subjectKey, requestedNote, refusals]);

  const preview = useDebouncedRequest(
    sendingKey ?? previewKey,
    () =>
      useReviewsStore
        .getState()
        .preview({ sessionId, worktreePath, subagentId, note: requestedNote })
        .then((result) => {
          if (!result.ok) throw new PreviewRefused(result.reason);
          return result.preview;
        }),
    // An empty note is asked at once: only typing waits for the note to rest.
    requestedNote === null ? 0 : PREVIEW_DELAY_MS,
  );

  // The last message composed stays while the next is asked and through a refusal.
  const shown = preview.data;
  // Only the message shown for this very note and review is sent.
  const ready = preview.status === "ready" ? preview.data : null;
  // The message changed for another reason than the note being typed: the user reads it again first.
  const unread = !sending && (outdated || subjectKey !== readKey);
  const failed =
    preview.status !== "error" ? null : preview.error instanceof PreviewRefused ? preview.error.reason : "unexpected";

  const send = async (previewedMessage: string) => {
    setSendingKey(previewKey);
    setError(null);
    const result = await useReviewsStore.getState().send({ ...request, previewedMessage });
    if (!result.ok) {
      setSendingKey(null);
      if (result.reason === "previewOutdated") {
        setOutdated(true);
        setRefusals((count) => count + 1);
      } else {
        setError(result.reason);
      }
      return;
    }
    showToast(t(result.sent.delivery === "queued" ? "reviews.send.queued" : "reviews.send.delivered", { session }));
    onSent();
    // Where it went: the session shows, its terminal focused.
    activateSession(sessionId);
  };

  return (
    <>
      <DialogHeader>
        <DialogTitle>{t("reviews.send.title")}</DialogTitle>
        <DialogDescription>{t("reviews.send.description")}</DialogDescription>
      </DialogHeader>
      <p className="text-sm">
        {targetText(t, shown?.target ?? target, session)}
        <span className="text-muted-foreground"> · {t("reviews.send.count", { count: shown?.commentCount ?? unsent.length })}</span>
      </p>
      <div className="grid gap-1.5">
        <Label htmlFor={noteId}>{t("reviews.send.note")}</Label>
        <textarea
          id={noteId}
          value={note}
          rows={2}
          placeholder={t("reviews.send.notePlaceholder")}
          onChange={(event) => {
            setNote(event.target.value);
          }}
          className="w-full resize-y rounded-md border border-input bg-transparent px-2 py-1.5 text-sm outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50"
        />
      </div>
      <section aria-label={t("reviews.send.preview")} className="grid min-w-0 gap-1.5">
        <h3 className="text-xs font-medium text-muted-foreground">{t("reviews.send.preview")}</h3>
        {failed !== null ? (
          <p role="alert" className="text-xs text-destructive">
            {t(`reviews.errors.${failed}`)}
          </p>
        ) : shown ? (
          <pre className="max-h-72 overflow-auto rounded-md border border-border bg-muted/40 p-2 font-mono text-xs break-words whitespace-pre-wrap">
            <VisibleText>{shown.message}</VisibleText>
          </pre>
        ) : (
          <p className="text-xs text-muted-foreground">{t("reviews.send.previewLoading")}</p>
        )}
      </section>
      {failed === null && shown && <ReviewWarnings warnings={shown.warnings} />}
      <div role="status" className="contents">
        {unread && (
          <Notice tone="warning">
            <p>{t(outdated ? "reviews.errors.previewOutdated" : "reviews.send.changed")}</p>
            <Button
              variant="outline"
              size="xs"
              disabled={ready === null}
              onClick={() => {
                setReadKey(subjectKey);
                setOutdated(false);
              }}
              className="self-start"
            >
              {t("reviews.send.readAgain")}
            </Button>
          </Notice>
        )}
      </div>
      {block !== null ? (
        <p className="text-xs text-warning">{sendBlockText(t, block)}</p>
      ) : (
        queued && <p className="text-xs text-muted-foreground">{t("reviews.send.queuedHint")}</p>
      )}
      {error !== null && (
        <p role="alert" className="text-xs text-destructive">
          {t(`reviews.errors.${error}`)}
        </p>
      )}
      <DialogFooter>
        <Button variant="ghost" onClick={onSent}>
          {t("reviews.send.cancel")}
        </Button>
        <Button
          disabled={block !== null || sending || unsent.length === 0 || ready === null || unread}
          onClick={() => {
            if (ready !== null) void send(ready.message);
          }}
        >
          {sending ? t("reviews.send.sending") : t("reviews.send.submit")}
        </Button>
      </DialogFooter>
    </>
  );
}

/**
 * Sends the context's unsent comments to the session (TECHNICAL.md §3.5 Reviews): an optional
 * overall note, the exact message (previewed by the backend as the note changes) and who it is
 * about. When the review changes meanwhile (its comments, who it is about), or the backend refuses the message as outdated, the new
 * message is fetched and the user reads it before sending. A working agent gets it queued; a session that cannot take it now says why.
 */
export function SendReviewDialog({ open, onOpenChange, ...form }: SendReviewDialogProps) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-2xl">
        {open && (
          <DialogBoundary>
            <SendReviewForm
              {...form}
              onSent={() => {
                onOpenChange(false);
              }}
            />
          </DialogBoundary>
        )}
      </DialogContent>
    </Dialog>
  );
}
