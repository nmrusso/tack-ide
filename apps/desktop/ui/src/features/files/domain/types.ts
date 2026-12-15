import type { FilesErrorKind } from "@/bindings";

/** Why the last tree or editor action failed: the backend's kind, the clipboard, or `unexpected` (IPC broke). */
export interface FilesError {
  kind: FilesErrorKind | "clipboard" | "unexpected";
  /** The entry involved. */
  path: string | null;
}
