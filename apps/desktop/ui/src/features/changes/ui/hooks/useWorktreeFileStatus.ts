import { useEffect } from "react";
import { useFileStatusStore, type DirectoryStatus } from "@/features/changes/ui/stores/fileStatusStore";
import { PENDING_DECORATIONS, type GitDecorations } from "@/features/files";
import { useChangesEvents } from "./useChangesEvents";

/**
 * The git status of the worktree `directory` is in, kept fresh by `changes-updated`; `undefined`
 * until read. It is read when `directory` changes: always (`reload`, the tree), or only if it was
 * never read (`reload: false`, an editor next to the tree that reads it already).
 */
export function useWorktreeFileStatus(
  directory: string | null,
  { reload = true }: { reload?: boolean } = {},
): DirectoryStatus | undefined {
  useChangesEvents();
  useEffect(() => {
    if (directory === null) return;
    const store = useFileStatusStore.getState();
    if (reload || !(directory in store.byDirectory)) void store.load(directory);
  }, [directory, reload]);
  return useFileStatusStore((s) => (directory === null ? undefined : s.byDirectory[directory]));
}

/**
 * The file tree's git colors of the worktree `directory` is in, live (`changes-updated`); pending
 * until read. The workbench gives them to the files tree.
 */
export function useGitDecorations(directory: string): GitDecorations {
  return useWorktreeFileStatus(directory)?.decorations ?? PENDING_DECORATIONS;
}
