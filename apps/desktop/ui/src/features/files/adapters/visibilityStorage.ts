/**
 * Whether each project's file tree shows dot-files and git-ignored entries, kept between runs as an
 * app-level UI preference (`localPreferences`), keyed by project id. Both are shown unless the user
 * hid them (TECHNICAL.md Files, Rules).
 */
import { loadPreference, savePreference } from "@/shared/adapters/localPreferences";

export interface TreeVisibility {
  showHidden: boolean;
  showIgnored: boolean;
}

export const DEFAULT_VISIBILITY: TreeVisibility = { showHidden: true, showIgnored: true };

/** Bumped when the stored shape changes; older entries are ignored. */
const VERSION = 1;

const nameOf = (key: string) => `treeVisibility.${key}`;

/** Entries saved before preferences were versioned hold the visibility itself. */
const unversioned = (stored: unknown) => stored;

/** What a project's tree shows: as the user left it, else the defaults. */
export function loadVisibility(key: string): TreeVisibility {
  const stored = loadPreference(nameOf(key), VERSION, unversioned);
  const saved: Record<string, unknown> = typeof stored === "object" && stored !== null ? { ...stored } : {};
  return {
    showHidden: typeof saved.showHidden === "boolean" ? saved.showHidden : DEFAULT_VISIBILITY.showHidden,
    showIgnored: typeof saved.showIgnored === "boolean" ? saved.showIgnored : DEFAULT_VISIBILITY.showIgnored,
  };
}

/** Remembers what a project's tree shows (best effort: a full or blocked storage forgets it). */
export function saveVisibility(key: string, visibility: TreeVisibility): void {
  savePreference(nameOf(key), VERSION, visibility);
}
