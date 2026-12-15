import type { Extension } from "@codemirror/state";
import { tauriLanguageBackend } from "@/features/language/adapters/languageApi";
import { LanguageConnections } from "@/features/language/adapters/lsp/languageConnections";
import { languageIdForPath } from "../../domain/languageIds";
import type { LanguageFileOpener } from "../../domain/types";
import { languageFeatures, languagePhrases } from "../components/languageFeatures";
import { languageNotices } from "../stores/languageNoticeStore";

/** The file an editor shows and the root its language server analyses. */
export interface LanguageFile {
  /** Absolute directory of the session (its current directory, a worktree…). */
  root: string;
  /** Absolute path of the file. */
  path: string;
}

let appConnections: LanguageConnections | null = null;

function connections(): LanguageConnections {
  appConnections ??= new LanguageConnections(tauriLanguageBackend, languageNotices, { clientExtensions: languageFeatures() });
  return appConnections;
}

/** `languageExtensions` over a given set of connections (tests use a fake backend). */
export async function buildLanguageExtensions(
  from: LanguageConnections,
  { root, path }: LanguageFile,
): Promise<Extension[]> {
  const languageId = languageIdForPath(path);
  if (!languageId) return [];
  const plugin = await from.pluginFor({ root, languageId, path });
  return plugin ? [plugin, languagePhrases()] : [];
}

/**
 * CodeMirror extensions that give an editor on `path` go to definition (`F12`), references
 * (`Shift+F12`), hover, diagnostics and completion from the language server of its language in
 * `root`, starting it if needed. Resolves to `[]` when the file has no language, or its server is
 * missing (`MissingLanguageServerNotice` tells the user), waits for the folder's trust
 * (`UntrustedFolderNotice` does) or is unsupported. Destroying the editor
 * closes the document.
 */
export function languageExtensions(file: LanguageFile): Promise<Extension[]> {
  return buildLanguageExtensions(connections(), file);
}

/** Lets go to definition open a file that has no editor yet (the Files editor provides it). */
export function setLanguageFileOpener(opener: LanguageFileOpener | null): void {
  connections().setFileOpener(opener);
}
