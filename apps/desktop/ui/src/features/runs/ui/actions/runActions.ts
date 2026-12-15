import { showSession, showSubagent, useAgentsStore } from "@/features/agents";
import { useProjectsStore } from "@/features/projects";
import * as api from "@/features/runs/adapters/runsApi";
import type { RunView } from "@/features/runs/domain/types";
import type { RunContext } from "@/features/runs/ui/stores/runContext";
import { runTerminalKey } from "@/features/runs/domain/runIds";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { chosenConfiguration, configurationsKey, isRunLive, previewedRun, runOf } from "@/features/runs/domain/runs";
import { closeRunPane, showPreviewPane, showRunPane } from "@/features/runs/ui/actions/runPanels";
import { focusActiveSession, useSessionsStore } from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";
import {
  disposeTerminal,
  markTerminalStart,
  printTerminalNotice,
  restartTerminal,
  setTerminalInput,
  terminalGrid,
} from "@/features/terminals";

/**
 * Run use cases on the UI side: each talks to the backend, then keeps the runs store, the terminal
 * pool (one xterm per run, key `run:<id>`) and the pane grid in step. `runs-changed` replaces the
 * list; `followRunTerminals` attaches every run's output to its xterm.
 */

const store = () => useRunsStore.getState();
const findRun = (runId: string) => store().runs.find((run) => run.id === runId);

/** Why a run action failed, in the user's language. */
export function runErrorText(error: unknown): string {
  if (!api.isRunCommandError(error)) {
    console.warn("run action failed", error);
    return i18n.t("runs.errors.unexpected");
  }
  return i18n.t(`runs.errors.${error.kind}`, { detail: error.message });
}

function failed(error: unknown): void {
  showToast(runErrorText(error), "warning");
}

/** The terminal each run's output is attached to now (run id → terminal id). */
const attached = new Map<string, string>();

function attach(run: RunView, terminalId: string): void {
  const key = runTerminalKey(run.id);
  const restarted = attached.has(run.id);
  attached.set(run.id, terminalId);
  // Output of an older terminal of the run is ignored from now on; the scrollback stays.
  const sink = restartTerminal(key);
  if (restarted) printTerminalNotice(key, i18n.t("runs.pane.restarted"));
  // What "Send to session" sends as the output: this process's own, from here on.
  markTerminalStart(key);
  api.attachRunOutput(run.id, sink.write).catch((error: unknown) => {
    console.warn("cannot attach a run's output", error);
  });
  sink.connect(terminalId);
}

/** Keeps each run's xterm attached to its current terminal, its input open while it is live. */
function syncTerminals(runs: readonly RunView[]): void {
  const listed = new Set<string>();
  for (const run of runs) {
    listed.add(run.id);
    if (run.terminalId !== null && attached.get(run.id) !== run.terminalId) attach(run, run.terminalId);
    if (attached.has(run.id)) setTerminalInput(runTerminalKey(run.id), isRunLive(run) ? "send" : "drop");
  }
  for (const runId of [...attached.keys()]) {
    if (listed.has(runId)) continue;
    attached.delete(runId);
    disposeTerminal(runTerminalKey(runId));
    closeRunPane(runId);
  }
}

/** Follows the runs store while mounted: terminals attached, forgotten runs' panes closed. */
export function followRunTerminals(): () => void {
  syncTerminals(store().runs);
  return useRunsStore.subscribe((state, previous) => {
    if (state.runs !== previous.runs) syncTerminals(state.runs);
  });
}

/** Shows a run's pane in its project's grid; `focus`: its terminal takes the keyboard. */
function showRun(run: RunView, options: { focus: boolean }): void {
  showRunPane(run.projectId, run.id, options);
  if (options.focus) store().requestFocus(run.id);
}

/** Lists a context's configurations unless they are known or loading. */
export function ensureConfigurations(projectId: string, worktree: string | null): void {
  if (store().configurations[configurationsKey(projectId, worktree)] !== undefined) return;
  void store().loadConfigurations(projectId, worktree);
}

/**
 * Starts configuration `key` in the context's worktree (for its session, or its subagent): its run
 * pane opens below the session, which keeps the keyboard. A configuration already running there is
 * shown instead; one that ended there starts again.
 */
export async function startRunIn(context: RunContext, key: string): Promise<RunView | null> {
  store().choose(context.projectId, key);
  const existing = runOf(store().runs, context.projectId, key, context.worktree);
  if (existing && isRunLive(existing)) {
    showRun(existing, { focus: false });
    return existing;
  }
  if (existing) return restartRunById(existing.id);
  const { cols, rows } = terminalGrid();
  try {
    const run = await api.startRun({
      projectId: context.projectId,
      configurationKey: key,
      worktree: context.worktree,
      sessionId: context.sessionId,
      subagentId: context.subagent?.id ?? null,
      cols,
      rows,
    });
    store().upsert(run);
    store().follow(run.worktree, run.id);
    showRun(run, { focus: false });
    if (run.status === "failed") showToast(i18n.t("runs.errors.startFailed", { name: run.name, detail: run.failure ?? "" }), "warning");
    return run;
  } catch (error) {
    failed(error);
    return null;
  }
}

