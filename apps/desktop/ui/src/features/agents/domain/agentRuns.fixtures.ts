import type { AgentRun, TranscriptEntry, TranscriptPage } from "./types";

/** A running subagent of session `s-1` started at t=0, with no tool; override what the test needs. */
export function agentRun(overrides: Partial<AgentRun> & { id: string }): AgentRun {
  return {
    sessionId: "s-1",
    parentId: null,
    agentType: "general-purpose",
    description: null,
    startedAt: 0,
    finishedAt: null,
    currentTool: null,
    toolCount: 0,
    lastActivityAt: 0,
    lastMessage: null,
    hasTranscript: true,
    status: { state: "running" },
    ...overrides,
  };
}

/** A transcript page holding `entries`, from the first entry's line to right after the last one. */
export function transcriptPage(entries: TranscriptEntry[]): TranscriptPage {
  const first = entries[0]?.line ?? 0;
  const last = entries.at(-1)?.line ?? first - 1;
  return { fromLine: first, nextLine: last + 1, entries };
}
