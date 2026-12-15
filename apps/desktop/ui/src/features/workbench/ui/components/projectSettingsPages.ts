import type { ComponentType } from "react";
import type { ProjectView } from "@/bindings";
import type { WorkContext } from "@/features/projects";

/** What a Project settings page slot gets. */
export interface ProjectSettingsPageProps {
  /** The project the dialog is open on. */
  project: ProjectView;
  /** The work context (the page decides what it does when it is another project's). */
  context: WorkContext | null;
  /** Closes the dialog and opens a file of the project in the editor, which takes the keyboard. */
  onEditFile: (path: string) => void;
}

/**
 * The pages of Project settings other features bring (TECHNICAL.md §5, slots): Artifacts (workflows)
 * and Run (runs). The composition root passes them; the dialog knows neither feature.
 */
export interface ProjectSettingsPages {
  artifacts: ComponentType<ProjectSettingsPageProps>;
  run: ComponentType<ProjectSettingsPageProps>;
}
