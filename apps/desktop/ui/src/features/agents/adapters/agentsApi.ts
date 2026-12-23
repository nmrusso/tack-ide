import { Channel } from "@tauri-apps/api/core";
import { commands, events } from "@/bindings";
import type { AgentRun, AgentsChange, TranscriptPage } from "../domain/types";

/** The subagents of a session, in the order they started. */
export function listSessionAgents(sessionId: string): Promise<AgentRun[]> {
  return commands.listSessionAgents({ sessionId });
}

/** Clears an ended, stalled or silent subagent from its session's lists; one at work or waiting is rejected (`stillRunning`). */
export async function dismissAgent(sessionId: string, agentId: string): Promise<void> {
  await commands.dismissAgent({ sessionId, agentId });
}

/** Clears every ended subagent of a session from its lists; resolves with the ids it cleared. */
export function dismissFinishedAgents(sessionId: string): Promise<string[]> {
  return commands.dismissFinishedAgents({ sessionId });
}

/** Calls `listener` on every change of any session's subagents, in order. */
export function onAgentsChanged(listener: (change: AgentsChange) => void): Promise<() => void> {
  return events.agentsChanged.listen((event) => {
    listener(event.payload);
  });
}

/** A page of a subagent's transcript: its last lines, or from `fromLine` when given. */
export function readAgentTranscript(
  sessionId: string,
  agentId: string,
  fromLine?: number,
): Promise<TranscriptPage> {
  return commands.readAgentTranscript({ sessionId, agentId, fromLine: fromLine ?? null });
}

/**
 * Streams a subagent's transcript from `fromLine` on: each new page arrives in `onPage`. Watching
 * the same subagent again replaces the previous watch; `unwatchAgentTranscript` stops it.
 */
export async function watchAgentTranscript(
  sessionId: string,
  agentId: string,
  fromLine: number,
  onPage: (page: TranscriptPage) => void,
): Promise<void> {
  const channel = new Channel<TranscriptPage>((page) => {
    onPage(page);
  });
  await commands.watchAgentTranscript({ sessionId, agentId, fromLine }, channel);
}

/** Stops streaming a subagent's transcript; one not watched is ignored. */
export async function unwatchAgentTranscript(sessionId: string, agentId: string): Promise<void> {
  await commands.unwatchAgentTranscript({ sessionId, agentId });
}
