import { toUiError } from "@/shared/adapters/commandError";
import type { WorkflowError } from "../domain/types";
import { isWorkflowCommandError } from "./workflowsApi";

/** The backend's `{ kind, message }`, or `unexpected` (logged) for anything else. */
export function toWorkflowError(error: unknown, what: string): WorkflowError {
  return toUiError(isWorkflowCommandError, error, `workflows: ${what}`);
}
