/**
 * A session's read-only document pane in the center grid (TECHNICAL.md §5, Layout): one per session,
 * panel `document:<session id>`; what it shows changes in place (the documents store says which).
 */
export const DOCUMENT_PANEL = "document";
const DOCUMENT_PREFIX = "document:";

/** What a document pane is given. */
export interface DocumentPanelParams {
  sessionId: string;
}

export function documentPanelId(sessionId: string): string {
  return `${DOCUMENT_PREFIX}${sessionId}`;
}

export function isDocumentPanelId(panelId: string): boolean {
  return panelId.startsWith(DOCUMENT_PREFIX);
}

/** The session whose document a pane shows. */
export function sessionOfDocumentPanel(panelId: string): string {
  return panelId.slice(DOCUMENT_PREFIX.length);
}
