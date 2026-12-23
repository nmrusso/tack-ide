import { registerPaneKind } from "@/features/layout";
import { DOCUMENT_PANEL, isDocumentPanelId, sessionOfDocumentPanel, type DocumentPanelParams } from "../../domain/documentPanel";
import { followShownDocuments, forgetShownDocument, setDocumentsEscape } from "../actions/documentPanels";
import { useDocumentsStore } from "../stores/documentsStore";
import { DocumentHeader, DocumentPane } from "./DocumentPane";

/**
 * Registers a session's read-only document pane (TECHNICAL.md §5, Documents): it opens where a file's
 * does, beside the focused pane or in a reusable document's place, and any document may take its own.
 * `onEscape`: what `Esc` does in it and in the Documents tab. Returns the function that unregisters it.
 */
export function registerDocumentPaneKind({ onEscape }: { onEscape: () => void }): () => void {
  const stopEscape = setDocumentsEscape(onEscape);
  const unregister = registerPaneKind<DocumentPanelParams>({
    name: DOCUMENT_PANEL,
    owns: isDocumentPanelId,
    placement: { as: "document" },
    Pane: DocumentPane,
    Header: DocumentHeader,
    reusable: () => true,
    release: forgetShownDocument,
    close: forgetShownDocument,
    focus: (panelId) => {
      useDocumentsStore.setState({ paneWantsFocus: sessionOfDocumentPanel(panelId) });
    },
    follow: followShownDocuments,
  });
  return () => {
    unregister();
    stopEscape();
  };
}
