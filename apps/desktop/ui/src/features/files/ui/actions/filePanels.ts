import { openPane, removePane, renamePane, shownPanels } from "@/features/layout";
import { isDirty } from "../../domain/openFile";
import { filePanelId, isFilePanelId, pathOfFilePanel, type FilePanelParams } from "../../domain/filePanel";
import { useEditorStore } from "../stores/editorStore";

/**
 * The open files' panes in the center grid (TECHNICAL.md §5, Layout; ids in `domain/filePanel`). The
 * editor store says what is open; the panes follow it through the layout ports while the grid is up
 * (`followOpenFiles`).
 */

let leave: (() => void) | null = null;

/** What `Esc` with nothing pending does in a file pane (given at registration). Returns the function that forgets it. */
export function setFilePaneEscape(next: () => void): () => void {
  leave = next;
  return () => {
    if (leave === next) leave = null;
  };
}

/** `Esc` with nothing pending in a file pane. */
export function escapeFromFilePane(): void {
  leave?.();
}

const openFileAt = (path: string) => useEditorStore.getState().files.find((f) => f.path === path);

/** Another document may take the pane's place unless the file has unsaved changes. */
export function isFilePaneReusable(panelId: string): boolean {
  const file = openFileAt(pathOfFilePanel(panelId));
  return !file || !isDirty(file);
}

/** The pane went (another document took its place): a file without unsaved changes closes with it. */
export function releaseFilePane(panelId: string): void {
  const file = openFileAt(pathOfFilePanel(panelId));
  if (file && !isDirty(file)) useEditorStore.getState().close(file.path);
}

/** Closed open files lose their pane; renamed ones keep it under their new path. */
function followFiles(files: readonly FilePanelParams[], previous: readonly FilePanelParams[]): void {
  const renamed = new Map<string, FilePanelParams>();
  if (files.length === previous.length) {
    files.forEach((file, index) => {
      const before = previous[index];
      if (before && before.path !== file.path) renamed.set(before.path, { root: file.root, path: file.path });
    });
  }
  for (const panelId of shownPanels()) {
    if (!isFilePanelId(panelId)) continue;
    const path = pathOfFilePanel(panelId);
    if (openFileAt(path)) continue;
    const moved = renamed.get(path);
    if (moved) renamePane(panelId, filePanelId(moved.path), moved);
    else removePane(panelId);
  }
}

/**
 * Keeps the file panes in step with the editor store while the grid is up: a file opened or
 * activated shows (its pane takes the keyboard when it asked for it), closed ones go, renamed ones
 * follow. Returns the stop.
 */
export function followOpenFiles(): () => void {
  return useEditorStore.subscribe((state, previous) => {
    if (state.files !== previous.files) followFiles(state.files, previous.files);
    if (state.openRequest === previous.openRequest || state.activePath === null) return;
    const file = openFileAt(state.activePath);
    if (!file) return;
    const params: FilePanelParams = { root: file.root, path: file.path };
    openPane(filePanelId(file.path), { params, focus: state.pendingFocus === file.path });
  });
}