/** Starts the context's chosen configuration (the first one when none was chosen). */
export async function startChosenIn(context: RunContext): Promise<RunView | null> {
  const key = configurationsKey(context.projectId, context.worktree);
  if (store().configurations[key]?.state !== "loaded") await store().loadConfigurations(context.projectId, context.worktree);
  const configurations = store().configurations[key]?.items ?? [];
  const configuration = chosenConfiguration(configurations, store().chosen[context.projectId]);
  if (!configuration) {
    showToast(i18n.t("runs.control.noneToRun"), "warning");
    openRunSettings(context.projectId);
    return null;
  }
  return startRunIn(context, configuration.key);
}

export async function stopRunById(runId: string): Promise<void> {
  try {
    store().upsert(await api.stopRun(runId));
  } catch (error) {
    failed(error);
  }
}

export async function restartRunById(runId: string): Promise<RunView | null> {
  const { cols, rows } = terminalGrid(runTerminalKey(runId));
  try {
    const run = await api.restartRun(runId, cols, rows);
    store().upsert(run);
    showRun(run, { focus: false });
    return run;
  } catch (error) {
    failed(error);
    return null;
  }
}

/** Stops the context's run: its chosen configuration's when live, else the newest live one there. */
export async function stopRunIn(context: RunContext): Promise<void> {
  const { runs, chosen } = store();
  const here = runs.filter((run) => run.worktree === context.worktree && run.projectId === context.projectId && isRunLive(run));
  const run = here.find((r) => r.configurationKey === chosen[context.projectId]) ?? here.at(-1);
  if (run) await stopRunById(run.id);
}

export async function stopAllRuns(): Promise<void> {
  try {
    await api.stopAllRuns(null);
  } catch (error) {
    failed(error);
  }
}

/** Drops an ended run (its pane and terminal go with it once the list no longer has it). */
export async function forgetRunById(runId: string): Promise<void> {
  try {
    await api.forgetRun(runId);
    useRunsStore.setState((state) => ({ runs: state.runs.filter((run) => run.id !== runId) }));
  } catch (error) {
    failed(error);
  }
}

/**
 * Makes a run's owner the context (its session active, its subagent selected), so the preview and
 * the panels follow it.
 */
function showOwner(run: RunView): void {
  const selected = useAgentsStore.getState().selected;
  const active = useSessionsStore.getState().activeId;
  if (run.subagentId !== null) {
    if (active !== run.sessionId || selected?.agentId !== run.subagentId) showSubagent(run.sessionId, run.subagentId);
  } else if (active !== run.sessionId || selected?.sessionId === run.sessionId) {
    showSession(run.sessionId);
  }
}

/**
 * Goes to a run (a row of the Running section): its owner becomes the context, its pane shows and
 * its terminal takes the keyboard; its preview shows when it has a page.
 */
export function goToRun(runId: string): void {
  const run = findRun(runId);
  if (!run) return;
  showOwner(run);
  store().follow(run.worktree, run.id);
  if (run.url !== null) showPreviewPane(run.projectId, { focus: false });
  showRunPane(run.projectId, run.id, { focus: true });
  // After the session's own activation has focused its terminal.
  setTimeout(() => {
    store().requestFocus(run.id);
  }, 0);
}

/** "Open preview" of a run: its owner becomes the context and the preview pane shows its page. */
export function openRunPreview(runId: string): void {
  const run = findRun(runId);
  if (!run) return;
  showOwner(run);
  store().follow(run.worktree, run.id);
  showPreviewPane(run.projectId, { focus: false });
}

/** Shows the preview pane of the context's project (the run it follows, or the offer to start one). */
export function openContextPreview(context: RunContext | null): void {
  const projectId = context?.projectId ?? useProjectsStore.getState().activeProjectId;
  if (!projectId) return;
  if (context) {
    const run = previewedRun(store().runs, context.worktree, store().followed[context.worktree]);
    if (run) store().follow(context.worktree, run.id);
  }
  showPreviewPane(projectId, { focus: false });
}

/** Back to the terminal after a Run menu (click = type), unless Project settings took the keyboard. */
export function focusAfterRunMenu(event: Event): void {
  event.preventDefault();
  if (useProjectsStore.getState().settingsProjectId === null) focusActiveSession();
}

/** Project settings → Run. */
export function openRunSettings(projectId: string): void {
  useProjectsStore.getState().setSettingsOpen(projectId, "run");
}

/** Forgets every attachment (tests). */
export function resetRunTerminals(): void {
  attached.clear();
}
