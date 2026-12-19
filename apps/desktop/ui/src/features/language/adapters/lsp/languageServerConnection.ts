import { closeReferencePanel, LSPClient, type LSPClientExtension } from "@codemirror/lsp-client";
import type { Extension } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import type { LanguageServerOutput } from "@/bindings";
import { fileUri, pathFromUri, withEditorFileUris } from "../../domain/documentUri";
import type { LanguageBackend, LanguageDocument } from "../../domain/types";
import { isLanguageCommandError } from "../languageApi";
import { sanitizeDocumentation } from "./documentationHtml";
import { documentationLinks } from "./documentationLinks";
import "./documentationRendering";
import { EditorWorkspace } from "./editorWorkspace";
import { LanguageServerTransport } from "./languageServerTransport";

/**
 * `attaching`: connecting this client to the server's channel. `connecting`: `initialize` sent,
 * waiting for the server. `ready`: handshake done. `down`: the server is gone; the next use opens the
 * documents again (which starts a new server). `reconnecting`: that open is under way.
 */
type ConnectionState = "attaching" | "connecting" | "ready" | "down" | "reconnecting";

/** What a connection asks of its manager. */
export interface LanguageServerConnectionHooks {
  /** The server is gone and the editor used it: ensure it again with the open documents. */
  reconnect: (connection: LanguageServerConnection) => void;
  /** An editor opened a document the backend has not been told about. */
  register: (document: LanguageDocument) => void;
  /** Shows a file that is not open (cross-file definition). */
  display: (path: string) => Promise<EditorView | null>;
  /** Nothing is open and the server is gone: forget this connection. */
  disposed: (connection: LanguageServerConnection) => void;
}

export interface LanguageServerConnectionOptions {
  /** Editor features and client capabilities (completion, hover, diagnostics…). */
  clientExtensions: readonly (Extension | LSPClientExtension)[];
  /** Milliseconds before a request (`initialize` included) gives up. */
  timeout: number;
}

/** Methods that never count as using a dead server (closing its files must not restart it). */
const NOT_A_USE = new Set(["textDocument/didClose", "$/cancelRequest", "exit"]);

interface RpcEnvelope {
  id?: unknown;
  method?: unknown;
}

function envelopeOf(message: string): RpcEnvelope {
  try {
    const value: unknown = JSON.parse(message);
    return typeof value === "object" && value !== null ? value : {};
  } catch {
    return {};
  }
}

/**
 * One `@codemirror/lsp-client` client for one language server program in one root, attached to one
 * server id at a time. When that server exits (crash, LRU stop) the editors keep this client: the next
 * message from one of them opens the documents again (a new server id), the client redoes the
 * handshake and reopens its files, and the requests made meanwhile are replayed.
 */
export class LanguageServerConnection {
  readonly client: LSPClient;
  private readonly transport: LanguageServerTransport;
  private readonly documents = new Map<string, LanguageDocument>();
  private readonly plugins = new Map<string, Extension>();
  private serverId: string | null = null;
  private state: ConnectionState = "down";
  private connectedOnce = false;
  /** Requests sent while the server was down, in order: sent again once it is back. */
  private replay: string[] = [];

  constructor(
    readonly root: string,
    readonly program: string,
    private readonly backend: LanguageBackend,
    private readonly hooks: LanguageServerConnectionHooks,
    options: LanguageServerConnectionOptions,
  ) {
    this.transport = new LanguageServerTransport((message) => {
      this.send(message);
    });
    this.client = new LSPClient({
      rootUri: fileUri(root),
      timeout: options.timeout,
      extensions: [...options.clientExtensions, documentationLinks],
      sanitizeHTML: sanitizeDocumentation,
      workspace: (client) =>
        new EditorWorkspace(client, {
          opened: (uri, languageId) => {
            this.fileOpened(uri, languageId);
          },
          closed: (uri) => {
            this.fileClosed(uri);
          },
          display: (uri) => {
            const path = pathFromUri(uri);
            return path ? hooks.display(path) : Promise.resolve(null);
          },
        }),
    });
  }

  /** The documents open in this connection, in the order they were opened. */
  openDocuments(): LanguageDocument[] {
    return [...this.documents.values()];
  }

  addDocument(document: LanguageDocument): void {
    this.documents.set(fileUri(document.path), document);
  }

  /** The CodeMirror plugin of an editor on `document`: always the same one for a file and language. */
  pluginFor({ path, languageId }: LanguageDocument): Extension {
    const key = `${path}\n${languageId}`;
    const plugin = this.plugins.get(key) ?? this.client.plugin(fileUri(path), languageId);
    this.plugins.set(key, plugin);
    return plugin;
  }

