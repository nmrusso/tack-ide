import { agentLabel, useAgentsStore } from "@/features/agents";
import type { RunConfiguration, RunView } from "@/features/runs/domain/types";
import { runTerminalKey } from "@/features/runs/domain/runIds";
import { useRunSendStore, type RunSendKind } from "@/features/runs/ui/stores/runSendStore";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { configurationsKey, hasFailedExit } from "@/features/runs/domain/runs";
import { sendToSession, sessionLabel, useSessionsStore } from "@/features/sessions";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";
import { terminalLines, terminalSelection } from "@/features/terminals";
import { composeRunMessage, type RunMessageSource } from "../../domain/runOutputMessage";
import { runStatusText } from "../hooks/runText";
import { joinPath, trimmedPath } from "@/shared/lib/paths";

/**
 * "Send to session" of a run (TECHNICAL.md §5, Runs and preview): the selection in its terminal, or
 * the output of its current process, typed into its session's prompt (never submitted) with what
 * the agent needs to act on it. A run whose session is closed asks which session of its project.
 */

/** `auto`: the selection when there is one, else the output; `output`: always the output. */
export type RunSendWhat = "auto" | "output";

const findRun = (runId: string) => useRunsStore.getState().runs.find((run) => run.id === runId);

/** The run's configuration as its worktree lists it now (listed first when it is not known yet). */
async function configurationOf(run: RunView): Promise<RunConfiguration | undefined> {
  const key = configurationsKey(run.projectId, run.worktree);
  const store = useRunsStore.getState;
  if (store().configurations[key]?.state !== "loaded") await store().loadConfigurations(run.projectId, run.worktree);
  return store().configurations[key]?.items.find((configuration) => configuration.key === run.configurationKey);
}

function subagentName(run: RunView): string | null {
  if (run.subagentId === null) return null;
  const agent = useAgentsStore.getState().runs[run.sessionId]?.find((a) => a.id === run.subagentId);
  return agent ? agentLabel(i18n.t, agent) : i18n.t("agents.run.unnamed", { id: run.subagentId });
}

function folderOf(run: RunView, configuration: RunConfiguration | undefined): string {
  const cwd = configuration?.cwd.replace(/^\/+|\/+$/g, "") ?? "";
  return cwd === "" ? trimmedPath(run.worktree) : joinPath(run.worktree, cwd);
}

/** The session a run's messages go to: its own while it is open. */
function runSessionOf(run: Pick<RunView, "sessionId">): { id: string; name: string } | null {
  const session = useSessionsStore.getState().sessions.find((s) => s.id === run.sessionId);
  return session ? { id: session.id, name: sessionLabel(i18n.t, session) } : null;
}

/**
 * Types an already composed message into `sessionId`'s prompt and says how it went (a refusal —
 * starting, waiting for an answer, not running — shows as a warning). Resolves to whether it was typed.
 */
export async function deliverRunMessage(
  text: string,
  sessionId: string,
  about: { runName: string; kind: RunSendKind },
): Promise<boolean> {
  const session = useSessionsStore.getState().sessions.find((s) => s.id === sessionId);
  if (!(await sendToSession(sessionId, text))) return false;
  const name = session ? sessionLabel(i18n.t, session) : sessionId;
  showToast(i18n.t(`runs.send.sent.${about.kind}`, { name: about.runName, session: name }));
  return true;
}

/**
 * Sends a run's selection or output to its session; with its session closed, opens the picker of
 * its project's sessions (none open: a toast says so). Resolves to whether it was typed now.
 */
export async function sendRunToSession(runId: string, what: RunSendWhat): Promise<boolean> {
  const run = findRun(runId);
  if (!run) return false;
  const key = runTerminalKey(run.id);
  const selection = what === "auto" ? terminalSelection(key) : "";
  const source: RunMessageSource =
    selection.trim() !== "" ? { kind: "selection", text: selection } : { kind: "output", lines: terminalLines(key, "mark") };
  const failed = source.kind === "output" && hasFailedExit(run);
  const configuration = await configurationOf(run);
  const text = composeRunMessage(i18n.t, {
    name: run.name,
    status: runStatusText(i18n.t, run),
    exitCode: failed ? run.exitCode : null,
    subagent: subagentName(run),
    command: configuration?.command ?? null,
    folder: folderOf(run, configuration),
    source,
  });
  if (text === null) {
    showToast(i18n.t("runs.send.nothing", { name: run.name }), "warning");
    return false;
  }
  const kind: RunSendKind = source.kind === "selection" ? "selection" : failed ? "error" : "output";
  const session = runSessionOf(run);
  if (session) return deliverRunMessage(text, session.id, { runName: run.name, kind });
  const candidates = useSessionsStore.getState().sessions.filter((s) => s.projectId === run.projectId);
  if (candidates.length === 0) {
    showToast(i18n.t("runs.send.noSession"), "warning");
    return false;
  }
  useRunSendStore.getState().ask({ runId: run.id, projectId: run.projectId, runName: run.name, kind, text });
  return false;
}
