import { commands, events, type AssistCommandError } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { AssistProgress, StartAssist } from "../domain/types";

/** Whether a rejection is the backend's `AssistCommandError` (`{ kind, message }`). */
export const isAssistCommandError = isCommandError<AssistCommandError["kind"]>({
  invalidInput: true,
  unknownRoot: true,
  outsideRoot: true,
  notFound: true,
  unusableMention: true,
  cliMissing: true,
  failed: true,
  internal: true,
});

/**
 * Starts a request; resolves to its id at once. Its progress arrives through `onAssistProgress`,
 * which must be listening before this is called (an event may arrive before the id does).
 */
export async function startAssist(command: StartAssist): Promise<string> {
  const { requestId } = await commands.startAssist(command);
  return requestId;
}

/** Stops a running request (it ends with a `cancelled` error event). */
export async function cancelAssist(requestId: string): Promise<void> {
  await commands.cancelAssist({ requestId });
}

/** Calls `listener` with every request's progress. Resolves to the unlisten function once listening. */
export function onAssistProgress(listener: (event: AssistProgress) => void): Promise<() => void> {
  return events.assistProgress.listen((event) => {
    listener(event.payload);
  });
}

/** Files under `root` matching `query` (for `@` mentions), relative to it, best first. */
export async function findMentionCandidates(root: string, query: string, limit = 8): Promise<string[]> {
  const matches = await commands.findFiles({ root, query, limit, showHidden: true, showIgnored: false });
  return matches
    .map((match) => match.relativePath)
    .filter((path) => path !== ".git" && !path.startsWith(".git/"));
}
