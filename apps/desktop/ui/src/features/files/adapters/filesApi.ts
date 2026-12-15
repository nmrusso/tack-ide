import {
  commands,
  events,
  type DirectoryEntryView,
  type EntryView,
  type FileContentView,
  type FileMatchView,
  type FilesChangedEvent,
  type FilesCommandError,
  type FileVersionView,
} from "@/bindings";
import { writeClipboardText } from "@/shared/adapters/clipboard";
import { isCommandError } from "@/shared/adapters/commandError";

/**
 * The files module's only door to the backend. Every call rejects with a `FilesCommandError`
 * (`{ kind, message }`) when the backend refuses; paths are absolute and must stay under `root`.
 */

/** Whether a rejection is the backend's `FilesCommandError`. */
export const isFilesCommandError = isCommandError<FilesCommandError["kind"]>({
  invalidInput: true,
  notFound: true,
  unknownRoot: true,
  outsideRoot: true,
  alreadyExists: true,
  notADirectory: true,
  notAFile: true,
  rootNotModifiable: true,
  moveIntoItself: true,
  fileChangedSinceRead: true,
  io: true,
  trashFailed: true,
  watchFailed: true,
  revealFailed: true,
  internal: true,
});

export interface Visibility {
  showHidden: boolean;
  showIgnored: boolean;
}

/** One folder of the tree (one level), folders first. */
export function listDirectory(root: string, path: string, visibility: Visibility): Promise<DirectoryEntryView[]> {
  return commands.listDirectory({ root, path, ...visibility });
}

/** A file for the editor: its text and version, or why it is not shown (binary, too large). */
export function readFile(root: string, path: string): Promise<FileContentView> {
  return commands.readFile({ root, path });
}

/**
 * Saves a file over the version the editor read. Rejects with `fileChangedSinceRead` when the disk
 * has another one, unless `overwrite` (the conflict banner's Overwrite).
 */
export function writeFile(
  root: string,
  path: string,
  content: string,
  expectedHash: string,
  overwrite = false,
): Promise<FileVersionView> {
  return commands.writeFile({ root, path, content, expectedHash, overwrite });
}

/** Files under the root whose path fuzzily matches `query`, best first. */
export function findFiles(
  root: string,
  query: string,
  visibility: Visibility,
  limit = 50,
): Promise<FileMatchView[]> {
  return commands.findFiles({ root, query, limit, ...visibility });
}

export function createFile(root: string, parent: string, name: string): Promise<EntryView> {
  return commands.createFile({ root, parent, name });
}

export function createDirectory(root: string, parent: string, name: string): Promise<EntryView> {
  return commands.createDirectory({ root, parent, name });
}

export function renameEntry(root: string, path: string, newName: string): Promise<EntryView> {
  return commands.renameEntry({ root, path, newName });
}

export function moveEntry(root: string, path: string, targetDir: string): Promise<EntryView> {
  return commands.moveEntry({ root, path, targetDir });
}

export function duplicateEntry(root: string, path: string): Promise<EntryView> {
  return commands.duplicateEntry({ root, path });
}

/** Moves an entry to the system trash. */
export async function deleteEntry(root: string, path: string): Promise<void> {
  await commands.deleteEntry({ root, path });
}

/** Shows an entry in the desktop file manager. */
export async function revealInSystem(root: string, path: string): Promise<void> {
  await commands.revealInSystem({ root, path });
}

/** Starts watching a root; resolves to the canonical root the change events carry. */
export function watchRoot(root: string): Promise<string> {
  return commands.watchRoot({ root });
}

export async function unwatchRoot(root: string): Promise<void> {
  await commands.unwatchRoot({ root });
}

/** Calls `listener` on every debounced batch of changes under a watched root. Resolves to the unsubscribe. */
export function onFilesChanged(listener: (event: FilesChangedEvent) => void): Promise<() => void> {
  return events.filesChangedEvent.listen((event) => {
    listener(event.payload);
  });
}

/** Puts text on the system clipboard (copy path). */
export function copyText(text: string): Promise<void> {
  return writeClipboardText(text);
}
