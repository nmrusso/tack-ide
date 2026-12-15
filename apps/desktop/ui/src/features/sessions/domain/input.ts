import type { ProviderKindView, SessionStatusView } from "@/bindings";
import type { TerminalInput } from "@/features/terminals";

/** What decides whether a session can take typed text. */
export interface InputTarget {
  provider: ProviderKindView;
  status: SessionStatusView;
  terminalId?: string | null;
}

/**
 * Why a session's CLI cannot take text now, as the backend refuses it (`inputRefused`): it is
 * starting, it does not run, or its agent waits for an answer to its own prompt (the text would
 * answer it). `null` when it can.
 */
export type InputBlocker = "starting" | "notRunning" | "awaitingAnswer";

export function inputBlocker(target: InputTarget): InputBlocker | null {
  switch (target.status.state) {
    case "starting":
      return "starting";
    case "exited":
    case "failed":
    case "interrupted":
      return "notRunning";
    case "waiting":
      return "awaitingAnswer";
    case "running":
    case "working":
    case "idle":
      return target.terminalId ? null : "notRunning";
  }
}

/** Whether the session's CLI runs (whatever its agent is doing): what is typed goes to it. */
function cliRuns(status: SessionStatusView): boolean {
  return status.state === "running" || status.state === "working" || status.state === "waiting" || status.state === "idle";
}

/** What the session's terminal does with typed keys: sent while its CLI runs, held while it starts. */
export function terminalInputFor(status: SessionStatusView): TerminalInput {
  if (cliRuns(status)) return "send";
  return status.state === "starting" ? "buffer" : "drop";
}
