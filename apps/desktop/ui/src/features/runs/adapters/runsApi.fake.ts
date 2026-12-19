import { vi } from "vitest";
import { fakeEvent } from "@/shared/testing/fakeEvent";
import type { PickMode, PreviewKeyPressed, PreviewNavigated, PreviewPicked, PreviewRect, RunView } from "../domain/types";
import type * as RunsApi from "./runsApi";


/**
 * The native preview host as the UI sees it, in memory: what each preview shows, where, and whether
 * it is on screen (visible and not suspended). Tests assert on it instead of on a real webview.
 */
export interface FakePreviewHost {
  previews: Map<string, { runId: string; bounds: PreviewRect; visible: boolean; picking: PickMode | null }>;
  suspended: boolean;
  /** Whether it takes snapshots (macOS's does not yet): what `openPreview` reports. */
  capturing: boolean;
  /** Whether a preview is drawn now (over the app). */
  shows: (previewId: string) => boolean;
  /** The id of the preview of a run, if one is open. */
  previewOf: (runId: string) => string | undefined;
}

/** Fires backend events into the UI (what the backend would emit). */
export interface FakeRunsEvents {
  runsChanged: (runs: RunView[]) => void;
  previewNavigated: (change: PreviewNavigated) => void;
  previewPicked: (picked: PreviewPicked) => void;
  previewKeyPressed: (key: PreviewKeyPressed) => void;
}

let host: FakePreviewHost = newHost();
const events = {
  runsChanged: fakeEvent<RunView[]>(),
  previewNavigated: fakeEvent<PreviewNavigated>(),
  previewPicked: fakeEvent<PreviewPicked>(),
  previewKeyPressed: fakeEvent<PreviewKeyPressed>(),
};

function newHost(): FakePreviewHost {
  const state: FakePreviewHost = {
    previews: new Map(),
    suspended: false,
    capturing: true,
    shows: (id) => {
      const preview = state.previews.get(id);
      return preview !== undefined && preview.visible && !state.suspended;
    },
    previewOf: (runId) => [...state.previews].find(([, preview]) => preview.runId === runId)?.[0],
  };
  return state;
}

/** The fake preview host of the current test. */
export function fakePreviewHost(): FakePreviewHost {
  return host;
}

/** The backend's events, for a test to fire. */
export const fakeRunsEvents: FakeRunsEvents = {
  runsChanged: events.runsChanged.emit,
  previewNavigated: events.previewNavigated.emit,
  previewPicked: events.previewPicked.emit,
  previewKeyPressed: events.previewKeyPressed.emit,
};

/** A fresh host and no listeners (call in `beforeEach`). */
export function resetFakeRuns(): void {
  host = newHost();
  for (const event of Object.values(events)) event.reset();
}

let nextPreview = 0;

/**
 * The mock factory for `vi.mock("@/features/runs/adapters/runsApi", …)`: the real guard, calls that answer
 * "nothing runs" and a fake preview host (`fakePreviewHost()`), events fired by `fakeRunsEvents`.
 */
export async function mockRunsApi(importOriginal: <T>() => Promise<T>): Promise<typeof RunsApi> {
  const actual = await importOriginal<typeof RunsApi>();
  return {
    isRunCommandError: actual.isRunCommandError,
    listRunConfigurations: vi.fn(() => Promise.resolve([])),
    saveRunConfiguration: vi.fn(),
    deleteRunConfiguration: vi.fn(() => Promise.resolve()),
    listRuns: vi.fn(() => Promise.resolve([])),
    startRun: vi.fn(),
    stopRun: vi.fn(),
    restartRun: vi.fn(),
    stopAllRuns: vi.fn(() => Promise.resolve(0)),
    forgetRun: vi.fn(() => Promise.resolve()),
    attachRunOutput: vi.fn(() => Promise.resolve()),
    onRunsChanged: vi.fn(events.runsChanged.listen),
    openPreview: vi.fn((request: RunsApi.OpenPreviewRequest) => {
      const existing = host.previewOf(request.runId);
      const id = existing ?? `pv-${String((nextPreview += 1))}`;
      host.previews.set(id, { runId: request.runId, bounds: request.bounds, visible: request.visible, picking: null });
      return Promise.resolve({
        id,
        worktree: request.worktree,
        runId: request.runId,
        url: "http://localhost:5173/",
        bounds: request.bounds,
        visible: request.visible && !host.suspended,
        picking: null,
        canCapture: host.capturing,
      });
    }),
    closePreview: vi.fn((id: string) => {
      host.previews.delete(id);
      return Promise.resolve();
    }),
    setPreviewBounds: vi.fn((id: string, bounds: PreviewRect) => {
      const preview = host.previews.get(id);
      if (preview) preview.bounds = bounds;
      return Promise.resolve();
    }),
    setPreviewVisible: vi.fn((id: string, visible: boolean) => {
      const preview = host.previews.get(id);
      if (preview) preview.visible = visible;
      return Promise.resolve();
    }),
    suspendPreviews: vi.fn((suspended: boolean) => {
      host.suspended = suspended;
      return Promise.resolve();
    }),
    navigatePreview: vi.fn(() => Promise.resolve()),
    startPreviewPicking: vi.fn((id: string, mode: PickMode) => {
      const preview = host.previews.get(id);
      if (preview) preview.picking = mode;
      return Promise.resolve();
    }),
    stopPreviewPicking: vi.fn((id: string) => {
      const preview = host.previews.get(id);
      if (preview) preview.picking = null;
      return Promise.resolve();
    }),
    capturePreview: vi.fn(() => Promise.resolve("/data/preview/snapshots/view.png")),
    readPreviewSnapshot: vi.fn(() => Promise.resolve("data:image/png;base64,AAAA")),
    sendPreviewAnnotations: vi.fn(() => Promise.resolve({ delivery: "delivered" as const, message: "" })),
    onPreviewNavigated: vi.fn(events.previewNavigated.listen),
    onPreviewPicked: vi.fn(events.previewPicked.listen),
    onPreviewKeyPressed: vi.fn(events.previewKeyPressed.listen),
  };
}
