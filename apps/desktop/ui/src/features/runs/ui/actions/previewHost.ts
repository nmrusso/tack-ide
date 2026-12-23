import * as api from "@/features/runs/adapters/runsApi";
import { interfaceScale, useInterfaceSizeStore } from "@/features/layout";
import { windowRect, type Rect } from "@/features/runs/domain/previewLayout";
import type { PreviewKeyPressed, PreviewPicked } from "@/features/runs/domain/types";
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
 * suspended. Slots are measured in the page's CSS pixels; the native views are placed in the window's,
 * so their bounds are the rects times the interface size. Calls go out only for changes, one at a time
 * for each preview: the backend runs calls side by side, and an older one must not be the last to act.
 */

export interface PreviewSlot {
  runId: string | null;
  worktree: string | null;
  /** CSS pixels, not rounded; `null` while the slot is not on screen. */
  rect: Rect | null;
}

const slots = new Map<string, PreviewSlot>();
/** Runs whose preview is being opened. */
const opening = new Set<string>();
/** Where an open preview is and whether it shows. */
interface Placement {
  rect: Rect;
  visible: boolean;
}
/** Each open preview's placement: the one it should have, the one it was last told, and whether a call is under way. */
const placements = new Map<string, { wanted: Placement; told: Placement; telling: boolean }>();
let suspended = false;

function warn(action: string): (error: unknown) => void {
  return (error) => {
    console.warn(`preview ${action} failed`, error);
  };
}

const hasArea = (rect: Rect | null): rect is Rect => rect !== null && rect.width >= 1 && rect.height >= 1;

/** The previews each slot on screen wants: run id → its rect in the window's pixels, and its worktree. */
function wanted(): Map<string, { rect: Rect; worktree: string | null }> {
  const scale = interfaceScale(useInterfaceSizeStore.getState());
  const { runs } = useRunsStore.getState();
  const result = new Map<string, { rect: Rect; worktree: string | null }>();
  for (const slot of slots.values()) {
    if (slot.runId === null || !hasArea(slot.rect)) continue;
    const run = runs.find((r) => r.id === slot.runId);
    if (run && isRunLive(run) && run.url !== null) {
      result.set(run.id, { rect: windowRect(slot.rect, scale), worktree: slot.worktree });
    }
  }
  return result;
}

const sameRect = (a: Rect, b: Rect) => a.x === b.x && a.y === b.y && a.width === b.width && a.height === b.height;

/** Tells a preview its placement until it is the wanted one, which may change meanwhile. */
async function tellPlacement(previewId: string): Promise<void> {
  const placement = placements.get(previewId);
  if (!placement || placement.telling) return;
  placement.telling = true;
  while (placements.get(previewId) === placement) {
    const { wanted: next, told } = placement;
    if (!sameRect(next.rect, told.rect)) {
      placement.told = { ...told, rect: next.rect };
      await api.setPreviewBounds(previewId, next.rect).catch(warn("move"));
    } else if (next.visible !== told.visible) {
      placement.told = { ...told, visible: next.visible };
      await api.setPreviewVisible(previewId, next.visible).catch(warn("show"));
    } else break;
  }
  placement.telling = false;
}

/** Moves a preview to `rect` (`null`: where it is) and shows or hides it. */
function place(previewId: string, rect: Rect | null, visible: boolean): void {
  const placement = placements.get(previewId);
  if (!placement) return;
  placement.wanted = { rect: rect ?? placement.wanted.rect, visible };
  void tellPlacement(previewId);
}

function close(previewId: string): void {
  placements.delete(previewId);
  usePreviewsStore.getState().closed(previewId);
  api.closePreview(previewId).catch(warn("close"));
}

async function open(runId: string, want: { rect: Rect; worktree: string | null }): Promise<void> {
  opening.add(runId);
  try {
    const view = await api.openPreview({ runId, worktree: want.worktree, bounds: want.rect, visible: true });
    const placement: Placement = { rect: want.rect, visible: true };
    placements.set(view.id, { wanted: placement, told: placement, telling: false });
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
    if (preview) place(preview.id, slot.rect, true);
    else if (!opening.has(runId) && openFailures[runId] === undefined) void open(runId, slot);
  }
  for (const preview of Object.values(open_)) {
    if (!want.has(preview.runId)) place(preview.id, null, false);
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
    const { x, y, width, height } = rect;
    return box.left < x + width && box.right > x && box.top < y + height && box.bottom > y;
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
 * Follows the runs, the interface size, the overlays and the previews' events while mounted. Returns the function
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
    useInterfaceSizeStore.subscribe((state, previous) => {
      if (state.shown !== previous.shown) reconcile();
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
  placements.clear();
  suspended = false;
}
