import type { Transport } from "@codemirror/lsp-client";

type MessageHandler = (message: string) => void;

/**
 * The `@codemirror/lsp-client` transport of one server connection. Outgoing messages go to `onSend`
 * (the connection decides whether the server is up or must be ensured again); incoming ones are
 * handed in with `deliver`, in the order the server's channel delivered them.
 */
export class LanguageServerTransport implements Transport {
  private readonly handlers = new Set<MessageHandler>();

  constructor(private readonly onSend: MessageHandler) {}

  send(message: string): void {
    this.onSend(message);
  }

  subscribe(handler: MessageHandler): void {
    this.handlers.add(handler);
  }

  unsubscribe(handler: MessageHandler): void {
    this.handlers.delete(handler);
  }

  /** Passes one server message (JSON body) to the client. */
  deliver(message: string): void {
    for (const handler of [...this.handlers]) {
      try {
        handler(message);
      } catch (error) {
        console.warn("language server message could not be handled", error);
      }
    }
  }
}
