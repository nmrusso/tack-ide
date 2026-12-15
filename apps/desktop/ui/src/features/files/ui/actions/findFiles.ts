import type { FileMatchView } from "@/bindings";
import * as api from "@/features/files/adapters/filesApi";
import { isGitEntry } from "../../domain/fileTree";
import { useFileTreeStore } from "../stores/fileTreeStore";

/**
 * Files under `root` whose path fuzzily matches `query`, best first, with the same hidden/ignored
 * toggles as the tree and never git's own files (the file finder, `Ctrl+Shift+P`). Rejects when the
 * backend does.
 */
export async function findFilesByName(root: string, query: string): Promise<FileMatchView[]> {
  const { showHidden, showIgnored } = useFileTreeStore.getState();
  const matches = await api.findFiles(root, query, { showHidden, showIgnored });
  return matches.filter((match) => !isGitEntry(match.relativePath));
}
