import { LSPPlugin, type LSPClient, type LSPClientExtension } from "@codemirror/lsp-client";
import type { Extension } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import type { LanguageBackend, LanguageDocument, LanguageFileOpener, LanguageNotices } from "../../domain/types";
import { LanguageServerConnection } from "./languageServerConnection";

export interface LanguageConnectionsOptions {
  /** Editor features and client capabilities given to every client. */
  clientExtensions?: readonly (Extension | LSPClientExtension)[];
  /** Milliseconds before a request gives up (servers can be slow to `initialize` on a cold start). */
  timeout?: number;
}

const DEFAULT_TIMEOUT_MS = 10_000;

/**
 * The LSP connections of this webview: one client per server (program + root), so `.ts` and `.tsx`
 * (both `typescript-language-server`) share one client and each worktree gets its own. Every
 * document an editor opens is opened in the backend (which keeps its server alive) and closed when
 * the editor goes; a missing or unsupported server is recorded in `notices` instead. After a
 * webview reload the editors call `pluginFor` again and the backend keeps the documents reopened.
 */
export class LanguageConnections {
  private readonly connections = new Map<string, LanguageServerConnection>();
  private opener: LanguageFileOpener | null = null;

  constructor(
    private readonly backend: LanguageBackend,
    private readonly notices: LanguageNotices,
    private readonly options: LanguageConnectionsOptions = {},
  ) {}

  /**
   * The CodeMirror plugin connecting an editor on `document` to its server, or `null` when there is
   * no server for it (see the notices) or the backend failed. Asked again for a file that is open, it
   * is the same plugin while the same connection serves it, so the editor keeps its state.
   */
  async pluginFor(document: LanguageDocument): Promise<Extension | null> {
    const connection = await this.open(document);
    return connection?.pluginFor(document) ?? null;
  }

  /** The client an editor is connected to (tests, diagnostics). */
  clientFor(view: EditorView): LSPClient | null {
    return LSPPlugin.get(view)?.client ?? null;
  }

  /** Lets go-to-definition open files that have no editor yet (the Files editor provides it). */
  setFileOpener(opener: LanguageFileOpener | null): void {
    this.opener = opener;
  }

  private async open(document: LanguageDocument): Promise<LanguageServerConnection | null> {
    let ensured;
    try {
      ensured = await this.backend.openDocument(document);
    } catch (error) {
      console.warn(`no language server for ${document.path}`, error);
      return null;
    }
    if (ensured.status !== "ready") {
      this.notices.report(document.root, ensured);
      if (ensured.status === "untrusted") this.retract(document);
      return null;
    }
    this.notices.clear(document.root, document.languageId);

    const { server } = ensured;
    const connection = this.connectionFor(server.root, server.server);
    connection.addDocument(document);
    await connection.attach(server.id);
    return connection;
  }

  /** The trust in `document`'s folder was taken back: nothing its server said stays in the editor. */
  private retract(document: LanguageDocument): void {
    for (const connection of this.connections.values()) {
      if (connection.root === document.root) connection.retract(document);
    }
  }

  private connectionFor(root: string, program: string): LanguageServerConnection {
    const key = `${root}\n${program}`;
    const existing = this.connections.get(key);
    if (existing) return existing;

    const connection = new LanguageServerConnection(
      root,
      program,
      this.backend,
      {
        reconnect: (dead) => {
          this.reconnect(dead);
        },
        register: (document) => {
          void this.open(document);
        },
        display: (path) => this.opener?.(path) ?? Promise.resolve(null),
        disposed: (gone) => {
          if (this.connections.get(key) === gone) this.connections.delete(key);
        },
      },
      {
        clientExtensions: this.options.clientExtensions ?? [],
        timeout: this.options.timeout ?? DEFAULT_TIMEOUT_MS,
      },
    );
    this.connections.set(key, connection);
    return connection;
  }

  /** Ensures a dead connection's server again with its first document, then registers the rest. */
  private reconnect(connection: LanguageServerConnection): void {
    const [first, ...rest] = connection.openDocuments();
    if (!first) {
      connection.reconnectFailed();
      return;
    }
    void this.open(first).then((reopened) => {
      if (reopened !== connection) {
        connection.reconnectFailed();
        return;
      }
      for (const document of rest) void this.open(document);
    });
  }
}
