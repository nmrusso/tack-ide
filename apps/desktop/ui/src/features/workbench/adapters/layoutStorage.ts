/**
 * Where each project's pane layout is kept between runs: an app-level UI preference
 * (`localPreferences`), keyed by the project's root folder (project ids change between runs).
 */
import { legacyField, loadPreference, savePreference } from "@/shared/adapters/localPreferences";

/** Bumped when the stored shape changes; older entries are ignored. */
const VERSION = 1;

const nameOf = (projectRoot: string) => `paneLayout.${projectRoot}`;

/** The layout saved for a project, or `null` (none, unreadable, or from another version). */
export function loadLayout(projectRoot: string): unknown {
  return loadPreference(nameOf(projectRoot), VERSION, legacyField(VERSION, "layout"));
}

/** Saves a project's layout (best effort: a full or blocked storage only loses the layout). */
export function saveLayout(projectRoot: string, layout: unknown): void {
  savePreference(nameOf(projectRoot), VERSION, layout);
}
