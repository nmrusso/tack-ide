import * as api from "@/features/runs/adapters/runsApi";
import { inputOfForm, type RunConfigurationForm } from "../../domain/runConfigurationForm";
import type { RunConfiguration } from "../../domain/types";
import { useRunsStore } from "../stores/runsStore";

/*
 * Project settings → Run's use cases (TECHNICAL.md §3.5 Runs): save or delete a run configuration,
 * then read again every list of that project's configurations the app knows, so a change shows
 * wherever the project's configurations are listed. A failure rejects with the backend's error (the
 * page keeps it untranslated and words it).
 */

/** Every list of the project's configurations the app knows, read again. */
function refreshProject(projectId: string): void {
  const store = useRunsStore.getState();
  for (const key of Object.keys(store.configurations)) {
    if (!key.startsWith(`${projectId}\n`)) continue;
    const worktree = key.slice(projectId.length + 1);
    void store.loadConfigurations(projectId, worktree === "" ? null : worktree);
  }
}

/** Saves the configuration of a form: a new one, or a change of a detected or saved one. */
export async function saveRunConfiguration(projectId: string, form: RunConfigurationForm): Promise<void> {
  await api.saveRunConfiguration(inputOfForm(projectId, form));
  refreshProject(projectId);
}

/** Deletes a saved configuration (a detected one it changed is back). */
export async function deleteRunConfiguration(configuration: RunConfiguration): Promise<void> {
  await api.deleteRunConfiguration(configuration.projectId, configuration.key);
  refreshProject(configuration.projectId);
}
