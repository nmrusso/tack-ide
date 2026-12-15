import { registerPaneKind } from "@/features/layout";
import { baseName } from "@/shared/lib/paths";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { FILE_PANEL, isFilePanelId, pathOfFilePanel, type FilePanelParams } from "../../domain/filePanel";
import {
  followOpenFiles,
  isFilePaneReusable,
  releaseFilePane,
  setFilePaneEscape,
} from "@/features/files/ui/actions/filePanels";
import { FileHeader, FilePanel } from "./FilePanes";

/**
 * Registers the open file's pane (TECHNICAL.md §5, Layout): the editor (or the Markdown rendered)
 * beside the focused pane, reusable while it has no unsaved changes, closing its file when it goes.
 * `onEscape`: what `Esc` with nothing pending does (the composition root: restore a maximized pane,
 * else back to the terminal). Returns the function that unregisters it.
 */
export function registerFilePaneKind({ onEscape }: { onEscape: () => void }): () => void {
  const stopEscape = setFilePaneEscape(onEscape);
  const unregister = registerPaneKind<FilePanelParams>({
    name: FILE_PANEL,
    owns: isFilePanelId,
    placement: { as: "document" },
    Pane: FilePanel,
    Header: FileHeader,
    title: (_, params) => baseName(params.path),
    reusable: isFilePaneReusable,
    release: releaseFilePane,
    close: (panelId) => {
      useEditorStore.getState().requestClose(pathOfFilePanel(panelId));
    },
    focus: (panelId) => {
      useEditorStore.getState().activate(pathOfFilePanel(panelId));
    },
    follow: followOpenFiles,
  });
  return () => {
    unregister();
    stopEscape();
  };
}
