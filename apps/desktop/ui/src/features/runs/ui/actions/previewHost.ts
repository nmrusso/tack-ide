import * as api from "@/features/runs/adapters/runsApi";
import type { PreviewKeyPressed, PreviewPicked, PreviewRect } from "@/features/runs/domain/types";
import { usePreviewsStore } from "@/features/runs/ui/stores/previewsStore";
import { annotationOfPick, previewOfRun } from "@/features/runs/domain/previews";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { isRunLive } from "@/features/runs/domain/runs";
import { useSessionDragStore } from "@/features/sessions";
import { dispatchShortcut } from "@/shared/shortcuts";
import { useOverlaysStore } from "@/shared/state/overlays";

/**
 * Keeps the native previews (TECHNICAL.md §3.5 Preview: child webviews drawn above the app) in step
 * with the preview panes. Each pane reports a slot: the run it shows and its rect on screen (`null`
 * while off screen). The run of every slot on screen gets its preview, moved over the slot and
 * shown; every other preview hides (it keeps its page). A preview whose run ended closes. While an
 * overlay of the app is over them (menus, dialogs, toasts on top, a drag), every preview is
 * suspended. Calls go out only for changes.
 */

export interface PreviewSlot {
  runId: string | null;
  worktree: string | null;
  /** CSS pixels of the window; `null` while the slot is not on screen. */
  rect: PreviewRect | null;
}

const slots = new Map<string, PreviewSlot>();
/** Runs whose preview is being opened. */
const opening = new Set<string>();
/** What each open preview was last told: its bounds (as text) and whether it is visible. */
const told = new Map<string, { bounds: string; visible: boolean }>();
let suspended = false;

function warn(action: string): (error: unknown) => void {
  return (error) => {
    console.warn(`preview ${action} failed`, error);
  };
}

const hasArea = (rect: PreviewRect | null): rect is PreviewRect =>
  rect !== null && (rect.width ?? 0) >= 1 && (rect.height ?? 0) >= 1;

/** The previews each slot on screen wants: run id → its rect and worktree. */
function wanted(): Map<string, { rect: PreviewRect; worktree: string | null }> {
  const { runs } = useRunsStore.getState();
  const result = new Map<string, { rect: PreviewRect; worktree: string | null }>();
  for (const slot of slots.values()) {
    if (slot.runId === null || !hasArea(slot.rect)) continue;
    const run = runs.find((r) => r.id === slot.runId);
    if (run && isRunLive(run) && run.url !== null) result.set(run.id, { rect: slot.rect, worktree: slot.worktree });
  }
  return result;
}

function tell(previewId: string, rect: PreviewRect | null, visible: boolean): void {
  const before = told.get(previewId);
  const bounds = rect ? JSON.stringify(rect) : (before?.bounds ?? "");
  if (rect && bounds !== before?.bounds) api.setPreviewBounds(previewId, rect).catch(warn("move"));
  if (visible !== before?.visible) api.setPreviewVisible(previewId, visible).catch(warn("show"));
  told.set(previewId, { bounds, visible });
}

function close(previewId: string): void {
  told.delete(previewId);
  usePreviewsStore.getState().closed(previewId);
  api.closePreview(previewId).catch(warn("close"));
}

async function open(runId: string, want: { rect: PreviewRect; worktree: string | null }): Promise<void> {
  opening.add(runId);
  try {
    const view = await api.openPreview({ runId, worktree: want.worktree, bounds: want.rect, visible: true });
    told.set(view.id, { bounds: JSON.stringify(want.rect), visible: true });
    usePreviewsStore.getState().opened(view);
    usePreviewsStore.getState().setOpenFailure(runId, null);
  } catch (error) {
    usePreviewsStore.getState().setOpenFailure(runId, api.isRunCommandError(error) ? error.kind : "internal");
    warn("open")(error);
  } finally {
    opening.delete(runId);
  }
  reconcile();
}

