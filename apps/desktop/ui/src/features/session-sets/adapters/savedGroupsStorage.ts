/**
 * Which of a project's saved groups in the sidebar are unfolded, kept between runs as an app-level
 * UI preference (`localPreferences`), keyed by project id.
 */
import { loadPreference, savePreference } from "@/shared/adapters/localPreferences";
import type { SavedGroup } from "@/features/session-sets/domain/types";

/** "Saved for later" is there to be seen; a set is brought back less often. */
const UNFOLDED_BY_DEFAULT: Readonly<Record<SavedGroup, boolean>> = { later: true, sets: false };

/** Bumped when the stored shape changes; older entries are ignored. */
const VERSION = 1;

const nameOf = (projectId: string, group: SavedGroup) => `savedGroups.${group}.${projectId}`;

/** Whether the group is unfolded: as the user left it, else its default. */
export function loadUnfolded(projectId: string, group: SavedGroup): boolean {
  const stored = loadPreference(nameOf(projectId, group), VERSION);
  return typeof stored === "boolean" ? stored : UNFOLDED_BY_DEFAULT[group];
}

/** Remembers it (best effort: a full or blocked storage forgets it). */
export function saveUnfolded(projectId: string, group: SavedGroup, unfolded: boolean): void {
  savePreference(nameOf(projectId, group), VERSION, unfolded);
}
