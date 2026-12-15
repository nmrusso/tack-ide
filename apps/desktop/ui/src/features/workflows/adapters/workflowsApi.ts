import {
  commands,
  events,
  type ArtifactDocumentView,
  type ArtifactsChangedEvent,
  type ArtifactListingView_Serialize,
  type PlansIndexView_Serialize,
  type SessionWorkflowView_Serialize,
  type TaskListFile,
  type TaskListsView_Serialize,
  type TaskProgressView_Serialize,
  type WorkflowCommandError,
  type WorkflowFeaturesView_Serialize,
  type WorkflowPresetView,
  type WorkflowPreviewView_Serialize,
  type WorkflowProfileDraft_Serialize,
  type WorkflowSetupView_Serialize,
} from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { WorkflowLocation } from "../domain/types";

/** Whether a rejection is the backend's `WorkflowCommandError` (`{ kind, message }`). */
export const isWorkflowCommandError = isCommandError<WorkflowCommandError["kind"]>({
  invalidInput: true,
  unknownRoot: true,
  invalidProfile: true,
  unsupportedVersion: true,
  profileAlreadyExists: true,
  noProfile: true,
  unknownArtifact: true,
  unresolvedVariable: true,
  notFound: true,
  tooLarge: true,
  io: true,
  git: true,
  watch: true,
  unknownProject: true,
  repoProfileWins: true,
  storageReadOnly: true,
  storage: true,
  internal: true,
});

/** The profile (`null` without one), branch and ticket of a location. Rejects with a `WorkflowCommandError`. */
export function resolveWorkflow(location: WorkflowLocation): Promise<SessionWorkflowView_Serialize> {
  return commands.resolveSessionWorkflow(location);
}

/** The profile's artifacts at a location, with their files and task progress (`isCut`: not all of them). */
export function listArtifacts(location: WorkflowLocation): Promise<ArtifactListingView_Serialize> {
  return commands.listArtifacts(location);
}

/** The progress of a location's plan (its first task list), for the badge of the sessions there; `null` without one. */
export function readPlanProgress(location: WorkflowLocation): Promise<TaskProgressView_Serialize | null> {
  const { root, branch, sessionName } = location;
  return commands.readPlanProgress({ root, branch, sessionName });
}

/**
 * The task lists in `files` (files of `tasks` artifacts), in that order. One that cannot be read is
 * not in the answer; nor is one there was no room for (`isCut`).
 */
export function readTaskLists(location: WorkflowLocation, files: TaskListFile[]): Promise<TaskListsView_Serialize> {
  return commands.readTaskLists({ ...location, files });
}

/** A document's text (`path` relative to `root`). */
export function readDocument(root: string, path: string): Promise<ArtifactDocumentView> {
  return commands.readArtifactDocument({ root, path });
}

/** Every plan of the repository `root` belongs to, across its worktrees, with progress (`isCut`: not all of them). */
export function listPlans(root: string): Promise<PlansIndexView_Serialize> {
  return commands.listPlansAcrossWorktrees({ root });
}

/** Follows a location's artifacts; changes arrive through `onArtifactsChanged`. */
export async function watchArtifacts(location: WorkflowLocation): Promise<void> {
  await commands.watchArtifacts(location);
}

/** Stops following the artifacts of `root`. */
export async function unwatchArtifacts(root: string): Promise<void> {
  await commands.unwatchArtifacts({ root });
}

/** The feature folders of the profile in effect at a location and the one in use (`dir: null`: no picker). */
export function listFeatures(location: WorkflowLocation): Promise<WorkflowFeaturesView_Serialize> {
  const { root, branch, feature } = location;
  return commands.listWorkflowFeatures({ root, branch, ...(feature === undefined ? {} : { feature }) });
}

/** How a project's workflow is set up (Project settings → Artifacts): source, profile, detected preset, presets. */
export function getSetup(projectId: string): Promise<WorkflowSetupView_Serialize> {
  return commands.getWorkflowSetup({ projectId });
}

/** Stores a bundled preset as the project's workflow, in the app. */
export function savePreset(projectId: string, preset: WorkflowPresetView): Promise<WorkflowSetupView_Serialize> {
  return commands.saveWorkflowProfile({ projectId, preset });
}

/** Stores a profile of the user's own as the project's workflow, in the app. */
export function saveCustomProfile(
  projectId: string,
  profile: WorkflowProfileDraft_Serialize,
): Promise<WorkflowSetupView_Serialize> {
  return commands.saveWorkflowProfile({ projectId, profile });
}

/** Turns the project's workflow off (`true`), or back to the detected convention (`false`). */
export function setOff(projectId: string, off: boolean): Promise<WorkflowSetupView_Serialize> {
  return commands.setWorkflowOff({ projectId, off });
}

/** Writes the profile in effect to the repository as `.tack/workflow.toml` (never overwrites). */
export function exportToRepo(projectId: string): Promise<WorkflowSetupView_Serialize> {
  return commands.exportWorkflowToRepo({ projectId });
}

/** Where a profile being edited is previewed: a working tree (absent: the project's root) and branch. */
export interface PreviewPlace {
  root: string | null;
  branch: string | null;
}

/** What a profile being edited would show (unsaved). Rejects with `invalidProfile` and the reason. */
export function preview(
  projectId: string,
  profile: WorkflowProfileDraft_Serialize,
  place: PreviewPlace,
): Promise<WorkflowPreviewView_Serialize> {
  return commands.previewWorkflow({ projectId, profile, root: place.root, branch: place.branch });
}

/** Calls `listener` whenever a watched working tree's artifacts change. Resolves to the unsubscribe function. */
export function onArtifactsChanged(listener: (event: ArtifactsChangedEvent) => void): Promise<() => void> {
  return events.artifactsChangedEvent.listen((event) => {
    listener(event.payload);
  });
}
