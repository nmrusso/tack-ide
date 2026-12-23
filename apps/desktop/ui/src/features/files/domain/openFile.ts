import type { FileContentView, FileVersionView } from "@/bindings";
import type { FilesError } from "./types";

/** What the disk has while the buffer has unsaved edits made over an older version. */
interface Conflict {
  disk: string;
  version: FileVersionView;
}

export interface TextContent {
  kind: "text";
  /** What the disk had when last read or saved. */
  saved: string;
  /** What the editor shows (the user's edits). */
  buffer: string;
  version: FileVersionView;
  conflict: Conflict | null;
  saving: boolean;
  /** The file was removed from disk while open. */
  deleted: boolean;
  /** Why the last save failed (other than a conflict). */
  saveError: FilesError | null;
}

export type OpenFileContent =
  | { kind: "loading" }
  | TextContent
  | { kind: "image"; data: string }
  | { kind: "binary"; size: number }
  | { kind: "tooLarge"; size: number; limit: number }
  | { kind: "error"; error: FilesError };

export interface OpenFile {
  root: string;
  path: string;
  name: string;
  content: OpenFileContent;
  /** Bumped whenever the buffer is replaced from disk, so the editor resets its document. */
  revision: number;
  /** A Markdown file shows its source instead of the rendered view. */
  markdownSource: boolean;
  /** The conflict banner shows the diff between the disk and the buffer. */
  showDiff: boolean;
}

export function textOf(file: OpenFile): string | null {
  return file.content.kind === "text" ? file.content.buffer : null;
}

export function isDirty(file: OpenFile): boolean {
  return file.content.kind === "text" && file.content.buffer !== file.content.saved;
}

/** Whether a file is a table of text (csv, tsv). */
export function isTable(path: string): boolean {
  return /\.[ct]sv$/i.test(path);
}

export function hasPreview(path: string): boolean {
  return isTable(path) || /\.(md|markdown|mdx)$/i.test(path);
}

/** An open file's content as the disk has it (a text file starts clean, without conflict). */
export function fromDisk(view: FileContentView): OpenFileContent {
  if (view.kind !== "text") return view;
  return {
    kind: "text",
    saved: view.content,
    buffer: view.content,
    version: view.version,
    conflict: null,
    saving: false,
    deleted: false,
    saveError: null,
  };
}
