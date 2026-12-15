import type { EnsuredLanguageServerView, LanguageCommandError } from "@/bindings";
import type {
  LanguageBackend,
  LanguageDocument,
  LanguageNotices,
  LanguageServerNotice,
  LanguageServerOutputListener,
} from "../../domain/types";

/** A JSON-RPC message as the fake server sees it. */
export interface RpcMessage {
  id?: number | string;
  method?: string;
  params?: unknown;
  result?: unknown;
  error?: unknown;
}

/** The backend's `notRunning` rejection (an `Error` carrying the `LanguageCommandError` fields). */
function notRunning(): Error & LanguageCommandError {
  return Object.assign(new Error("gone"), { kind: "notRunning" as const });
}

type RequestHandler = (params: unknown) => unknown;

const PROGRAMS: Readonly<Record<string, string>> = {
  typescript: "typescript-language-server",
  typescriptreact: "typescript-language-server",
  javascript: "typescript-language-server",
  rust: "rust-analyzer",
};

/** One fake server process: answers `initialize` and whatever requests a test scripts. */
export class FakeLanguageServer {
  readonly received: RpcMessage[] = [];
  readonly handlers = new Map<string, RequestHandler>();
  /** Paths the editor has open on it. */
  readonly documents = new Set<string>();
  alive = true;
  listener: LanguageServerOutputListener | null = null;

  constructor(
    readonly id: string,
    readonly root: string,
    readonly program: string,
    /** Handlers every server of the backend answers with (when it has none of its own). */
    private readonly shared: ReadonlyMap<string, RequestHandler> = new Map(),
  ) {}

  /** Methods of what the editor sent, in order. */
  methods(): string[] {
    return this.received.map((m) => m.method ?? `response:${String(m.id)}`);
  }

  handle(message: RpcMessage): void {
    this.received.push(message);
    if (message.id === undefined || message.method === undefined) return;
    if (message.method === "initialize") {
      this.reply(message.id, {
        capabilities: {
          textDocumentSync: 1,
          hoverProvider: true,
          definitionProvider: true,
          referencesProvider: true,
          completionProvider: {},
          signatureHelpProvider: {},
        },
      });
      return;
    }
    const handler = this.handlers.get(message.method) ?? this.shared.get(message.method);
    if (handler) this.reply(message.id, handler(message.params));
  }

  /** Sends a notification to the editor. */
  notify(method: string, params: unknown): void {
    this.emit({ method, params });
  }

  private reply(id: number | string, result: unknown): void {
    queueMicrotask(() => {
      this.emit({ id, result });
    });
  }

  private emit(body: object): void {
    if (!this.alive) return;
    this.listener?.({ kind: "message", message: JSON.stringify({ jsonrpc: "2.0", ...body }) });
  }

  /** The process ends by itself (crash, idle stop): the editor sees the exit. */
  exit(): void {
    this.alive = false;
    this.listener?.({ kind: "exited", exitCode: 0 });
  }

  /** The backend stops the process. */
  kill(): void {
    this.alive = false;
    this.listener?.({ kind: "killed" });
  }
}

/**
 * In-memory backend: one server per (root, program), like the real bridge; output reaches the last
 * client that connected, and nothing reaches a server no client connected to.
 */
export class FakeLanguageBackend implements LanguageBackend {
  readonly servers: FakeLanguageServer[] = [];
  readonly opened: LanguageDocument[] = [];
  readonly closed: { serverId: string; path: string }[] = [];
  /** Requests every server answers, including the ones started later. */
  readonly handlers = new Map<string, RequestHandler>();
  /** Programs reported as not installed. */
  readonly missing = new Set<string>();

  /** Roots the user does not trust: `rust-analyzer` and `typescript-language-server` do not start there. */
  readonly untrusted = new Set<string>();

  /** Server ids in the order clients connected to them. */
  readonly connects: string[] = [];

  async openDocument(document: LanguageDocument): Promise<EnsuredLanguageServerView> {
    await Promise.resolve();
    const program = PROGRAMS[document.languageId];
    if (!program) return { status: "unsupported", languageId: document.languageId };
    if (this.untrusted.has(document.root)) return { status: "untrusted", languageId: document.languageId, program };
    if (this.missing.has(program)) {
      return {
        status: "notInstalled",
        languageId: document.languageId,
        program,
        installCommand: `install ${program}`,
      };
    }
    this.opened.push(document);
    let server = this.live(document.root, program);
    const started = !server;
    if (!server) {
      server = new FakeLanguageServer(
        `srv-${this.servers.length + 1}`,
        document.root,
        program,
        this.handlers,
      );
      this.servers.push(server);
    }
    server.documents.add(document.path);
    return {
      status: "ready",
      started,
      server: {
        id: server.id,
        root: server.root,
        server: program,
        languages: [document.languageId],
        documents: [...server.documents].sort(),
      },
    };
  }

  async connect(serverId: string, onOutput: LanguageServerOutputListener): Promise<void> {
    await Promise.resolve();
    const server = this.servers.find((s) => s.id === serverId && s.alive);
    if (!server) throw notRunning();
    this.connects.push(serverId);
    server.listener = onOutput;
  }

  closeDocument(serverId: string, path: string): Promise<void> {
    this.closed.push({ serverId, path });
    this.servers.find((s) => s.id === serverId)?.documents.delete(path);
    return Promise.resolve();
  }

  send(serverId: string, message: string): Promise<void> {
    const server = this.servers.find((s) => s.id === serverId && s.alive);
    if (!server) return Promise.reject(notRunning());
    server.handle(JSON.parse(message) as RpcMessage);
    return Promise.resolve();
  }

  /** Trusts `root`, or takes the trust back: like the bridge, its servers are killed then. */
  trust(root: string, trusted: boolean): void {
    if (trusted) {
      this.untrusted.delete(root);
      return;
    }
    this.untrusted.add(root);
    for (const server of this.servers) if (server.root === root && server.alive) server.kill();
  }

  live(root: string, program: string): FakeLanguageServer | undefined {
    return this.servers.find((s) => s.root === root && s.program === program && s.alive);
  }

  /** The newest server started, or throws. */
  latest(): FakeLanguageServer {
    const server = this.servers.at(-1);
    if (!server) throw new Error("no server was started");
    return server;
  }
}

/** The notices port as a plain record: what the LSP client reported, by `root` + language id. */
export class FakeLanguageNotices implements LanguageNotices {
  private readonly notices = new Map<string, LanguageServerNotice>();

  report(root: string, notice: LanguageServerNotice): void {
    this.notices.set(`${root}\n${notice.languageId}`, notice);
  }

  clear(root: string, languageId: string): void {
    this.notices.delete(`${root}\n${languageId}`);
  }

  noticeFor(root: string, languageId: string): LanguageServerNotice | null {
    return this.notices.get(`${root}\n${languageId}`) ?? null;
  }
}
