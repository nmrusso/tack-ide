/**
 * Where the side panels' sizes (widths, collapsed state, the sidebar's files/sessions split) are kept
 * between runs: an app-level UI preference (`localPreferences`), like the pane layout
 * (`workbench/api/layoutStorage`). What is read back is checked by the caller.
 */
import { legacyField, loadPreference, preferenceKey, savePreference } from "./localPreferences";

const NAME = "panelLayout";
/** Bumped when the stored shape changes; older entries are ignored. */
const VERSION = 1;

export const PANEL_LAYOUT_STORAGE_KEY = preferenceKey(NAME);

/** The saved panel layout as stored (unchecked), or `null` (none, unreadable, or from another version). */
export function loadPanelLayout(): unknown {
  return loadPreference(NAME, VERSION, legacyField(VERSION, "layout"));
}

/** Saves the panel layout (best effort: a full or blocked storage only forgets it). */
export function savePanelLayout(layout: unknown): void {
  savePreference(NAME, VERSION, layout);
}
