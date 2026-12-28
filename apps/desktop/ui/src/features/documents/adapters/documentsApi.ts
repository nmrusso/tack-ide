import { homeDir } from "@tauri-apps/api/path";
import { commands, events, type DocumentCommandError, type FileContentView } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { DocumentsChange, SessionDocument } from "../domain/types";

/**
 * The documents feature's only door to the backend. Every call rejects with a `DocumentCommandError`
 * (`{ kind, message }`) when the backend refuses. `path` is one of the session's list, as listed.
 */

/** Whether a rejection is the backend's `DocumentCommandError`. */
export const isDocumentCommandError = isCommandError<DocumentCommandError["kind"]>({
  invalidInput: true,
  sessionNotFound: true,
  networkPath: true,
  notFound: true,
  notAFile: true,
  notRecorded: true,
  executable: true,
  unreadable: true,
  openFailed: true,
  revealFailed: true,
  storageReadOnly: true,
  storage: true,
  internal: true,
});

/** A session's documents, the most recent first. */
export function listDocuments(sessionId: string): Promise<SessionDocument[]> {
  return commands.listDocuments({ sessionId });
}

/** A document's content, read only: its text, an image as a data URL, or why it is not shown. */
export function readDocument(sessionId: string, path: string): Promise<FileContentView> {
  return commands.readDocument({ sessionId, path });
}

/**
 * Makes the path the user clicked in the session's terminal one of its documents, as it was printed.
 * It gives read access to that file: only a click may call it.
 */
export function recordPrintedPath(sessionId: string, path: string): Promise<SessionDocument> {
  return commands.recordPrintedPath({ sessionId, path });
}

/**
 * The image at a path printed in the session's terminal, as a data URL (up to 32 MiB of file); `null`
 * when there is no picture to show. It gives no access to the file, so resting the mouse may call it.
 */
export function previewPrintedImage(sessionId: string, path: string): Promise<string | null> {
  return commands.previewPrintedImage({ sessionId, path });
}

/** Opens a document with the system's program for it. */
export async function openWithSystem(sessionId: string, path: string): Promise<void> {
  await commands.openDocument({ sessionId, path });
}

/** Shows a document in the system's file manager. */
export async function revealDocument(sessionId: string, path: string): Promise<void> {
  await commands.revealDocument({ sessionId, path });
}

/** Calls `listener` whenever a session's documents change. Resolves to the unsubscribe function. */
export function onDocumentsChanged(listener: (change: DocumentsChange) => void): Promise<() => void> {
  return events.documentsChanged.listen((event) => {
    listener(event.payload);
  });
}

/** The user's home folder. */
export function homeFolder(): Promise<string> {
  return homeDir();
}
