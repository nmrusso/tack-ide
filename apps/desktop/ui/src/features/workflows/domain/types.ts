import type { WorkflowErrorKind } from "@/bindings";
import type { UiError } from "@/shared/adapters/commandError";

/**
 * Where the artifacts are read: a working tree and, optionally, the branch and session name the
 * profile's path variables resolve with. `branch: null` = the one checked out at `root`. `feature`:
 * the feature folder picked in the Artifacts header (absent: the profile's rule decides). `ticket`:
 * for `resolveWorkflow`, the ticket picked in the header; for the reads after it, the ticket it
 * answered (so they need not detect it again); absent: detected from the branch.
 */
export interface WorkflowLocation {
  root: string;
  branch: string | null;
  sessionName: string | null;
  feature?: string;
  ticket?: string;
}

/**
 * A backend failure as the UI keeps it: its kind (or `unexpected` when IPC broke, `timeout` when the
 * backend did not answer in time) and message.
 */
export type WorkflowError = UiError<WorkflowErrorKind | "timeout">;
