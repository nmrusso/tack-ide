import { useRef, type RefObject } from "react";
import { useTranslation } from "react-i18next";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import type { PreviewState } from "../../domain/previews";
import type { RunView } from "../../domain/types";
import { stopPicking } from "../actions/previewActions";
import { useContextPreview } from "../hooks/useContextPreview";
import { RUN_STATUS_DOT } from "../hooks/runText";
import type { RunContext } from "../stores/runContext";
import { useRunsStore } from "../stores/runsStore";
import { AnnotationsPanel } from "./AnnotationsPanel";
import { AnnotationsSplitter } from "./AnnotationsSplitter";
import { PreviewNoPage } from "./PreviewNoPage";
import { PreviewSlot } from "./PreviewSlot";
import { PreviewToolbar } from "./PreviewToolbar";

/** Choose another run of the same worktree when several run there. */
function RunsHere({ runs, shown }: { runs: readonly RunView[]; shown: RunView }) {
  const { t } = useTranslation();
  if (runs.length < 2) return null;
  return (
    <div className="flex shrink-0 items-center gap-1 border-b border-border px-2 py-0.5 text-[11px] text-muted-foreground">
      {t("runs.preview.runs")}
      <Select
        value={shown.id}
        onValueChange={(runId) => {
          useRunsStore.getState().follow(shown.worktree, runId);
        }}
      >
        <SelectTrigger size="xs" aria-label={t("runs.preview.runs")} title={t("runs.preview.runs")} className="w-auto max-w-40">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {runs.map((run) => (
            <SelectItem key={run.id} value={run.id} className="text-xs">
              <span aria-hidden className={cn("size-1.5 rounded-full", RUN_STATUS_DOT[run.status])} />
              {run.name}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}

/** While Element or Capture is on: what to do, and a way out. */
function PickingBanner({ preview }: { preview: PreviewState | undefined }) {
  const { t } = useTranslation();
  if (!preview?.picking) return null;
  return (
    <div role="status" className="flex shrink-0 items-center justify-between gap-2 bg-sky-500/15 px-2 py-1 text-[11px] text-sky-500">
      <span>{t(`runs.preview.picking.${preview.picking}`)}</span>
      <Button variant="ghost" size="xs" onClick={() => { void stopPicking(preview.id); }}>
        {t("runs.preview.stopPicking")}
      </Button>
    </div>
  );
}

/** The preview of the context: the page of its run, or what to do to get one (`useContextPreview`). */
export function ContextPreview({
  projectId,
  panelId,
  context,
  addressRef,
}: {
  projectId: string;
  panelId: string;
  context: RunContext;
  addressRef: RefObject<HTMLInputElement | null>;
}) {
  const shown = useContextPreview(projectId, panelId, context);
  // The page and the annotations' area (the splitter measures it).
  const bodyRef = useRef<HTMLDivElement>(null);
  const { run, preview } = shown;

  return (
    <div className="flex h-full min-h-0 flex-col" onKeyDown={shown.onKeyDown}>
      <PreviewToolbar
        projectId={projectId}
        preview={preview}
        annotationsOpen={shown.annotationsOpen}
        onToggleAnnotations={shown.toggleAnnotations}
        count={shown.count}
        addressRef={addressRef}
      />
      {run && <RunsHere runs={shown.runsHere} shown={run} />}
      <PickingBanner preview={preview} />
      {/* The page above, the annotations below it (never beside: a device width stays exact). */}
      <div ref={bodyRef} data-preview-body className="flex min-h-0 flex-1 flex-col">
        <div className="min-h-0 min-w-0 flex-1">
          {shown.showsPage && run ? (
            <PreviewSlot slotId={projectId} projectId={projectId} runId={run.id} worktree={run.worktree} onScreen={shown.onScreen} width={shown.width} />
          ) : (
            <PreviewNoPage context={context} run={run} />
          )}
        </div>
        {shown.annotationsShown && run && (
          <>
            <AnnotationsSplitter height={shown.annotationsHeight} bodyRef={bodyRef} onHeight={shown.setAnnotationsHeight} />
            <div style={{ height: shown.annotationsHeight }} className="min-h-0 shrink-0">
              <AnnotationsPanel run={run} previewId={preview?.id ?? null} onHide={shown.hideAnnotations} />
            </div>
          </>
        )}
      </div>
    </div>
  );
}
