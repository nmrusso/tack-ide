import { removePane, shownPanels } from "@/features/layout";
import { isDocumentPanelId, sessionOfDocumentPanel } from "../../domain/documentPanel";
import { useDocumentsStore } from "../stores/documentsStore";

/**
 * The sessions' document panes in the center grid (TECHNICAL.md §5, Layout; ids in
 * `domain/documentPanel`). The documents store says what each shows; one with nothing to show goes.
 */

let onEscape: (() => void) | null = null;

/** What `Esc` does in the Documents tab and in a document's pane (given at registration). Returns the function that forgets it. */
export function setDocumentsEscape(next: () => void): () => void {
  onEscape = next;
  return () => {
    if (onEscape === next) onEscape = null;
  };
}

/** `Esc` in the Documents tab or in a document's pane. */
export function escapeFromDocuments(): void {
  onEscape?.();
}

/** The pane was closed, or another document took its place: it shows nothing any more. */
export function forgetShownDocument(panelId: string): void {
  useDocumentsStore.getState().setShown(sessionOfDocumentPanel(panelId), null);
}

/** While the grid is up: a pane goes once its session shows no document (closed, or its session is gone). Returns the stop. */
export function followShownDocuments(): () => void {
  return useDocumentsStore.subscribe((state, previous) => {
    if (state.shown === previous.shown) return;
    for (const panelId of shownPanels()) {
      if (isDocumentPanelId(panelId) && !state.shown[sessionOfDocumentPanel(panelId)]) removePane(panelId);
    }
  });
}
