import { openPane, restoreMaximizedPane, usePanelLayoutStore, useRightPanelStore } from "@/features/layout";
import { openFile } from "@/features/files";
import { writeClipboardText } from "@/shared/adapters/clipboard";
import { toUiError } from "@/shared/adapters/commandError";
import { i18n } from "@/shared/i18n";
import { localLink } from "@/shared/lib/localLink";
import { baseName, isInside } from "@/shared/lib/paths";
import { showToast } from "@/shared/state/toasts";
import * as api from "../../adapters/documentsApi";
import { documentAt } from "../../domain/documentList";
import { documentPanelId, type DocumentPanelParams } from "../../domain/documentPanel";
import { opensWithSystem } from "../../domain/systemDocuments";
import type { DocumentFailure, DocumentSession, SessionDocument } from "../../domain/types";
import { NO_DOCUMENTS, useDocumentsStore } from "../stores/documentsStore";

/** The dock's id of the Documents tab (the workbench registers it). */
export const DOCUMENTS_TAB = "documents";

function sayWhy(failure: DocumentFailure, name: string): void {
  showToast(i18n.t(`documents.errors.${failure}`, { name }), "warning");
}

function sayFailed(error: unknown, name: string): void {
  sayWhy(toUiError(api.isDocumentCommandError, error, "documents: the action").kind, name);
}

/** Opens a document of a session with the system's program for it; a refusal is told, also the one known beforehand. */
export async function openWithSystem(sessionId: string, path: string): Promise<void> {
  if (!opensWithSystem(path)) {
    sayWhy("executable", baseName(path));
    return;
  }
  try {
    await api.openWithSystem(sessionId, path);
  } catch (error) {
    sayFailed(error, baseName(path));
  }
}

/** Shows a document in the system's file manager. */
export async function revealDocument(sessionId: string, path: string): Promise<void> {
  try {
    await api.revealDocument(sessionId, path);
  } catch (error) {
    sayFailed(error, baseName(path));
  }
}

export async function copyDocumentPath(path: string): Promise<void> {
  try {
    await writeClipboardText(path);
  } catch (error) {
    console.warn("cannot copy a document's path", error);
    sayWhy("clipboard", baseName(path));
  }
}

/** Shows a document in its session's read-only pane, beside the terminal, where the keyboard goes. */
export function showInPane(session: DocumentSession, document: SessionDocument): void {
  useDocumentsStore.getState().setShown(session.id, { document, root: session.root });
  useDocumentsStore.setState({ paneWantsFocus: session.id });
  const params: DocumentPanelParams = { sessionId: session.id };
  openPane(documentPanelId(session.id), { params, focus: true });
}

/**
 * Opens a document of the session's list: what only the system shows, there; an image in the session's
 * pane, wherever it is, so the arrows go through all of them; the rest in the editor when it is under
 * the session's folder, else read only in that pane. One that is gone opens nothing.
 */
export async function openDocument(session: DocumentSession, document: SessionDocument): Promise<void> {
  if (document.missing) return;
  if (document.kind === "system") {
    await openWithSystem(session.id, document.path);
  } else if (document.kind !== "image" && isInside(session.root, document.path)) {
    await openFile(session.root, document.path, { focus: true });
  } else {
    showInPane(session, document);
  }
}

/**
 * Opens a document a link led to. The link's text may name another file, so what the system would open
 * is asked first, with its real path (`OpenWithSystemDialog`); what the app shows itself is not.
 */
async function openFollowed(session: DocumentSession, document: SessionDocument): Promise<void> {
  const { path, kind, missing } = document;
  if (kind === "system" && !missing && opensWithSystem(path)) useDocumentsStore.setState({ openRequest: { sessionId: session.id, path } });
  else await openDocument(session, document);
}

/**
 * A path clicked in the session's terminal, as it was printed: a file under the session's folder opens
 * as from the tree; another one becomes one of the session's documents (the click is what gives access
 * to it) and opens as one. Call it only from a click.
 */
export async function openPrintedPath(session: DocumentSession, printed: string): Promise<void> {
  const local = localLink(session.root, printed);
  if (local !== null) {
    await openFile(session.root, local, { focus: true });
    return;
  }
  let document: SessionDocument;
  try {
    document = await api.recordPrintedPath(session.id, printed);
  } catch (error) {
    sayFailed(error, printed);
    return;
  }
  // `~/…` may lead back into the session's folder.
  if (isInside(session.root, document.path)) await openFile(session.root, document.path, { focus: true });
  else await openFollowed(session, document);
}

/**
 * A link followed in a document outside the session's folder: only a file the session has already, in
 * its folder or among its documents, opens. The document is not trusted to give access to another one.
 */
export async function openLinkedDocument(session: DocumentSession, path: string): Promise<void> {
  const listed = documentAt(useDocumentsStore.getState().lists[session.id] ?? NO_DOCUMENTS, path);
  if (listed?.missing) sayWhy("notFound", listed.name);
  else if (listed) await openFollowed(session, listed);
  else if (isInside(session.root, path)) await openFile(session.root, path, { focus: true });
  else showToast(i18n.t("documents.linkNotListed", { name: baseName(path) }), "warning");
}

/** Brings the Documents tab in view and gives it the keyboard. */
export function showDocumentsTab(): void {
  restoreMaximizedPane();
  usePanelLayoutStore.getState().setCollapsed("right", false);
  useRightPanelStore.getState().show(DOCUMENTS_TAB);
  useDocumentsStore.setState({ wantsFocus: true });
}
