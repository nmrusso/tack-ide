import type { WorkflowLocation } from "./types";

/* A session's plan progress (TECHNICAL.md §5): where it is read. */

/** The key of a location: sessions working at the same one share its read. */
export function locationKey({ root, branch, sessionName }: WorkflowLocation): string {
  return [root, branch ?? "", sessionName ?? ""].join("\n");
}
