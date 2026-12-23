/**
 * What the demo does not play: its files, its saved configurations and its workflow profile are
 * fixed, and it runs no code assistant, language server or updater. Those commands are refused with
 * the error the real backend would give (`{ kind, message }`), so the UI says so instead of showing
 * a change that did not happen.
 */
import type {
  AgentCommandError,
  AssistCommandError,
  DocumentCommandError,
  FilesCommandError,
  ProjectCommandError,
  ReviewCommandError,
  RunCommandError,
  SessionCommandError,
  TerminalCommandError,
  UpdateCommandError,
  WorkflowCommandError,
} from "../../src/bindings";
import type { Handlers } from "./ipc";

type CommandError =
  | AgentCommandError
  | AssistCommandError
  | DocumentCommandError
  | FilesCommandError
  | ProjectCommandError
  | ReviewCommandError
  | RunCommandError
  | SessionCommandError
  | TerminalCommandError
  | UpdateCommandError
  | WorkflowCommandError;

/** A rejection as the UI reads it; `E` is the command's own error type. */
export function refusal<E extends CommandError>(kind: E["kind"], message: string): Error & { kind: E["kind"] } {
  return Object.assign(new Error(message), { kind });
}

function readOnlyFiles(): never {
  throw refusal<FilesCommandError>("io", "The demo's files are read-only.");
}

function noFileOnDisk(): never {
  throw refusal<DocumentCommandError>("notFound", "The demo has no files on disk.");
}

function repositoryProfile(): never {
  throw refusal<WorkflowCommandError>("repoProfileWins", "The sample project's workflow comes from its repository.");
}

export function refusedHandlers() {
  return {
    // Files
    createFile: readOnlyFiles,
    createDirectory: readOnlyFiles,
    renameEntry: readOnlyFiles,
    moveEntry: readOnlyFiles,
    duplicateEntry: readOnlyFiles,
    deleteEntry: readOnlyFiles,

    // Documents: the listed ones are read (`content/documents.ts`); there is nothing to open outside the page.
    recordPrintedPath: noFileOnDisk,
    openDocument: noFileOnDisk,
    revealDocument: noFileOnDisk,

    // Run configurations
    saveRunConfiguration: () => {
      throw refusal<RunCommandError>("storageReadOnly", "The demo's run configurations are fixed.");
    },
    deleteRunConfiguration: () => {
      throw refusal<RunCommandError>("detectedConfiguration", "A detected run configuration cannot be deleted.");
    },

    // Workflow profile: the sample project has its own file
    createWorkflowProfile: () => {
      throw refusal<WorkflowCommandError>("profileAlreadyExists", "The sample project has a workflow profile already.");
    },
    saveWorkflowProfile: repositoryProfile,
    setWorkflowOff: repositoryProfile,
    exportWorkflowToRepo: repositoryProfile,

    // A terminal with no session: the UI never asks for one
    spawnTerminal: () => {
      throw refusal<TerminalCommandError>("pty", "The demo starts no shell.");
    },

    // Code assistant
    startAssist: () => {
      throw refusal<AssistCommandError>("failed", "The demo runs no code assistant.");
    },
    cancelAssist: () => null,

    // Language servers: none for any language
    openLanguageDocument: (command) => ({ status: "unsupported", languageId: command.languageId }),
    closeLanguageDocument: () => null,
    connectLanguageServer: () => null,
    sendToLanguageServer: () => null,
    stopLanguageServer: () => null,

    // Updates: the demo is always up to date
    checkForUpdate: () => null,
    installUpdate: () => {
      throw refusal<UpdateCommandError>("noUpdate", "The demo is up to date.");
    },
    restartApp: () => undefined,
    openWebPage: () => true,
    setWindowTheme: () => undefined,
  } satisfies Handlers;
}
