import { commands, type LanguageCommandError, type LanguageServerOutput } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import { outputChannel } from "@/shared/adapters/outputChannel";
import type { LanguageBackend } from "../domain/types";

/** A message's length stands for its bytes; the server's exit has none. */
const sizeOf = (output: LanguageServerOutput) => (output.kind === "message" ? output.message.length : 0);

/** The real backend: the `language` Tauri commands. */
export const tauriLanguageBackend: LanguageBackend = {
  openDocument({ root, languageId, path }) {
    return commands.openLanguageDocument({ root, languageId, path });
  },
  async connect(serverId, onOutput) {
    const channel = outputChannel<LanguageServerOutput>(sizeOf, (output, taken) => {
      onOutput(output);
      taken();
    });
    await commands.connectLanguageServer({ serverId }, channel);
  },
  async closeDocument(serverId, path) {
    await commands.closeLanguageDocument({ serverId, path });
  },
  async send(serverId, message) {
    await commands.sendToLanguageServer({ serverId, message });
  },
};

/** Whether a rejection is the backend's `LanguageCommandError` (`{ kind, message }`). */
export const isLanguageCommandError = isCommandError<LanguageCommandError["kind"]>({
  invalidInput: true,
  unknownRoot: true,
  notFound: true,
  notRunning: true,
  process: true,
  internal: true,
});
