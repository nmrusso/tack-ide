import type { DocumentErrorKind, DocumentsChangedEvent, DocumentView } from "@/bindings";

/** A file of a session made to be read (TECHNICAL.md §3.5 Documents). */
export type SessionDocument = DocumentView;

/** A session's documents are to be listed again; `added` are its new ones. */
export type DocumentsChange = DocumentsChangedEvent;

/** A session as its documents need it: its id and the folder it works in. */
export interface DocumentSession {
  readonly id: string;
  /** Files under it open in the editor; the others, read only. */
  readonly root: string;
}

/** Why a documents action failed: the backend's kind, the clipboard, or `unexpected` (IPC broke). */
export type DocumentFailure = DocumentErrorKind | "clipboard" | "unexpected";