/** Brings the native previews in line with the slots and the runs. */
function reconcile(): void {
  const want = wanted();
  const { runs } = useRunsStore.getState();
  const { previews, openFailures } = usePreviewsStore.getState();
  for (const preview of Object.values(previews)) {
    const run = runs.find((r) => r.id === preview.runId);
    if (!run || !isRunLive(run)) close(preview.id);
  }
  const open_ = usePreviewsStore.getState().previews;
  for (const [runId, slot] of want) {
    const preview = previewOfRun(open_, runId);
    if (preview) tell(preview.id, slot.rect, true);
    else if (!opening.has(runId) && openFailures[runId] === undefined) void open(runId, slot);
  }
  for (const preview of Object.values(open_)) {
    if (!want.has(preview.runId)) tell(preview.id, null, false);
  }
}

/** A preview pane's slot moved, shows another run, or went off screen. */
export function setPreviewSlot(slotId: string, slot: PreviewSlot): void {
  slots.set(slotId, slot);
  reconcile();
}

/** A preview pane went (closed, or its project closed). */
export function removePreviewSlot(slotId: string): void {
  if (!slots.delete(slotId)) return;
  reconcile();
}

/** Tries to open a run's preview again after it failed. */
export function retryPreview(runId: string): void {
  usePreviewsStore.getState().setOpenFailure(runId, null);
  reconcile();
}

/** Whether any toast (or other overlay with an element) crosses a slot on screen. */
function crossesASlot(element: Element): boolean {
  const box = element.getBoundingClientRect();
  return [...slots.values()].some(({ rect }) => {
    if (!hasArea(rect)) return false;
    const x = rect.x ?? 0;
    const y = rect.y ?? 0;
    return box.left < x + (rect.width ?? 0) && box.right > x && box.top < y + (rect.height ?? 0) && box.bottom > y;
  });
}

/** Whether the app draws something over the previews now. */
function overlaysCoverPreviews(): boolean {
  if (useSessionDragStore.getState().drag !== null) return true;
  return Object.values(useOverlaysStore.getState().open).some((element) => element === null || crossesASlot(element));
}

function setSuspended(next: boolean): void {
  if (next === suspended) return;
  suspended = next;
  api.suspendPreviews(next).catch(warn("suspend"));
}

/** A pick arrived: picking ended; a mark becomes an annotation of the run, with its thumbnail. */
function onPicked(picked: PreviewPicked): void {
  const store = usePreviewsStore.getState();
  store.setPicking(picked.previewId, null);
  const preview = store.previews[picked.previewId];
  if (!preview) return;
  const annotation = annotationOfPick(picked, crypto.randomUUID());
  if (!annotation) return;
  store.addAnnotation(preview.runId, annotation);
  loadThumbnail(preview.runId, annotation.id, annotation.snapshotPath);
}

/** Reads a snapshot as a thumbnail for an annotation. */
export function loadThumbnail(runId: string, annotationId: string, path: string | null): void {
  if (path === null) return;
  api.readPreviewSnapshot(path).then(
    (url) => {
      usePreviewsStore.getState().setThumbnail(runId, annotationId, url);
    },
    warn("thumbnail"),
  );
}

/** An app shortcut pressed while a preview had the keyboard runs as if the app had it. */
function onKeyPressed(key: PreviewKeyPressed): void {
  dispatchShortcut(
    new KeyboardEvent("keydown", {
      key: key.key,
      ctrlKey: key.ctrl,
      shiftKey: key.shift,
      altKey: key.alt,
      metaKey: key.meta,
      cancelable: true,
    }),
  );
}

/**
 * Follows the runs, the overlays and the previews' events while mounted. Returns the function
 * that stops following.
 */
export function followPreviews(): () => void {
  const check = () => {
    setSuspended(overlaysCoverPreviews());
  };
  const stops = [
    useRunsStore.subscribe((state, previous) => {
      if (state.runs !== previous.runs) reconcile();
    }),
    useOverlaysStore.subscribe(check),
    useSessionDragStore.subscribe(check),
  ];
  const listening = [
    api.onPreviewNavigated((change) => {
      usePreviewsStore.getState().navigated(change);
    }),
    api.onPreviewPicked(onPicked),
    api.onPreviewKeyPressed(onKeyPressed),
  ];
  check();
  reconcile();
  return () => {
    for (const stop of stops) stop();
    for (const subscription of listening) {
      subscription.then(
        (unlisten) => {
          unlisten();
        },
        warn("listen"),
      );
    }
  };
}

/** Back to nothing known (tests). */
export function resetPreviewHost(): void {
  slots.clear();
  opening.clear();
  told.clear();
  suspended = false;
}
