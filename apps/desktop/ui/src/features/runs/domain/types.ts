import type {
  AnnotationsSentView,
  PickModeView,
  PreviewAnnotationView_Deserialize,
  PreviewKeyPressedEvent,
  PreviewNavigatedEvent_Serialize,
  PreviewNavigationView,
  PreviewPickedEvent_Serialize,
  PreviewRectView,
  PreviewView_Serialize,
  RunCommandError,
  RunConfigurationView_Serialize,
  RunView_Serialize,
  SaveRunConfigurationCommand_Deserialize,
  SnapshotAreaView,
  StartRunCommand_Deserialize,
} from "@/bindings";

/* The runs feature's names for the backend's views (TECHNICAL.md §3.5 Runs, Preview). */

/** A run as the backend reports it (TECHNICAL.md §3.5 Runs): one per (configuration, worktree). */
export type RunView = RunView_Serialize;
/** A run configuration of a project as a worktree has it (detected, or saved by the user). */
export type RunConfiguration = RunConfigurationView_Serialize;
/** A configuration to save: a new one (`key` null) or a change of a detected or saved one. */
export type RunConfigurationInput = SaveRunConfigurationCommand_Deserialize;
export type StartRunRequest = StartRunCommand_Deserialize;
export type RunErrorKind = RunCommandError["kind"];

/** An open preview (a native view above the app, laid over its pane's slot). */
export type PreviewView = PreviewView_Serialize;
/** CSS pixels of the window (a slot's `getBoundingClientRect()`), or of a page. */
export type PreviewRect = PreviewRectView;
export type PreviewNavigation = PreviewNavigationView;
export type PickMode = PickModeView;
export type SnapshotArea = SnapshotAreaView;
export type PreviewNavigated = PreviewNavigatedEvent_Serialize;
export type PreviewPicked = PreviewPickedEvent_Serialize;
export type PreviewKeyPressed = PreviewKeyPressedEvent;
export type PreviewAnnotationInput = PreviewAnnotationView_Deserialize;
export type AnnotationsSent = AnnotationsSentView;
