/**
 * Public API of the workflows module, for other modules.
 *
 * - `SessionWorkflowProgress`: a session's plan progress (`3/8`), read where its agent works.
 * - `ArtifactsPanel`: the right panel's Artifacts tab, for the work context it is given (plus the
 *   context selector slot); `ArtifactsSettingsPage`: Project settings → Artifacts.
 * - `PlansIndexDialog`: the plans index (`Ctrl+Shift+L`), mounted once at the app's root.
 * - `useWorkflowProgress()`: the app root's wiring of the sessions list's plan badges (mount once).
 */
export { SessionWorkflowProgress } from "./ui/components/SessionWorkflowProgress";
export { ArtifactsPanel } from "./ui/components/ArtifactsPanel";
export { ArtifactsSettingsPage } from "./ui/components/ArtifactsSettingsPage";
export { PlansIndexDialog } from "./ui/components/PlansIndexDialog";
export { useWorkflowProgress } from "./ui/hooks/useWorkflowProgress";
