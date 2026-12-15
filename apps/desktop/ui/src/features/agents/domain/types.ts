import type {
  AgentRunView_Serialize,
  AgentsChangedEvent_Serialize,
  TranscriptEntryView_Serialize,
  TranscriptPageView_Serialize,
} from "@/bindings";

/** A subagent, as the backend sends it. Times are ms since the epoch. */
export type AgentRun = AgentRunView_Serialize;
/** One `agents-changed` event: `run` is the subagent after the change (`dismissed`: no longer listed). */
export type AgentsChange = AgentsChangedEvent_Serialize;
/** A page of a subagent's transcript: its entries, and the line the next page starts at. */
export type TranscriptPage = TranscriptPageView_Serialize;
/** One step a transcript line holds (a prompt, a message, a tool call or result, a line not understood). */
export type TranscriptEntry = TranscriptEntryView_Serialize;
