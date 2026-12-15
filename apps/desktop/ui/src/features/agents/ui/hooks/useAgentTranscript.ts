import { useEffect, useState } from "react";
import * as api from "@/features/agents/adapters/agentsApi";
import { appendToTimeline, EMPTY_TIMELINE, type Timeline } from "@/features/agents/domain/transcriptTimeline";
import type { TranscriptPage } from "@/features/agents/domain/types";

export type TranscriptStatus = "loading" | "live" | "failed" | "unavailable";

export interface TranscriptState {
  status: TranscriptStatus;
  /** What was read so far, as a timeline (built as lines arrive, never again from the start). */
  timeline: Timeline;
}

const LOADING: TranscriptState = { status: "loading", timeline: EMPTY_TIMELINE };

/**
 * A subagent's transcript, live: its last page, then every line written after it (the watch starts
 * where the page ends). Unmounting, or a new subagent, stops the watch. `available`: whether the
 * backend knows the transcript (`run.hasTranscript`); until then nothing is read.
 */
export function useAgentTranscript(sessionId: string, agentId: string, available: boolean): TranscriptState {
  const [state, setState] = useState<TranscriptState>(LOADING);

  useEffect(() => {
    if (!available) return;
    // Shared with the async steps and the cleanup.
    const view: { closed: boolean; watch: Promise<void> | null } = { closed: false, watch: null };
    // A call, so the check is not narrowed away across awaits.
    const isOpen = () => !view.closed;
    let nextLine = 0;

    const append = (page: TranscriptPage) => {
      if (!isOpen()) return;
      // The watch may replay lines the view has: keep only the ones after them.
      const fresh = page.entries.filter((entry) => entry.line >= nextLine);
      nextLine = Math.max(nextLine, page.nextLine);
      if (fresh.length > 0) setState((s) => ({ ...s, timeline: appendToTimeline(s.timeline, fresh) }));
    };

    const start = async () => {
      let page: TranscriptPage;
      try {
        page = await api.readAgentTranscript(sessionId, agentId);
      } catch (error) {
        console.warn("cannot read the subagent's transcript", error);
        if (isOpen()) setState({ status: "failed", timeline: EMPTY_TIMELINE });
        return;
      }
      if (!isOpen()) return;
      nextLine = page.nextLine;
      setState({ status: "live", timeline: appendToTimeline(EMPTY_TIMELINE, page.entries) });
      const started = api.watchAgentTranscript(sessionId, agentId, page.nextLine, append);
      view.watch = started;
      try {
        await started;
      } catch (error) {
        console.warn("cannot watch the subagent's transcript", error);
        if (isOpen()) setState((s) => ({ ...s, status: "failed" }));
      }
    };
    void start();

    return () => {
      view.closed = true;
      // Stop after the watch is in place, so a late watch never outlives the view.
      if (view.watch) {
        void view.watch
          .catch(() => undefined)
          .then(() => api.unwatchAgentTranscript(sessionId, agentId))
          .catch((error: unknown) => {
            console.warn("cannot stop watching the subagent's transcript", error);
          });
      }
    };
  }, [sessionId, agentId, available]);

  return available ? state : { status: "unavailable", timeline: EMPTY_TIMELINE };
}
