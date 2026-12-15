import { commands, events, type RunCommandError } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import { byteOutputChannel, type ByteOutputListener } from "@/shared/adapters/outputChannel";
import type {
  AnnotationsSent,
  PickMode,
  PreviewAnnotationInput,
  PreviewKeyPressed,
  PreviewNavigated,
  PreviewNavigation,
  PreviewPicked,
  PreviewRect,
  PreviewView,
  RunConfiguration,
  RunConfigurationInput,
  RunView,
  SnapshotArea,
  StartRunRequest,
} from "../domain/types";

/** Raw terminal output of a run, as bytes, each chunk to be taken (the process waits otherwise). */
export type RunOutputListener = ByteOutputListener;

/** Whether a rejection is the backend's `RunCommandError` (`{ kind, message }`). */
export const isRunCommandError = isCommandError<RunCommandError["kind"]>({
  invalidInput: true,
  invalidConfiguration: true,
  configurationNotFound: true,
  detectedConfiguration: true,
  runNotFound: true,
  alreadyRunning: true,
  notRunning: true,
  restarting: true,
  stillRunning: true,
  noFreePort: true,
  terminal: true,
  urlRefused: true,
  previewNotFound: true,
  preview: true,
  invalidPick: true,
  notASnapshot: true,
  nothingToSend: true,
  noteTooLong: true,
  sessionNotFound: true,
  sessionUnavailable: true,
  sendFailed: true,
  files: true,
  storageReadOnly: true,
  storage: true,
  internal: true,
});

// --- Run configurations ---

/** A project's run configurations as `worktree` has them (detected there, then the saved ones). */
export function listRunConfigurations(projectId: string, worktree: string | null): Promise<RunConfiguration[]> {
  return commands.listRunConfigurations({ projectId, worktree });
}

/** Saves a configuration (new, or a change of a detected or saved one). */
export function saveRunConfiguration(input: RunConfigurationInput): Promise<RunConfiguration> {
  return commands.saveRunConfiguration(input);
}

/** Deletes a saved configuration (a detected one it changed is back). */
export async function deleteRunConfiguration(projectId: string, key: string): Promise<void> {
  await commands.deleteRunConfiguration({ projectId, key });
}

// --- Runs ---

/** Every run of all projects, oldest first (live ones and ended ones not forgotten). */
export function listRuns(): Promise<RunView[]> {
  return commands.listRuns({});
}

/** Starts a configuration in a worktree for a session (and subagent); a start that failed comes back `failed`. */
export function startRun(request: StartRunRequest): Promise<RunView> {
  return commands.startRun(request);
}

/** Stops a run (its whole process group). */
export function stopRun(runId: string): Promise<RunView> {
  return commands.stopRun({ runId });
}

/** Runs it again in a new terminal of `cols`×`rows` (same id, same port when free). */
export function restartRun(runId: string, cols: number, rows: number): Promise<RunView> {
  return commands.restartRun({ runId, cols, rows });
}

/** Stops every live run (of one project when given); how many. */
export function stopAllRuns(projectId: string | null = null): Promise<number> {
  return commands.stopAllRuns({ projectId });
}

/** Drops an ended run from the list. */
export async function forgetRun(runId: string): Promise<void> {
  await commands.forgetRun({ runId });
}

/**
 * Streams a run's terminal output to `onOutput`: its recent output first, then live. Only the last
 * attachment gets it.
 */
export async function attachRunOutput(runId: string, onOutput: RunOutputListener): Promise<void> {
  await commands.attachRunOutput({ runId }, byteOutputChannel(onOutput));
}

/** Every run, on every change. Resolves to the unsubscribe function. */
export function onRunsChanged(listener: (runs: RunView[]) => void): Promise<() => void> {
  return events.runsChanged.listen((event) => {
    listener(event.payload.runs);
  });
}

// --- Previews ---

export interface OpenPreviewRequest {
  runId: string;
  worktree: string | null;
  bounds: PreviewRect;
  visible: boolean;
}

/** Opens (or gets back) the preview of a run's page at `bounds`. */
export function openPreview(request: OpenPreviewRequest): Promise<PreviewView> {
  return commands.openPreview({ ...request, url: null });
}

export async function closePreview(previewId: string): Promise<void> {
  await commands.closePreview({ previewId });
}

export async function setPreviewBounds(previewId: string, bounds: PreviewRect): Promise<void> {
  await commands.setPreviewBounds({ previewId, bounds });
}

export async function setPreviewVisible(previewId: string, visible: boolean): Promise<void> {
  await commands.setPreviewVisible({ previewId, visible });
}

/** Hides every preview while an overlay of the app is over them; shows the visible ones again after. */
export async function suspendPreviews(suspended: boolean): Promise<void> {
  await commands.suspendPreviews({ suspended });
}

export async function navigatePreview(previewId: string, navigation: PreviewNavigation): Promise<void> {
  await commands.navigatePreview({ previewId, navigation });
}

export async function startPreviewPicking(previewId: string, mode: PickMode): Promise<void> {
  await commands.startPreviewPicking({ previewId, mode });
}

export async function stopPreviewPicking(previewId: string): Promise<void> {
  await commands.stopPreviewPicking({ previewId });
}

/** Saves a PNG of a preview; resolves to its path. */
export async function capturePreview(previewId: string, area: SnapshotArea): Promise<string> {
  return (await commands.capturePreview({ previewId, area })).path;
}

/** A snapshot the app saved, as a `data:image/png;base64,…` URL. */
export function readPreviewSnapshot(path: string): Promise<string> {
  return commands.readPreviewSnapshot({ path });
}

export interface SendAnnotationsRequest {
  sessionId: string;
  subagentId: string | null;
  worktree: string | null;
  annotations: PreviewAnnotationInput[];
  note: string | null;
}

/** Types annotations into the session's prompt (not submitted); a subagent's go to its parent. */
export function sendPreviewAnnotations(request: SendAnnotationsRequest): Promise<AnnotationsSent> {
  return commands.sendPreviewAnnotations(request);
}

export function onPreviewNavigated(listener: (change: PreviewNavigated) => void): Promise<() => void> {
  return events.previewNavigated.listen((event) => {
    listener(event.payload);
  });
}

export function onPreviewPicked(listener: (picked: PreviewPicked) => void): Promise<() => void> {
  return events.previewPicked.listen((event) => {
    listener(event.payload);
  });
}

/** App shortcuts pressed while a preview had the keyboard. */
export function onPreviewKeyPressed(listener: (key: PreviewKeyPressed) => void): Promise<() => void> {
  return events.previewKeyPressed.listen((event) => {
    listener(event.payload);
  });
}
