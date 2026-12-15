import type { WorkflowPreviewView_Serialize, WorkflowProfileDraft_Serialize } from "@/bindings";
import { PREVIEW_DELAY_MS, useDebouncedRequest } from "@/shared/hooks/useDebouncedRequest";
import * as api from "@/features/workflows/adapters/workflowsApi";
import { toWorkflowError } from "@/features/workflows/adapters/workflowError";
import type { WorkflowError } from "@/features/workflows/domain/types";

export interface ProfilePreview {
  status: "idle" | "loading" | "ready" | "error";
  preview: WorkflowPreviewView_Serialize | null;
  error: WorkflowError | null;
}

/**
 * What `profile` (being edited, unsaved) would show at `place`, read again a moment after it stops
 * changing. The last preview stays while the next one is read. `profile: null`: nothing to preview.
 */
export function useProfilePreview(
  projectId: string,
  profile: WorkflowProfileDraft_Serialize | null,
  place: api.PreviewPlace,
): ProfilePreview {
  const { root, branch } = place;
  // As text, only to tell a change: a new object with the same content is not one. The request
  // itself reads the latest arguments.
  const key = profile === null ? null : JSON.stringify([projectId, profile, root, branch]);
  const request = useDebouncedRequest(
    key,
    () => (profile === null ? Promise.resolve(null) : api.preview(projectId, profile, { root, branch })),
    PREVIEW_DELAY_MS,
  );

  if (request.status === "error") {
    return { status: "error", preview: null, error: toWorkflowError(request.error, "previewing") };
  }
  return { status: request.status, preview: request.data, error: null };
}
