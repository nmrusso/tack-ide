import { commands, events, type ProviderKindView, type SessionCommandError } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import { byteOutputChannel, type ByteOutputListener } from "@/shared/adapters/outputChannel";
import type {
  CreateSessionRequest,
  LaunchOptions,
  SessionChange,
  SessionLocation,
  SessionView,
} from "../domain/types";

/** Raw terminal output of a session's CLI, as bytes, each chunk to be taken (the CLI waits otherwise). */
export type SessionOutputListener = ByteOutputListener;

/** Whether a rejection is the backend's `SessionCommandError` (`{ kind, message }`). */
export const isSessionCommandError = isCommandError<SessionCommandError["kind"]>({
  invalidInput: true,
  reservedLaunchArgument: true,
  emptyName: true,
  nameTooLong: true,
  notFound: true,
  projectNotOpen: true,
  sessionClosed: true,
  stillStarting: true,
  inputRefused: true,
  notRestorable: true,
  terminal: true,
  invalidWorktreeName: true,
  worktreeNameTaken: true,
  worktreesFolderLinked: true,
  worktreeOutsideProject: true,
  worktree: true,
  storageReadOnly: true,
  storage: true,
  internal: true,
});

/**
 * Creates a session at its project's root and starts its CLI. Output streams to `onOutput` from the
 * first byte (possibly before this resolves). A CLI that could not start comes back `failed`.
 * Rejects with a `SessionCommandError`.
 */
export function createSession(
  request: CreateSessionRequest,
  onOutput: SessionOutputListener,
): Promise<SessionView> {
  return commands.createSession(request, byteOutputChannel(onOutput));
}

/**
 * The launch options a new session of `provider` in the project starts from: the last ones used
 * there, else the provider's defaults.
 */
export function defaultLaunchOptions(projectId: string, provider: ProviderKindView): Promise<LaunchOptions> {
  return commands.defaultLaunchOptions({ projectId, provider });
}

/**
 * The default name a new session of `provider` would get in the project now ("Claude 2"), to show. It
 * is not held: create the session with no name to get it, or the next free one if it was taken.
 */
export function suggestSessionName(projectId: string, provider: ProviderKindView): Promise<string> {
  return commands.suggestSessionName({ projectId, provider });
}

/** Starts a session's CLI again in a new terminal whose output goes to `onOutput`. */
export function restartSession(
  request: { sessionId: string; cols: number; rows: number },
  onOutput: SessionOutputListener,
): Promise<SessionView> {
  return commands.restartSession(request, byteOutputChannel(onOutput));
}

/**
 * Streams the output of a session whose CLI already runs to `onOutput` (the page was reloaded): its
 * recent output first, then live. Only the last attachment gets it. Nothing comes when the CLI is
 * not running. Rejects with a `SessionCommandError`.
 */
export async function attachSessionOutput(sessionId: string, onOutput: SessionOutputListener): Promise<void> {
  await commands.attachSessionOutput({ sessionId }, byteOutputChannel(onOutput));
}

/** Renames a session (trimmed, 1–60 characters). Rejects with a `SessionCommandError`. */
export function renameSession(sessionId: string, name: string): Promise<SessionView> {
  return commands.renameSession({ sessionId, name });
}

/** Closes a session and ends its terminal's whole process session. */
export async function closeSession(sessionId: string): Promise<void> {
  await commands.closeSession({ sessionId });
}

/** Puts the tabs in this order; resolves to every open session in its new order. */
export function reorderSessions(sessionIds: string[]): Promise<SessionView[]> {
  return commands.reorderSessions({ sessionIds });
}

/** The open sessions, in tab order. */
export function listOpenSessions(): Promise<SessionView[]> {
  return commands.listOpenSessions();
}

/** Calls `listener` on every session change, in order. Resolves to the unsubscribe function. */
export function onSessionChanged(listener: (change: SessionChange) => void): Promise<() => void> {
  return events.sessionChanged.listen((event) => {
    listener(event.payload);
  });
}

/**
 * The id of the terminal a session's CLI runs in: what `writeTerminal` / `resizeTerminal` address.
 * `null` while it is starting, after its CLI ended, or once closed. A restart gives it a new one,
 * which `statusChanged` events carry too (`terminalId` of a change to `running`).
 */
export function terminalIdOf(session: SessionView): string | null {
  return session.terminalId ?? null;
}

/**
 * Types `text` into a session's prompt for the user to finish (a `/skill `, a prompt template): pasted,
 * never submitted. Rejects with a `SessionCommandError` (`inputRefused` while its CLI cannot take text).
 */
export async function typeIntoSession(sessionId: string, text: string): Promise<void> {
  await commands.typeIntoSession({ sessionId, text });
}

/**
 * Where a session's agent works now: the folder its CLI last reported (else its launch folder) and
 * the branch checked out there (`null` outside git or detached). Rejects with a `SessionCommandError`.
 */
export function sessionLocation(sessionId: string): Promise<SessionLocation> {
  return commands.sessionLocation({ sessionId });
}