  /** Takes what the server showed in `document`'s editor away: its diagnostics and its references list. */
  retract(document: LanguageDocument): void {
    const uri = fileUri(document.path);
    const view = this.client.workspace.getFile(uri)?.getView();
    if (!view) return;
    this.transport.deliver(
      JSON.stringify({ jsonrpc: "2.0", method: "textDocument/publishDiagnostics", params: { uri, diagnostics: [] } }),
    );
    closeReferencePanel(view);
  }

  /**
   * The backend says `serverId` serves this connection. A new server (first open, restart after an
   * exit) gets this client connected to it and the `initialize` handshake; the one already attached
   * is left alone. Resolves once the client is connected (not once the handshake is done).
   */
  async attach(serverId: string): Promise<void> {
    if (this.serverId === serverId && this.state !== "down" && this.state !== "reconnecting") return;
    this.serverId = serverId;
    this.state = "attaching";
    // Until the new handshake is done, the client holds its messages instead of sending them.
    if (this.connectedOnce) this.client.disconnect();
    try {
      await this.backend.connect(serverId, (output) => {
        this.receive(serverId, output);
      });
    } catch (error) {
      if (this.serverId !== serverId) return;
      console.warn(`could not connect to ${this.program}`, error);
      this.serverGone();
      return;
    }
    if (this.serverId !== serverId) return;
    this.state = "connecting";
    this.connectedOnce = true;
    this.client.connect(this.transport);

    const initializing = this.client.initializing;
    initializing.then(
      () => {
        // Runs after the client queued its `didOpen`s on the same promise, so replays follow them.
        if (this.serverId !== serverId || this.client.initializing !== initializing) return;
        this.state = "ready";
        for (const message of this.replay.splice(0)) this.forward(message);
      },
      (error: unknown) => {
        if (this.serverId !== serverId) return;
        console.warn(`${this.program} did not initialize`, error);
        this.serverId = null;
        this.state = "down";
        this.replay = [];
        this.client.disconnect();
      },
    );
  }

  /** Output of `serverId`'s channel; output of an older server is ignored. */
  receive(serverId: string, output: LanguageServerOutput): void {
    if (serverId !== this.serverId) return;
    if (output.kind === "message") this.transport.deliver(withEditorFileUris(output.message));
    else this.serverGone();
  }

  /** Ensuring the server again did not work (not installed, failed): the next use tries again. */
  reconnectFailed(): void {
    if (this.state !== "reconnecting") return;
    this.state = "down";
    this.replay = [];
    if (this.documents.size === 0) this.dispose();
  }

  private send(message: string): void {
    switch (this.state) {
      case "connecting":
      case "ready":
        this.forward(message);
        return;
      case "attaching":
      case "reconnecting":
        this.keepForReplay(message);
        return;
      case "down": {
        const { method } = envelopeOf(message);
        if (this.documents.size === 0 || (typeof method === "string" && NOT_A_USE.has(method))) return;
        this.keepForReplay(message);
        this.state = "reconnecting";
        this.hooks.reconnect(this);
        return;
      }
    }
  }

  private forward(message: string): void {
    const serverId = this.serverId;
    if (!serverId) return;
    this.backend.send(serverId, message).catch((error: unknown) => {
      if (isLanguageCommandError(error) && (error.kind === "notRunning" || error.kind === "notFound")) {
        if (this.serverId === serverId) this.serverGone();
        return;
      }
      console.warn(`could not send to ${this.program}`, error);
    });
  }

  /** Only requests are worth replaying: notifications described a server state that is gone. */
  private keepForReplay(message: string): void {
    const { id, method } = envelopeOf(message);
    if (id !== undefined && typeof method === "string") this.replay.push(message);
  }

  private serverGone(): void {
    this.serverId = null;
    this.state = "down";
    this.replay = [];
    if (this.documents.size === 0) this.dispose();
  }

  private fileOpened(uri: string, languageId: string): void {
    if (this.documents.has(uri)) return;
    const path = pathFromUri(uri);
    if (!path) return;
    const document = { root: this.root, languageId, path };
    this.documents.set(uri, document);
    this.hooks.register(document);
  }

  private fileClosed(uri: string): void {
    const document = this.documents.get(uri);
    if (!document) return;
    this.documents.delete(uri);
    const serverId = this.serverId;
    if (serverId && this.state !== "down" && this.state !== "reconnecting") {
      this.backend.closeDocument(serverId, document.path).catch((error: unknown) => {
        console.warn(`could not close ${document.path} in ${this.program}`, error);
      });
    } else if (this.documents.size === 0 && this.state === "down") {
      this.dispose();
    }
  }

  private dispose(): void {
    this.client.disconnect();
    this.hooks.disposed(this);
  }
}
