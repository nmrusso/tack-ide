import { Camera, ChevronDown, Send, Trash2, X } from "lucide-react";
import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { RunView } from "@/features/runs/domain/types";
import { usePreviewsStore } from "@/features/runs/ui/stores/previewsStore";
import { NO_ANNOTATIONS, type Annotation } from "@/features/runs/domain/previews";
import { Button } from "@/shared/ui/atoms/button";
import { captureView, sendAnnotations } from "../actions/previewActions";
import { useRunOwner } from "../hooks/runText";

const textAreaClass =
  "w-full resize-none rounded-md border border-input bg-transparent px-2 py-1 text-xs outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 dark:bg-input/30";

/** One annotation: its snapshot, what it marks (selector, size, page, source) and its note. */
function AnnotationItem({ runId, annotation, index }: { runId: string; annotation: Annotation; index: number }) {
  const { t } = useTranslation();
  const noteId = useId();
  const kind = t(`runs.annotations.kinds.${annotation.kind}`);
  const size =
    annotation.width !== null && annotation.height !== null
      ? t("runs.annotations.size", { width: annotation.width, height: annotation.height })
      : null;
  return (
    <li
      aria-label={t("runs.annotations.itemLabel", { index: index + 1, kind, what: annotation.selector ?? "" })}
      className="flex flex-col gap-1.5 rounded-md border border-border bg-card p-2 text-xs"
    >
      <div className="flex items-start gap-2">
        {annotation.thumbnail ? (
          <img
            src={annotation.thumbnail}
            alt={t("runs.annotations.thumbnail")}
            className="h-14 w-20 shrink-0 rounded-sm border border-border bg-muted object-contain"
          />
        ) : (
          <span className="flex h-14 w-20 shrink-0 items-center justify-center rounded-sm border border-dashed border-border text-[10px] text-muted-foreground">
            {t("runs.annotations.noSnapshot")}
          </span>
        )}
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="flex items-center gap-1">
            <span className="shrink-0 rounded-sm bg-sky-500/15 px-1 text-[10px] font-medium text-sky-500">
              {t("runs.annotations.badge", { index: index + 1, kind })}
            </span>
            {size !== null && <span className="shrink-0 font-mono text-[10px] text-muted-foreground">{size}</span>}
          </span>
          {annotation.selector !== null && (
            <code className="truncate font-mono text-[11px]" title={annotation.selector}>
              {annotation.selector}
            </code>
          )}
          {annotation.source !== null && (
            <span className="truncate font-mono text-[10px] text-muted-foreground" title={annotation.source}>
              {t("runs.annotations.source", { source: annotation.source })}
            </span>
          )}
          <span className="truncate text-[10px] text-muted-foreground" title={annotation.url}>
            {t("runs.annotations.page", { url: annotation.url })}
          </span>
        </div>
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label={t("runs.annotations.remove")}
          title={t("runs.annotations.remove")}
          onClick={() => {
            usePreviewsStore.getState().removeAnnotation(runId, annotation.id);
          }}
        >
          <X aria-hidden />
        </Button>
      </div>
      <label htmlFor={noteId} className="sr-only">
        {t("runs.annotations.note")}
      </label>
      <textarea
        id={noteId}
        rows={2}
        value={annotation.note}
        placeholder={t("runs.annotations.notePlaceholder")}
        onChange={(event) => {
          usePreviewsStore.getState().setNote(runId, annotation.id, event.target.value);
        }}
        className={textAreaClass}
      />
    </li>
  );
}

/**
 * The annotations of a run's page (TECHNICAL.md §3.5 Preview): each mark with its snapshot and an
 * editable note, a capture of the whole view, and "Send to session" — typed into the run's
 * session's prompt (its parent session's, naming the subagent, for a subagent's run), not
 * submitted.
 */
export function AnnotationsPanel({ run, previewId, onHide }: { run: RunView; previewId: string | null; onHide: () => void }) {
  const { t } = useTranslation();
  const messageId = useId();
  const annotations = usePreviewsStore((s) => s.annotations[run.id] ?? NO_ANNOTATIONS);
  const canCapture = usePreviewsStore((s) => previewId !== null && (s.previews[previewId]?.canCapture ?? false));
  const captureTitle = previewId !== null && !canCapture ? t("runs.preview.captureUnavailable") : t("runs.annotations.captureView");
  const owner = useRunOwner(run);
  const [message, setMessage] = useState("");
  const [sending, setSending] = useState(false);
  const target = owner.subagent === null
    ? t("runs.annotations.sendTo", { session: owner.session })
    : t("runs.annotations.sendToSubagent", { session: owner.session, subagent: owner.subagent });

  return (
    <section
      aria-label={t("runs.annotations.title")}
      className="@container flex h-full min-h-0 w-full flex-col bg-sidebar"
    >
      <div className="flex items-center justify-between gap-2 border-b border-border px-2 py-1">
        <h3 className="text-xs font-semibold">{t("runs.annotations.title")}</h3>
        <div className="flex items-center gap-0.5">
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t("runs.annotations.captureView")}
            title={captureTitle}
            disabled={previewId === null || !canCapture}
            onClick={() => {
              if (previewId !== null) void captureView(previewId);
            }}
          >
            <Camera aria-hidden />
          </Button>
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t("runs.annotations.clear")}
            title={t("runs.annotations.clear")}
            disabled={annotations.length === 0}
            onClick={() => {
              usePreviewsStore.getState().clearAnnotations(run.id);
            }}
          >
            <Trash2 aria-hidden />
          </Button>
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t("runs.preview.hideAnnotations")}
            title={t("runs.preview.hideAnnotations")}
            onClick={onHide}
          >
            <ChevronDown aria-hidden />
          </Button>
        </div>
      </div>
      {/* Wide: the list, and the message beside it; narrow: the message under the list. */}
      <div className="flex min-h-0 flex-1 flex-col @lg:flex-row">
        <div className="min-h-0 flex-1 overflow-y-auto p-2">
          {annotations.length === 0 ? (
            <p className="text-xs text-muted-foreground">{t("runs.annotations.empty")}</p>
          ) : (
            <ol aria-label={t("runs.annotations.title")} className="flex flex-col gap-2">
              {annotations.map((annotation, index) => (
                <AnnotationItem key={annotation.id} runId={run.id} annotation={annotation} index={index} />
              ))}
            </ol>
          )}
        </div>
        <form
          className="flex shrink-0 flex-col gap-1.5 border-t border-border p-2 @lg:w-72 @lg:border-t-0 @lg:border-l"
          onSubmit={(event) => {
            event.preventDefault();
            if (sending) return;
            setSending(true);
            void sendAnnotations(
              run.id,
              {
                sessionId: run.sessionId,
                sessionName: owner.session,
                subagentId: run.subagentId,
                subagentName: owner.subagent,
              },
              message,
            ).then((sent) => {
              setSending(false);
              if (sent) setMessage("");
            });
          }}
        >
          <label htmlFor={messageId} className="text-[11px] text-muted-foreground">
            {t("runs.annotations.overall")}
          </label>
          <textarea
            id={messageId}
            rows={2}
            value={message}
            placeholder={t("runs.annotations.overallPlaceholder")}
            onChange={(event) => {
              setMessage(event.target.value);
            }}
            className={textAreaClass}
          />
          <p className="text-[10px] text-muted-foreground">{target}</p>
          <Button type="submit" size="sm" disabled={annotations.length === 0 || sending}>
            <Send aria-hidden />
            {t("runs.annotations.send")}
          </Button>
        </form>
      </div>
    </section>
  );
}
