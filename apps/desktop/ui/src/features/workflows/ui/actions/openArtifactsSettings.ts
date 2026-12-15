import { useProjectsStore } from "@/features/projects";

/** Opens Project settings → Artifacts for `projectId` (the panel's "Set up…" and "Change"). */
export function openArtifactsSettings(projectId: string): void {
  useProjectsStore.getState().setSettingsOpen(projectId, "artifacts");
}
