import * as api from "@/features/runs/adapters/runsApi";
import type { PickMode, PreviewNavigation } from "@/features/runs/domain/types";
import { usePreviewsStore } from "@/features/runs/ui/stores/previewsStore";
import { annotationInput, type Annotation } from "@/features/runs/domain/previews";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";
import { loadThumbnail } from "./previewHost";
import { runErrorText } from "./runActions";

/**
 * What the preview pane's toolbar does (TECHNICAL.md §3.5 Preview): navigation, Element and Capture
 * modes (each mark arrives as `preview-picked` and becomes an annotation), a capture of the whole
 * view, and "Send to session".
 */

const previews = () => usePreviewsStore.getState();

function failed(error: unknown): void {
  showToast(runErrorText(error), "warning");
}

export function navigate(previewId: string, navigation: PreviewNavigation): void {
  api.navigatePreview(previewId, navigation).catch(failed);
}

/** Turns a picking mode on, or off when it is the one on (the same button again, or `Esc`). */
export async function togglePicking(previewId: string, mode: PickMode): Promise<void> {
  const current = previews().previews[previewId]?.picking ?? null;
  try {
    if (current === mode) {
      previews().setPicking(previewId, null);
      await api.stopPreviewPicking(previewId);
    } else {
      previews().setPicking(previewId, mode);
      await api.startPreviewPicking(previewId, mode);
    }
  } catch (error) {
    previews().setPicking(previewId, current);
    failed(error);
  }
}

export async function stopPicking(previewId: string): Promise<void> {
  if ((previews().previews[previewId]?.picking ?? null) === null) return;
  previews().setPicking(previewId, null);
  await api.stopPreviewPicking(previewId).catch(failed);
}

/** Captures what the preview shows as an annotation of its run. */
export async function captureView(previewId: string): Promise<void> {
  const preview = previews().previews[previewId];
  if (!preview) return;
  try {
    const path = await api.capturePreview(previewId, { kind: "visible" });
    const annotation: Annotation = {
      id: crypto.randomUUID(),
      kind: "view",
      snapshotPath: path,
      thumbnail: null,
      url: preview.url,
      selector: null,
      width: null,
      height: null,
      source: null,
      text: null,
      note: "",
    };
    previews().addAnnotation(preview.runId, annotation);
    loadThumbnail(preview.runId, annotation.id, path);
  } catch (error) {
    failed(error);
  }
}

/** Who annotations of a run go to: its session, naming its subagent when it is one's. */
export interface AnnotationsTarget {
  sessionId: string;
  sessionName: string;
  subagentId: string | null;
  subagentName: string | null;
}

/**
 * Types a run's annotations into its session's prompt (not submitted) and says how it went; the
 * sent ones are cleared. Resolves to whether they were sent.
 */
export async function sendAnnotations(runId: string, target: AnnotationsTarget, note: string): Promise<boolean> {
  const run = useRunsStore.getState().runs.find((r) => r.id === runId);
  const annotations = previews().annotations[runId] ?? [];
  if (annotations.length === 0) return false;
  try {
    const sent = await api.sendPreviewAnnotations({
      sessionId: target.sessionId,
      subagentId: target.subagentId,
      worktree: run?.worktree ?? null,
      annotations: annotations.map(annotationInput),
      note: note.trim() || null,
    });
    previews().clearAnnotations(runId);
    const values = { count: annotations.length, session: target.sessionName, subagent: target.subagentName ?? "" };
    const key = target.subagentId === null ? sent.delivery : (`${sent.delivery}Subagent` as const);
    showToast(i18n.t(`runs.annotations.sent.${key}`, values));
    return true;
  } catch (error) {
    failed(error);
    return false;
  }
}
