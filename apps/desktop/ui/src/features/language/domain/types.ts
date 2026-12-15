import type { EditorView } from "@codemirror/view";
import type { EnsuredLanguageServerView, LanguageServerOutput } from "@/bindings";

/** A file the editor has open, as the backend's language server lifecycle sees it. */
export interface LanguageDocument {
  /** Absolute directory its server analyses (the session's current directory). */
  root: string;
  /** LSP language id (`typescript`, `rust`…). */
  languageId: string;
  /** Absolute path of the file. */
  path: string;
}

/** Receives a server's output in order: messages, then one `exited` or `killed`. */
export type LanguageServerOutputListener = (output: LanguageServerOutput) => void;

/**
 * What the LSP client needs from the backend (port). The connection manager depends on this, never on
 * the Tauri commands, so tests drive it with a fake and a command rename stays in the adapter.
 */
export interface LanguageBackend {
  /**
   * Tells the backend `document` is open: starts the server for its language in its root if needed
   * and registers the document on it (a server lives while it has documents). Rejects with a
   * `LanguageCommandError`.
   */
  openDocument(document: LanguageDocument): Promise<EnsuredLanguageServerView>;
  /**
   * Attaches this client to a server: its output from now on goes to `onOutput` (a previous listener
   * gets nothing more; output before any connect is dropped). Rejects with `notRunning` when the
   * server is gone.
   */
  connect(serverId: string, onOutput: LanguageServerOutputListener): Promise<void>;
  /** Tells the backend the editor closed `path` (the same string it was opened with). */
  closeDocument(serverId: string, path: string): Promise<void>;
  /** Passes one JSON-RPC message (body only) to a server. Rejects with a `LanguageCommandError`. */
  send(serverId: string, message: string): Promise<void>;
}

/**
 * Why a file has no language intelligence: its server is not installed, it would run code of a folder
 * the user does not trust, or its language has none.
 */
export type LanguageServerNotice = Exclude<EnsuredLanguageServerView, { status: "ready" }>;

/** Where the LSP client records why a file has no language intelligence (port; the UI shows it). */
export interface LanguageNotices {
  /** `root` has no server for `notice.languageId`. */
  report(root: string, notice: LanguageServerNotice): void;
  /** The language's server is ready in `root` (installed meanwhile): its notice goes away. */
  clear(root: string, languageId: string): void;
}

/** Shows a file that has no editor yet (cross-file definition); `null` when it cannot. */
export type LanguageFileOpener = (path: string) => Promise<EditorView | null>;
