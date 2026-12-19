import { create } from "zustand";
import { NO_ANNOTATIONS, type Annotation, type PreviewState, type PreviewWidth } from "../../domain/previews";
import type { PickMode, PreviewNavigated, PreviewView, RunErrorKind } from "../../domain/types";
import { omitKey } from "@/shared/lib/records";

/**
 * The open previews (TECHNICAL.md §3.5 Preview) as the UI follows them — the page each shows
 * (`preview-navigated`), whether it is picking — and the annotations marked on each run's page,
 * kept until they are sent or removed.
 */

interface PreviewsState {
  previews: Readonly<Record<string, PreviewState>>;
  /** By run id. */
  annotations: Readonly<Record<string, readonly Annotation[]>>;
  /** Each project's preview width. */
  widths: Readonly<Record<string, PreviewWidth>>;
  /** Runs whose preview could not open, with why (cleared by a retry). */
  openFailures: Readonly<Record<string, RunErrorKind>>;
  opened: (view: PreviewView) => void;
  closed: (previewId: string) => void;
  navigated: (change: PreviewNavigated) => void;
  setPicking: (previewId: string, mode: PickMode | null) => void;
  addAnnotation: (runId: string, annotation: Annotation) => void;
  setThumbnail: (runId: string, annotationId: string, thumbnail: string) => void;
  setNote: (runId: string, annotationId: string, note: string) => void;
  removeAnnotation: (runId: string, annotationId: string) => void;
  clearAnnotations: (runId: string) => void;
  setWidth: (projectId: string, width: PreviewWidth) => void;
  setOpenFailure: (runId: string, kind: RunErrorKind | null) => void;
}

const INITIAL = { previews: {}, annotations: {}, widths: {}, openFailures: {} } satisfies Partial<PreviewsState>;

function updateAnnotation(
  state: PreviewsState,
  runId: string,
  annotationId: string,
  change: (annotation: Annotation) => Annotation,
): Partial<PreviewsState> {
  const list = state.annotations[runId];
  if (!list) return {};
  return { annotations: { ...state.annotations, [runId]: list.map((a) => (a.id === annotationId ? change(a) : a)) } };
}

export const usePreviewsStore = create<PreviewsState>()((set) => ({
  ...INITIAL,
  opened: (view) => {
    set((state) => {
      const known = state.previews[view.id];
      const runId = view.runId ?? known?.runId;
      if (!runId) return state;
      return {
        previews: {
          ...state.previews,
          [view.id]: known ?? {
            id: view.id,
            runId,
            url: view.url,
            title: null,
            canGoBack: false,
            canGoForward: false,
            picking: view.picking,
            canCapture: view.canCapture ?? true,
          },
        },
      };
    });
  },
  closed: (previewId) => {
    set((state) => {
      if (!(previewId in state.previews)) return state;
      return { previews: omitKey(state.previews, previewId) };
    });
  },
  navigated: ({ previewId, url, title, canGoBack, canGoForward }) => {
    set((state) => {
      const preview = state.previews[previewId];
      if (!preview) return state;
      return { previews: { ...state.previews, [previewId]: { ...preview, url, title, canGoBack, canGoForward } } };
    });
  },
  setPicking: (previewId, mode) => {
    set((state) => {
      const preview = state.previews[previewId];
      if (!preview || preview.picking === mode) return state;
      return { previews: { ...state.previews, [previewId]: { ...preview, picking: mode } } };
    });
  },
  addAnnotation: (runId, annotation) => {
    set((state) => ({
      annotations: { ...state.annotations, [runId]: [...(state.annotations[runId] ?? NO_ANNOTATIONS), annotation] },
    }));
  },
  setThumbnail: (runId, annotationId, thumbnail) => {
    set((state) => updateAnnotation(state, runId, annotationId, (a) => ({ ...a, thumbnail })));
  },
  setNote: (runId, annotationId, note) => {
    set((state) => updateAnnotation(state, runId, annotationId, (a) => ({ ...a, note })));
  },
  removeAnnotation: (runId, annotationId) => {
    set((state) => {
      const list = state.annotations[runId];
      if (!list) return state;
      return { annotations: { ...state.annotations, [runId]: list.filter((a) => a.id !== annotationId) } };
    });
  },
  clearAnnotations: (runId) => {
    set((state) => {
      if (!(runId in state.annotations)) return state;
      return { annotations: omitKey(state.annotations, runId) };
    });
  },
  setWidth: (projectId, width) => {
    set((state) => ({ widths: { ...state.widths, [projectId]: width } }));
  },
  setOpenFailure: (runId, kind) => {
    set((state) => {
      if (kind === null) return runId in state.openFailures ? { openFailures: omitKey(state.openFailures, runId) } : state;
      return { openFailures: { ...state.openFailures, [runId]: kind } };
    });
  },
}));
