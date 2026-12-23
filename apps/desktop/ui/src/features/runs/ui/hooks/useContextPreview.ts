import { useEffect, useState, type KeyboardEvent } from "react";
import { interfaceScale, setPaneMinimumSize, useEdgeHandleRoom, useInterfaceSizeStore, usePaneGridSize } from "@/features/layout";
import { useProjectsStore } from "@/features/projects";
import { scopedShortcutFor } from "@/shared/shortcuts";
import { PREVIEW_LAYOUT, previewMinimumSize } from "../../domain/previewLayout";
import { NO_ANNOTATIONS, PREVIEW_WIDTHS, previewOfRun, type PreviewState, type PreviewWidth } from "../../domain/previews";
import { isRunLive, previewedRun } from "../../domain/runs";
import type { RunErrorKind, RunView } from "../../domain/types";
import { stopPicking } from "../actions/previewActions";
import { usePreviewsStore } from "../stores/previewsStore";
import type { RunContext } from "../stores/runContext";
import { useRunsStore } from "../stores/runsStore";

/** What the preview of a context shows and how its parts are laid out (`ContextPreview`). */
export interface ContextPreviewState {
  /** The run the context's worktree previews, if any. */
  run: RunView | undefined;
  /** Every run of the context's worktree (a choice when there are several). */
  runsHere: readonly RunView[];
  /** The open preview of that run, if any. */
  preview: PreviewState | undefined;
  /** Its page shows (a live run with a URL whose preview did not fail to open). */
  showsPage: boolean;
  width: PreviewWidth;
  /** The project is the one on screen (its preview may be drawn). */
  onScreen: boolean;
  /** How many annotations the run has. */
  count: number;
  annotationsOpen: boolean;
  toggleAnnotations: () => void;
  hideAnnotations: () => void;
  /** The annotations show below the page (open, and there is a run). */
  annotationsShown: boolean;
  annotationsHeight: number;
  setAnnotationsHeight: (height: number) => void;
  /** `Esc` while picking stops picking. */
  onKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void;
}

/**
 * Gives the preview's pane its minimum size while it shows (the grid keeps it wherever the pane
 * moves): at a device width the sash stops before the page would be squeezed, the annotations'
 * height counted, within what the grid (its size, from the workbench) can spare; the grid's own
 * minimum once the page fills the pane, and when the preview goes. A device width is in the window's
 * pixels (the page is not zoomed with the interface), the pane's in CSS ones. The room the page leaves
 * to the window's edge handles is added wherever the pane is.
 */
function usePaneMinimum(projectId: string, panelId: string, device: number | null, annotationsHeight: number | null): void {
  const available = usePaneGridSize(projectId);
  const scale = useInterfaceSizeStore(interfaceScale);
  const edges = useEdgeHandleRoom();
  const page = device === null ? null : Math.ceil(device / scale) + edges;
  const { width, height } = previewMinimumSize(page, annotationsHeight, available);
  useEffect(() => {
    setPaneMinimumSize(projectId, panelId, { width, height });
  }, [projectId, panelId, width, height]);
  useEffect(
    () => () => {
      setPaneMinimumSize(projectId, panelId, null);
    },
    [projectId, panelId],
  );
}

/** The annotations' visibility: open when the run has some, and again when a new mark arrives. */
function useAnnotationsOpen(count: number): [boolean, (open: boolean | ((open: boolean) => boolean)) => void] {
  const [annotationsOpen, setAnnotationsOpen] = useState(count > 0);
  const [seenCount, setSeenCount] = useState(count);
  // A mark just arrived: show the annotations.
  if (count !== seenCount) {
    setSeenCount(count);
    if (count > seenCount) setAnnotationsOpen(true);
  }
  return [annotationsOpen, setAnnotationsOpen];
}

/**
 * The preview of a context (TECHNICAL.md §3.5 Preview): the run its worktree previews and that
 * run's open preview, the width, the annotations below the page (shown when one arrives), and the
 * pane's minimum size while a device width shows.
 */
export function useContextPreview(projectId: string, panelId: string, context: RunContext): ContextPreviewState {
  const runs = useRunsStore((s) => s.runs);
  const followed = useRunsStore((s) => s.followed[context.worktree]);
  const run = previewedRun(runs, context.worktree, followed);
  const preview = usePreviewsStore((s) => previewOfRun(s.previews, run?.id ?? null));
  const count = usePreviewsStore((s) => (run ? (s.annotations[run.id] ?? NO_ANNOTATIONS).length : 0));
  const width = usePreviewsStore((s) => s.widths[projectId] ?? "fill");
  const failure: RunErrorKind | undefined = usePreviewsStore((s) => (run ? s.openFailures[run.id] : undefined));
  const onScreen = useProjectsStore((s) => s.activeProjectId === projectId);
  const [annotationsOpen, setAnnotationsOpen] = useAnnotationsOpen(count);
  const [annotationsHeight, setAnnotationsHeight] = useState<number>(PREVIEW_LAYOUT.defaultAnnotations);
  const annotationsShown = annotationsOpen && run !== undefined;
  usePaneMinimum(projectId, panelId, PREVIEW_WIDTHS[width], annotationsShown ? annotationsHeight : null);

  return {
    run,
    runsHere: runs.filter((r) => r.worktree === context.worktree),
    preview,
    showsPage: run !== undefined && isRunLive(run) && run.url !== null && failure === undefined,
    width,
    onScreen,
    count,
    annotationsOpen,
    toggleAnnotations: () => {
      setAnnotationsOpen((open) => !open);
    },
    hideAnnotations: () => {
      setAnnotationsOpen(false);
    },
    annotationsShown,
    annotationsHeight,
    setAnnotationsHeight,
    onKeyDown: (event) => {
      if (!preview?.picking) return;
      if (scopedShortcutFor("preview", event.nativeEvent) !== "preview.stopPicking") return;
      event.preventDefault();
      void stopPicking(preview.id);
    },
  };
}
